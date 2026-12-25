//! 미션 IPC command. 얇은 어댑터: 입력 검증·진행도 기록만 하고 시뮬레이션은 `core-lab-env`가 맡는다.
//! 실제 셸·프로세스·파일·네트워크를 쓰지 않는다 (ADR 0002).
use crate::commands::{AppState, storage};
use core_content::{Card, Mission, ROOT_DENIED, Track, Voices};
use core_lab_env::{
    Completion as TabCompletion, EnvConfig, EnvError, LabEnv, Reply, SAVE, Screen, View,
};
use core_progress::{Completion, Tone};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::State;

#[cfg(debug_assertions)]
pub mod dev;

/// 정답 명령까지 연 힌트 단계.
const ANSWER: u8 = 3;

/// 저장하는 입력 줄 수 상한.
// shortcut: 넘으면 저장을 버리고 다음에는 새로 시작한다. 미션이 이보다 길어지면 상태 스냅샷으로 바꾼다.
const MAX_SAVED_LINES: usize = 1000;

/// 이어하기용 저장값. 시뮬레이션은 결정적이라 입력 줄을 다시 실행하면 화면과 상태가 함께 복원된다.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    lines: Vec<String>,
    hints: Vec<u8>,
    /// 지금까지 걸린 시간.
    // shortcut: 입력할 때만 저장해 마지막 입력 뒤 나가기까지는 안 센다. 정확해야 하면 세션 종료 때도 저장한다.
    #[serde(default)]
    ms: u64,
}

/// 진행 중인 미션 하나(환경은 동시에 하나뿐이다).
struct Run {
    session: String,
    mission: String,
    done: Vec<bool>,
    /// 목표별로 연 힌트 단계(0~3).
    hints: Vec<u8>,
    /// 지금까지 실행한 입력 줄.
    lines: Vec<String>,
    record: Record,
    /// 보스를 격파했다: 이후 입력은 채점도 저장도 하지 않는다.
    cleared: bool,
    /// 걸린 시간 = 저장해 둔 `spent` + `since`부터.
    spent: Duration,
    since: Instant,
}

impl Run {
    fn elapsed(&self) -> Duration {
        self.spent + self.since.elapsed()
    }
}

struct Inner {
    env: LabEnv,
    run: Option<Run>,
}

pub struct MissionState {
    tracks: Vec<Track>,
    /// 보스 공통 실패 멘트.
    fail_lines: Vec<String>,
    /// 원래 대사 → 다른 말투.
    tones: HashMap<String, Voices>,
    inner: Mutex<Inner>,
}

impl MissionState {
    pub fn new(tracks: Vec<Track>, fail_lines: Vec<String>) -> Self {
        let defs = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .map(Mission::lab_def)
            .collect();
        Self {
            tracks,
            fail_lines,
            tones: core_content::bundled_tones().expect("번들한 말투 파일"),
            inner: Mutex::new(Inner {
                env: LabEnv::new(defs, EnvConfig::default()),
                run: None,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // 세션은 메모리 값이라 poison 뒤에도 계속 써도 된다.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `tone`의 말로 바꾼다. 없는 대사는 원래 그대로.
    fn say(&self, tone: Tone, line: &str) -> String {
        let voices = self.tones.get(line.trim_end());
        match tone {
            Tone::Hoodman => None,
            Tone::Senior => voices.map(|v| &v.senior),
            Tone::Host => voices.map(|v| &v.host),
        }
        .map_or(line, String::as_str)
        .to_string()
    }

    /// 터미널 출력에 섞인 HoodMan의 말(`/` 권한 거절)을 `tone`의 말로 바꾼다.
    fn voiced(&self, tone: Tone, output: String) -> String {
        ROOT_DENIED
            .iter()
            .fold(output, |out, line| out.replace(line, &self.say(tone, line)))
    }

    fn mission(&self, id: &str) -> Result<&Mission, String> {
        self.tracks
            .iter()
            .flat_map(|t| &t.missions)
            .find(|m| m.id == id)
            .ok_or_else(|| "unknown_mission".to_string())
    }
}

/// 프런트에는 오류 코드만 준다.
fn code(e: EnvError) -> String {
    if let EnvError::Engine(inner) = &e {
        tracing::error!(error = %inner, "미션 정의 오류");
    }
    e.code().to_string()
}

/// 클리어 화면의 "내가 친 명령"을 목표별로 모은다. 저장하지 않고 이어하기 재실행에서 다시 만든다.
#[derive(Default)]
struct Record {
    /// 지금까지 이룬 목표.
    met: Vec<bool>,
    /// 마지막으로 목표를 이룬 뒤에 친 줄.
    current: Vec<String>,
    /// 이룬 차례대로 (목표 번호들, 그 목표까지 친 줄).
    solved: Vec<(Vec<usize>, Vec<String>)>,
    /// 아직 끝나지 않은 여러 줄 명령의 앞줄.
    pending: Vec<String>,
    /// 마지막으로 `nano`를 연 줄.
    nano: Option<String>,
}

impl Record {
    fn new(met: Vec<bool>) -> Self {
        Self {
            met,
            ..Self::default()
        }
    }

    /// 입력 한 줄을 적는다. 성공한 명령이 하나라도 있거나 목표를 이룬 줄만 남긴다(`clear`만 친 줄은 뺀다).
    /// `a && b`처럼 일부만 성공한 줄도 목표를 채웠을 수 있어 남긴다.
    fn note(
        &mut self,
        env: &mut LabEnv,
        session: &str,
        line: &str,
        reply: &Reply,
    ) -> Result<(), String> {
        let new: Vec<usize> = (0..reply.goals.len())
            .filter(|&i| reply.goals[i] && !self.met[i])
            .collect();
        let shell = env.shell(session).map_err(code)?;
        if line.starts_with(SAVE) {
            // nano의 저장은 친 줄이 아니다: 저장으로 이룬 목표에는 nano를 연 줄을 보인다.
            if let Some(open) = &self.nano
                && !new.is_empty()
                && self.current.last() != Some(open)
            {
                self.current.push(open.clone());
            }
        } else if shell.prompt() == "> " {
            self.pending.push(line.trim_end().to_string());
        } else {
            let mut lines = std::mem::take(&mut self.pending);
            if !new.is_empty() || shell.ran().any(|name| name != "clear") {
                lines.push(line.trim_end().to_string());
                let typed = lines.join("\n").trim().to_string();
                if reply
                    .screens
                    .iter()
                    .any(|s| matches!(s, Screen::Nano { .. }))
                {
                    self.nano = Some(typed.clone());
                }
                self.current.push(typed);
            }
        }
        if !new.is_empty() {
            self.solved.push((new, std::mem::take(&mut self.current)));
        }
        self.met.clone_from(&reply.goals);
        Ok(())
    }

    /// 목표 순서로 늘어놓은 결과 창의 구역.
    fn sections(&self, m: &Mission) -> Vec<Section> {
        let mut all: Vec<Section> = self
            .solved
            .iter()
            .map(|(goals, commands)| Section {
                goals: goals.clone(),
                commands: commands.clone(),
                answer: answers(m, goals),
            })
            .collect();
        // 처음부터 채워져 있던 목표.
        for i in 0..m.goals.len() {
            if !self.solved.iter().any(|(goals, _)| goals.contains(&i)) {
                all.push(Section {
                    goals: vec![i],
                    commands: Vec::new(),
                    answer: answers(m, &[i]),
                });
            }
        }
        all.sort_by_key(|s| s.goals[0]);
        all
    }
}

/// 목표들의 정답 명령을 겹치는 줄 없이 잇는다. 보스는 정답이 없어 비어 있다.
fn answers(m: &Mission, goals: &[usize]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for line in goals
        .iter()
        .filter_map(|&i| m.goals[i].hint.as_ref())
        .flat_map(|h| &h.answer)
    {
        if !all.contains(line) {
            all.push(line.clone());
        }
    }
    all
}

/// 아직 못 깬 목표에 필요한 파일을 잃었는가.
fn lost_source(
    env: &mut LabEnv,
    session: &str,
    m: &Mission,
    done: &[bool],
) -> Result<bool, String> {
    let shell = env.shell(session).map_err(code)?;
    Ok(m.goals
        .iter()
        .zip(done)
        .filter(|(_, done)| !**done)
        .flat_map(|(goal, _)| m.required(goal))
        .any(|(path, text)| shell.lost(path, text)))
}

fn run_of<'a>(run: &'a mut Option<Run>, session: &str) -> Result<&'a mut Run, String> {
    run.as_mut()
        .filter(|r| r.session == session)
        .ok_or_else(|| "unknown_session".to_string())
}

#[derive(Debug, Serialize)]
pub struct MissionView {
    id: String,
    title: String,
    minutes: u32,
    placement: bool,
    cards: Vec<Card>,
}

#[derive(Debug, Serialize)]
pub struct TrackView {
    id: String,
    title: String,
    description: String,
    missions: Vec<MissionView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    tracks: Vec<TrackView>,
    completions: Vec<Completion>,
    intro_seen: bool,
}

#[derive(Debug, Serialize)]
pub struct GoalView {
    id: String,
    text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionStarted {
    session: String,
    mission_id: String,
    briefing: String,
    goals: Vec<GoalView>,
    done: Vec<bool>,
    prompt: String,
    nudge: String,
    /// 보스: 힌트·목표 달성 표시가 없고 "확인"으로 채점한다.
    placement: bool,
    /// 저장된 진행을 이어 받았다(시작 연출 생략).
    resumed: bool,
    log: Vec<LogEntry>,
    hints: Vec<HintView>,
    /// 남은 목표에 필요한 파일을 잃은 상태.
    missing: bool,
}

#[derive(Debug, Serialize)]
pub struct LogEntry {
    prompt: String,
    line: String,
    output: String,
    clear: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionResult {
    assisted: bool,
    secs: u64,
    sections: Vec<Section>,
    line: String,
    explain: Vec<String>,
    /// 끝냈는데 진행도를 저장하지 못했다.
    save_failed: bool,
}

/// 결과 창에서 목표 하나(한 줄로 여럿을 이루면 그 묶음)의 비교.
#[derive(Debug, Serialize)]
pub struct Section {
    /// 목표 순번(0부터).
    goals: Vec<usize>,
    /// 이 목표를 이루기까지 친 줄.
    commands: Vec<String>,
    /// 모범 답안 명령.
    answer: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct MissionReply {
    output: String,
    clear: bool,
    screens: Vec<Screen>,
    prompt: String,
    done: Vec<bool>,
    failed: bool,
    /// 흔한 실수일 때 HoodMan의 한마디.
    mistake: Option<String>,
    /// 남은 목표에 필요한 파일을 잃은 상태.
    missing: bool,
    /// 이번 입력으로 미션을 끝냈을 때만 있다.
    result: Option<MissionResult>,
    /// 보스: 이번 입력으로 되돌릴 수 없는 실수를 했다.
    #[serde(rename = "gameOver")]
    game_over: bool,
    /// 게임오버에서, 왜 파일을 잃었는지 설명할 수 있을 때.
    reason: Option<String>,
}

/// 보스 "확인"의 결과.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Checked {
    Cleared {
        result: MissionResult,
    },
    /// 새 환경에서 처음부터.
    Failed {
        line: String,
        /// 채운 목표 수. 어느 목표인지는 알려 주지 않는다.
        met: usize,
        restarted: Box<MissionStarted>,
    },
}

#[derive(Debug, Serialize)]
pub struct HintView {
    /// 목표 순번(0부터).
    goal: usize,
    /// 1 방향, 2 명령 이름, 3 정답 명령.
    level: u8,
    text: String,
}

fn overview(app: &AppState, missions: &MissionState) -> Result<Overview, String> {
    let store = app.store();
    Ok(Overview {
        tracks: missions
            .tracks
            .iter()
            .map(|t| TrackView {
                id: t.id.clone(),
                title: t.title.clone(),
                description: t.description.clone(),
                missions: t
                    .missions
                    .iter()
                    .map(|m| MissionView {
                        id: m.id.clone(),
                        title: m.title.clone(),
                        minutes: m.minutes,
                        placement: m.placement,
                        cards: m.cards.clone(),
                    })
                    .collect(),
            })
            .collect(),
        completions: store.completions().map_err(storage)?,
        intro_seen: store.intro_seen().map_err(storage)?,
    })
}

/// 저장된 말투. `app.store()`를 잡은 채로 부르면 교착된다.
fn tone(app: &AppState) -> Tone {
    app.store().settings().unwrap_or_default().tone
}

fn hint_view(m: &Mission, goal: usize, level: u8) -> Option<HintView> {
    let h = m.goals[goal].hint.as_ref()?;
    let text = match level {
        1 => h.direction.clone(),
        2 => h.command.clone(),
        _ => h.answer.join("\n"),
    };
    Some(HintView { goal, level, text })
}

/// 저장에 실패하면 남은 기록도 지운다: 어긋난 진행 대신 새로 시작한다.
fn persist(app: &AppState, run: &Run) {
    let store = app.store();
    let saved = Saved {
        lines: run.lines.clone(),
        hints: run.hints.clone(),
        ms: run.elapsed().as_millis() as u64,
    };
    let ok = run.lines.len() <= MAX_SAVED_LINES
        && serde_json::to_string(&saved)
            .is_ok_and(|json| store.save_run(&run.mission, &json).is_ok());
    if !ok {
        tracing::warn!("미션 진행 저장 실패");
        let _ = store.delete_run(&run.mission);
    }
}

/// 환경을 막 만들었거나 초기화했을 때: 진행 상태를 새로 두고 화면 정보를 돌려준다.
fn begin(
    missions: &MissionState,
    inner: &mut Inner,
    v: View,
    tone: Tone,
) -> Result<MissionStarted, String> {
    let m = missions.mission(&v.lab_id)?;
    inner.run = Some(Run {
        session: v.session.clone(),
        mission: m.id.clone(),
        done: v.goals.clone(),
        hints: vec![0; m.goals.len()],
        lines: Vec::new(),
        record: Record::new(v.goals.clone()),
        cleared: false,
        spent: Duration::ZERO,
        since: Instant::now(),
    });
    Ok(MissionStarted {
        session: v.session,
        mission_id: v.lab_id,
        briefing: missions.say(tone, &m.briefing),
        goals: m
            .goals
            .iter()
            .map(|g| GoalView {
                id: g.id.clone(),
                text: g.text.clone(),
            })
            .collect(),
        done: v.goals,
        prompt: v.prompt,
        nudge: missions.say(tone, &m.nudge),
        placement: m.placement,
        resumed: false,
        log: Vec::new(),
        hints: Vec::new(),
        missing: false,
    })
}

/// 새 환경을 만들고, 저장된 진행이 있으면 다시 실행해 되살린다.
fn start(
    app: &AppState,
    missions: &MissionState,
    mission_id: &str,
) -> Result<MissionStarted, String> {
    let mut inner = missions.lock();
    let v = inner.env.start(mission_id).map_err(code)?;
    let session = v.session.clone();
    let tone = tone(app);
    let mut started = begin(missions, &mut inner, v, tone)?;
    // 못 읽거나 깨진 기록은 없는 것으로 본다.
    let Some(saved) = app
        .store()
        .run(mission_id)
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str::<Saved>(&json).ok())
    else {
        return Ok(started);
    };
    let m = missions.mission(mission_id)?;
    let mut prompt = started.prompt.clone();
    let mut done = started.done.clone();
    let mut log = Vec::new();
    let mut record = Record::new(done.clone());
    // 계정 이름이 student이던 때의 기록. 옛 홈 경로의 `cd`가 실패하면 뒤 명령이 다른 폴더에서 돈다.
    let mut stale = false;
    let mut saves = 0;
    for line in &saved.lines {
        let Ok(r) = inner.env.input(&session, line) else {
            break;
        };
        record.note(&mut inner.env, &session, line, &r)?;
        done = r.goals;
        // nano의 저장은 파일만 되살리고 화면에는 그리지 않는다.
        if line.starts_with(SAVE) {
            saves += 1;
            continue;
        }
        stale |= r.failed && line.contains("student");
        log.push(LogEntry {
            prompt: std::mem::replace(&mut prompt, r.prompt),
            line: line.clone(),
            output: missions.voiced(tone, r.output),
            clear: r.clear,
        });
    }
    // 콘텐츠가 바뀌어 다시 실행할 수 없거나 이미 끝나는 기록은 버리고 처음부터.
    if stale
        || log.len() + saves != saved.lines.len()
        || saved.hints.len() != m.goals.len()
        || saved.hints.iter().any(|&l| l > ANSWER)
        || (!m.placement && done.iter().all(|&d| d))
    {
        let _ = app.store().delete_run(mission_id);
        let v = inner.env.reset(&session).map_err(code)?;
        return begin(missions, &mut inner, v, tone);
    }
    // 보스는 "확인" 전까지 달성 여부를 알려 주지 않는다.
    if m.placement {
        done = started.done.clone();
    }
    let run = run_of(&mut inner.run, &session)?;
    run.done = done.clone();
    run.hints = saved.hints.clone();
    run.record = record;
    run.lines = saved.lines;
    run.spent = Duration::from_millis(saved.ms);
    started.hints = saved
        .hints
        .iter()
        .enumerate()
        .flat_map(|(goal, &top)| (1..=top).filter_map(move |level| hint_view(m, goal, level)))
        .collect();
    started.missing = lost_source(&mut inner.env, &session, m, &done)?;
    started.done = done;
    started.prompt = prompt;
    started.resumed = true;
    started.log = log;
    Ok(started)
}

fn reset(app: &AppState, missions: &MissionState, session: &str) -> Result<MissionStarted, String> {
    let mut inner = missions.lock();
    // 지우지 못하면 환경도 그대로 둔다.
    if let Some(run) = inner.run.as_ref().filter(|r| r.session == session) {
        app.store().delete_run(&run.mission).map_err(storage)?;
    }
    let v = inner.env.reset(session).map_err(code)?;
    begin(missions, &mut inner, v, tone(app))
}

fn input(
    app: &AppState,
    missions: &MissionState,
    session: &str,
    line: &str,
) -> Result<MissionReply, String> {
    let mut inner = missions.lock();
    let r = inner.env.input(session, line).map_err(code)?;
    let Inner { env, run } = &mut *inner;
    let run = run_of(run, session)?;
    run.record.note(env, session, line, &r)?;
    let m = missions.mission(&run.mission)?;
    if m.placement {
        let (mut game_over, mut reason) = (false, None);
        if !run.cleared {
            run.lines.push(line.to_string());
            let shell = inner.env.shell(session).map_err(code)?;
            game_over = !m.kept_texts().all(|t| shell.holds_text(t));
            reason = shell
                .clobbered()
                .filter(|(_, old)| {
                    m.kept_texts()
                        .any(|t| old.contains(t) && !shell.holds_text(t))
                })
                .map(|(why, _)| why.to_string());
            let run = run_of(&mut inner.run, session)?;
            if game_over {
                let _ = app.store().delete_run(&run.mission);
                inner.run = None;
            } else {
                persist(app, run);
            }
        }
        return Ok(MissionReply {
            output: missions.voiced(tone(app), r.output),
            clear: r.clear,
            screens: r.screens,
            prompt: r.prompt,
            done: vec![false; m.goals.len()],
            failed: r.failed,
            mistake: None,
            missing: false,
            result: None,
            game_over,
            reason,
        });
    }
    let progressed = r.goals.iter().zip(&run.done).any(|(now, was)| *now && !was);
    run.done = r.goals.clone();
    let missing = lost_source(env, session, m, &r.goals)?;
    run.lines.push(line.to_string());
    let secs = run.elapsed().as_secs();
    if run.done.iter().all(|&d| d) {
        // 끝낸 미션은 다음에 처음부터.
        let _ = app.store().delete_run(&run.mission);
    } else {
        persist(app, run);
    }
    let result = r.newly_completed.then(|| {
        let assisted = run.hints.iter().any(|&l| l > 0);
        let save_failed = app
            .store()
            .complete_mission(&m.id, assisted)
            .map_err(storage)
            .is_err();
        let line = if assisted {
            &m.success.assisted
        } else {
            &m.success.line
        };
        MissionResult {
            assisted,
            secs,
            sections: run.record.sections(m),
            line: missions.say(tone(app), line),
            explain: m.success.explain.clone(),
            save_failed,
        }
    });
    let mistake = m
        .mistake(line, progressed, &r.output)
        .filter(|_| !line.starts_with(SAVE))
        .map(|quip| missions.say(tone(app), quip));
    let mut output = missions.voiced(tone(app), r.output);
    // 끝낸 화면의 HoodMan 칸은 클리어 대사가 차지하므로, 깬 한마디는 터미널에 남긴다.
    if progressed
        && result.is_some()
        && let Some(quip) = &mistake
    {
        output.push_str(&format!("HoodMan: {quip}\n"));
    }
    Ok(MissionReply {
        output,
        clear: r.clear,
        screens: r.screens,
        prompt: r.prompt,
        done: r.goals,
        failed: r.failed,
        mistake,
        missing,
        result,
        game_over: false,
        reason: None,
    })
}

/// 다 쓸 때까지 겹치지 않게 무작위로 하나 고른다.
fn fail_line(app: &AppState, pool: &[&String]) -> String {
    let store = app.store();
    let mut used = store.used_fail_lines().unwrap_or_default();
    let mut left: Vec<&String> = pool.iter().copied().filter(|l| !used.contains(l)).collect();
    if left.is_empty() {
        used.clear();
        left = pool.to_vec();
    }
    // `RandomState`는 만들 때마다 다른 키를 쓴다: 난수 의존성 없이 충분하다.
    let pick = RandomState::new().hash_one(used.len()) as usize % left.len();
    let line = left[pick].clone();
    used.push(line.clone());
    if store.set_used_fail_lines(&used).is_err() {
        tracing::warn!("실패 멘트 기록 저장 실패");
    }
    line
}

/// 보스 "확인": 지금 상태가 모든 목표를 만족하면 격파, 아니면 새 환경에서 처음부터.
fn check(app: &AppState, missions: &MissionState, session: &str) -> Result<Checked, String> {
    let mut inner = missions.lock();
    let goals = inner.env.shell(session).map_err(code)?.goals_now();
    let met = goals.iter().filter(|&&d| d).count();
    let run = run_of(&mut inner.run, session)?;
    let m = missions.mission(&run.mission)?;
    if !m.placement {
        return Err("invalid_input".to_string());
    }
    if met == goals.len() {
        run.cleared = true;
        let _ = app.store().delete_run(&m.id);
        let save_failed = app
            .store()
            .complete_mission(&m.id, false)
            .map_err(storage)
            .is_err();
        return Ok(Checked::Cleared {
            result: MissionResult {
                assisted: false,
                secs: run.elapsed().as_secs(),
                sections: run.record.sections(m),
                line: missions.say(tone(app), &m.success.line),
                explain: m.success.explain.clone(),
                save_failed,
            },
        });
    }
    app.store().delete_run(&m.id).map_err(storage)?;
    let v = inner.env.reset(session).map_err(code)?;
    let tone = tone(app);
    let restarted = Box::new(begin(missions, &mut inner, v, tone)?);
    let pool: Vec<&String> = missions.fail_lines.iter().chain(&m.fail_lines).collect();
    Ok(Checked::Failed {
        line: missions.say(tone, &fail_line(app, &pool)),
        met,
        restarted,
    })
}

/// 아직 못 끝낸 첫 목표의 다음 힌트. 더 없으면 `None`.
fn hint(
    app: &AppState,
    missions: &MissionState,
    session: &str,
) -> Result<Option<HintView>, String> {
    let mut inner = missions.lock();
    // 세션 확인과 유휴 만료 연장.
    inner.env.hint(session).map_err(code)?;
    let run = run_of(&mut inner.run, session)?;
    let m = missions.mission(&run.mission)?;
    let Some(goal) = run.done.iter().position(|d| !d) else {
        return Ok(None);
    };
    if run.hints[goal] >= ANSWER {
        return Ok(None);
    }
    // 보스는 힌트가 없다.
    if m.placement {
        return Ok(None);
    }
    run.hints[goal] += 1;
    persist(app, run);
    Ok(hint_view(m, goal, run.hints[goal]))
}

#[tauri::command(async)]
pub fn get_missions(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
) -> Result<Overview, String> {
    overview(&app, &missions)
}

#[tauri::command(async)]
pub fn mark_intro_seen(app: State<'_, AppState>) -> Result<(), String> {
    app.store().set_intro_seen().map_err(storage)
}

/// 새 환경을 만든다. 프런트가 보낸 id는 번들된 미션만 받는다.
#[tauri::command(async)]
pub fn start_mission(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    mission_id: String,
) -> Result<MissionStarted, String> {
    start(&app, &missions, &mission_id)
}

#[tauri::command(async)]
pub fn mission_input(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    session: String,
    line: String,
) -> Result<MissionReply, String> {
    input(&app, &missions, &session, &line)
}

#[tauri::command(async)]
pub fn mission_hint(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    session: String,
) -> Result<Option<HintView>, String> {
    hint(&app, &missions, &session)
}

/// Tab 완성: 지금 미션의 터미널에서 커서 앞의 글을 이어 쓴다.
#[tauri::command(async)]
pub fn mission_complete(
    missions: State<'_, MissionState>,
    line: String,
) -> Result<TabCompletion, String> {
    let mut inner = missions.lock();
    let Inner { env, run } = &mut *inner;
    let session = &run.as_ref().ok_or("unknown_session")?.session;
    Ok(env.shell(session).map_err(code)?.complete(&line))
}

/// 보스 채점.
#[tauri::command(async)]
pub fn check_mission(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    session: String,
) -> Result<Checked, String> {
    check(&app, &missions, &session)
}

/// 환경을 버리고 처음 상태로 다시 만든다.
#[tauri::command(async)]
pub fn reset_mission(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    session: String,
) -> Result<MissionStarted, String> {
    reset(&app, &missions, &session)
}

#[tauri::command(async)]
pub fn stop_mission(missions: State<'_, MissionState>, session: String) -> Result<(), String> {
    missions.lock().env.stop(&session).map_err(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_progress::Store;
    use std::path::{Path, PathBuf};

    const FIRST: &str = "terminal-first-steps";

    fn state() -> (AppState, MissionState) {
        let app = AppState {
            store: Mutex::new(Store::open(Path::new(":memory:")).unwrap()),
            export_dir: PathBuf::new(),
            log_dir: Default::default(),
            notice: None,
        };
        (
            app,
            MissionState::new(
                core_content::bundled_tracks().unwrap(),
                core_content::bundled_fail_lines().unwrap(),
            ),
        )
    }

    fn solve(app: &AppState, ms: &MissionState, session: &str) -> MissionReply {
        for line in ["whoami", "ls"] {
            assert!(input(app, ms, session, line).unwrap().result.is_none());
        }
        input(app, ms, session, "cat welcome.txt").unwrap()
    }

    #[test]
    fn root_denied_in_the_terminal_follows_the_tone_and_replays() {
        let (app, ms) = state();
        let settings = core_progress::Settings {
            tone: Tone::Senior,
            ..Default::default()
        };
        app.store().set_settings(settings).unwrap();
        let s = start(&app, &ms, FIRST).unwrap();
        let out = input(&app, &ms, &s.session, "mkdir /nope").unwrap().output;
        let replay = start(&app, &ms, FIRST).unwrap().log.pop().unwrap().output;
        for text in [out, replay] {
            assert!(
                ROOT_DENIED
                    .iter()
                    .any(|l| text.contains(&ms.say(Tone::Senior, l))),
                "{text}"
            );
            assert!(ROOT_DENIED.iter().all(|l| !text.contains(l)), "{text}");
        }
    }

    #[test]
    fn tone_applies_at_once_and_missing_lines_stay_original() {
        let (app, ms) = state();
        let say = |tone| {
            let settings = core_progress::Settings {
                tone,
                ..Default::default()
            };
            app.store().set_settings(settings).unwrap();
            let s = start(&app, &ms, FIRST).unwrap();
            let mistake = input(&app, &ms, &s.session, "sl").unwrap().mistake;
            (s.briefing, s.nudge, mistake.unwrap())
        };
        let original = say(Tone::Hoodman);
        let senior = say(Tone::Senior);
        let host = say(Tone::Host);
        assert!(original.0 != senior.0 && senior.0 != host.0);
        assert!(original.1 != senior.1 && senior.1 != host.1);
        assert!(original.2 != senior.2 && senior.2 != host.2);
        assert_eq!(ms.say(Tone::Host, "없는 대사"), "없는 대사");
    }

    #[test]
    fn one_line_with_several_commands_clears_once() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        let r = input(&app, &ms, &s.session, "whoami && ls; cat welcome.txt").unwrap();
        assert!(r.done.iter().all(|&d| d));
        // 한 줄로 셋을 이루면 구역 하나로 묶는다.
        assert_eq!(
            sections(&r.result.unwrap()),
            [(vec![0, 1, 2], vec!["whoami && ls; cat welcome.txt"])]
        );

        // 앞이 실패하면 뒤는 실행되지 않아 목표로 치지 않는다.
        let s = start(&app, &ms, FIRST).unwrap();
        let r = input(&app, &ms, &s.session, "cat nofile && whoami").unwrap();
        assert!(r.failed && r.done.iter().all(|&d| !d));
    }

    #[test]
    fn solving_alone_records_solo_once() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        let r = solve(&app, &ms, &s.session).result.unwrap();
        assert!(!r.assisted && !r.save_failed);
        assert_eq!(r.explain.len(), 3);
        let all = overview(&app, &ms).unwrap();
        assert_eq!(all.completions.len(), 1);
        assert!(!all.completions[0].assisted);
        assert!(input(&app, &ms, &s.session, "ls").unwrap().result.is_none());
    }

    #[test]
    fn any_hint_marks_assisted_until_solved_without_one() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        assert_eq!(hint(&app, &ms, &s.session).unwrap().unwrap().level, 1);
        assert!(solve(&app, &ms, &s.session).result.unwrap().assisted);
        assert!(overview(&app, &ms).unwrap().completions[0].assisted);

        // 처음부터 다시: 힌트도 처음으로. 힌트 없이 깨면 "완료"로 오른다.
        let again = reset(&app, &ms, &s.session).unwrap();
        assert!(again.done.iter().all(|d| !d));
        assert!(!solve(&app, &ms, &again.session).result.unwrap().assisted);
        assert!(!overview(&app, &ms).unwrap().completions[0].assisted);

        // 그 뒤 힌트를 써서 다시 깨도 "완료"는 남는다.
        let third = reset(&app, &ms, &again.session).unwrap();
        for level in 1..=3 {
            let h = hint(&app, &ms, &third.session).unwrap().unwrap();
            assert_eq!((h.goal, h.level), (0, level));
        }
        assert!(hint(&app, &ms, &third.session).unwrap().is_none());
        assert!(solve(&app, &ms, &third.session).result.unwrap().assisted);
        assert!(!overview(&app, &ms).unwrap().completions[0].assisted);
    }

    #[test]
    fn hints_follow_the_first_unfinished_goal() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        input(&app, &ms, &s.session, "whoami").unwrap();
        assert_eq!(hint(&app, &ms, &s.session).unwrap().unwrap().goal, 1);
    }

    #[test]
    fn mistakes_speak_only_when_defined() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        let r = input(&app, &ms, &s.session, "sl").unwrap();
        assert!(r.failed && r.mistake.is_some());
        let r = input(&app, &ms, &s.session, "nope").unwrap();
        assert!(r.failed && r.mistake.is_none());
        let r = input(&app, &ms, &s.session, "pwd").unwrap();
        assert!(!r.failed && r.mistake.is_none());
    }

    #[test]
    fn grep_c_clears_the_count_goal_with_a_quip() {
        let (app, ms) = state();
        let s = start(&app, &ms, "terminal-pipes").unwrap();
        let count = "grep -c fail visitors.log > count.txt";
        let r = input(&app, &ms, &s.session, count).unwrap();
        assert!(r.done[1] && r.mistake.is_some_and(|l| l.contains("파이프")));
        // 마지막 목표로 깨면 터미널에 남는다.
        let s = reset(&app, &ms, &s.session).unwrap();
        for line in [
            "grep fail visitors.log > fails.txt",
            "echo done >> memo.txt",
        ] {
            input(&app, &ms, &s.session, line).unwrap();
        }
        let r = input(&app, &ms, &s.session, count).unwrap();
        assert!(r.result.is_some() && r.output.contains("HoodMan: "));
    }

    #[test]
    fn missions_start_clean_and_reject_bad_ids() {
        let (app, ms) = state();
        let a = start(&app, &ms, FIRST).unwrap();
        input(&app, &ms, &a.session, "touch leftover").unwrap();
        let b = start(&app, &ms, "terminal-paths").unwrap();
        assert!(
            !input(&app, &ms, &b.session, "ls")
                .unwrap()
                .output
                .contains("leftover")
        );
        assert_eq!(
            input(&app, &ms, &a.session, "ls").unwrap_err(),
            "unknown_session"
        );
        assert_eq!(hint(&app, &ms, &a.session).unwrap_err(), "unknown_session");
        assert_eq!(start(&app, &ms, "../../etc").unwrap_err(), "unknown_lab");
        assert_eq!(input(&app, &ms, "../x", "ls").unwrap_err(), "invalid_input");
        assert_eq!(
            input(&app, &ms, &b.session, &"a".repeat(5000)).unwrap_err(),
            "invalid_input"
        );
        assert!(!overview(&app, &ms).unwrap().intro_seen);
    }

    #[test]
    fn losing_a_needed_file_is_flagged_until_it_returns() {
        let (app, ms) = state();
        // 해금은 화면 규칙이라 여기서는 바로 연다.
        let s = start(&app, &ms, "terminal-files").unwrap();
        let run = |line: &str| input(&app, &ms, &s.session, line).unwrap().missing;
        // 다른 곳으로 옮긴 것은 잃은 게 아니다.
        assert!(!run("mv Downloads/report.txt Documents/r.txt"));
        assert!(run("rm Documents/r.txt"));
        assert!(start(&app, &ms, "terminal-files").unwrap().missing);

        let s = start(&app, &ms, "terminal-files").unwrap();
        let run = |line: &str| input(&app, &ms, &s.session, line).unwrap().missing;
        assert!(!run("touch Downloads/report.txt"));
        // 그 파일이 필요한 목표를 깬 뒤에는 지워도 상관없다.
        assert!(!run("mkdir Documents/reports"));
        assert!(!run("mv Downloads/report.txt Documents/reports/"));
        assert!(!run("rm Documents/reports/report.txt"));
    }

    #[test]
    fn resume_replays_state_and_reset_forgets() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        assert!(!s.resumed);
        input(&app, &ms, &s.session, "whoami").unwrap();
        input(&app, &ms, &s.session, "touch made").unwrap();
        input(&app, &ms, &s.session, "sl").unwrap();
        for _ in 0..3 {
            hint(&app, &ms, &s.session).unwrap();
        }

        let again = start(&app, &ms, FIRST).unwrap();
        assert!(again.resumed);
        assert_eq!(again.done, [true, false, false]);
        assert_eq!(again.log.len(), 3);
        assert_eq!(again.log[0].line, "whoami");
        assert_eq!(again.hints.len(), 3);
        assert!(
            input(&app, &ms, &again.session, "ls")
                .unwrap()
                .output
                .contains("made")
        );
        // 이어 받아도 정답을 본 기록은 남는다.
        let r = input(&app, &ms, &again.session, "cat welcome.txt").unwrap();
        let result = r.result.unwrap();
        assert!(result.assisted);
        // 이어 받으며 다시 실행한 줄도 목표별로 나뉜다. 둘러본 줄은 다음 목표에 붙는다.
        assert_eq!(
            sections(&result),
            [
                (vec![0], vec!["whoami"]),
                (vec![1], vec!["touch made", "ls"]),
                (vec![2], vec!["cat welcome.txt"]),
            ]
        );
        assert_eq!(result.sections[2].answer, ["cat ~/welcome.txt"]);
        // 끝낸 미션은 처음부터.
        let done = start(&app, &ms, FIRST).unwrap();
        assert!(!done.resumed);

        input(&app, &ms, &done.session, "whoami").unwrap();
        reset(&app, &ms, &done.session).unwrap();
        assert!(!start(&app, &ms, FIRST).unwrap().resumed);

        app.store().save_run(FIRST, "broken").unwrap();
        assert!(!start(&app, &ms, FIRST).unwrap().resumed);
    }

    #[test]
    fn nano_saves_are_graded_and_replayed_on_resume() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        input(&app, &ms, &s.session, "whoami").unwrap();
        let saved = input(&app, &ms, &s.session, "\0note.txt\0student\n").unwrap();
        assert!(!saved.failed && saved.mistake.is_none());

        let again = start(&app, &ms, FIRST).unwrap();
        assert!(again.resumed);
        // 저장은 파일만 되살리고 화면에는 그리지 않는다.
        assert_eq!(again.log.len(), 1);
        let shown = input(&app, &ms, &again.session, "cat note.txt").unwrap();
        assert_eq!(shown.output, "student\n");
    }

    type Shown<'a> = (Vec<usize>, Vec<&'a str>);

    fn sections(result: &MissionResult) -> Vec<Shown<'_>> {
        result
            .sections
            .iter()
            .map(|s| {
                let commands = s.commands.iter().map(String::as_str).collect();
                (s.goals.clone(), commands)
            })
            .collect()
    }

    fn play(app: &AppState, ms: &MissionState, session: &str, lines: &[&str]) -> MissionResult {
        let (last, rest) = lines.split_last().unwrap();
        for line in rest {
            assert!(input(app, ms, session, line).unwrap().result.is_none());
        }
        input(app, ms, session, last).unwrap().result.unwrap()
    }

    #[test]
    fn goals_out_of_order_are_listed_in_goal_order() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        let r = play(
            &app,
            &ms,
            &s.session,
            &["ls", "sl", "whoami", "cat welcome.txt"],
        );
        assert_eq!(
            sections(&r),
            [
                (vec![0], vec!["whoami"]),
                (vec![1], vec!["ls"]),
                (vec![2], vec!["cat welcome.txt"]),
            ]
        );
    }

    #[test]
    fn sudo_less_and_multiline_commands_are_shown_as_typed() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        // 끝나지 않은 여러 줄은 한 명령으로 묶고, Ctrl+C로 버린 줄은 남기지 않는다.
        let lines = [
            "for a in 1; do",
            "\x03",
            "sudo whoami",
            "for f in .; do",
            "  ls $f",
            "done",
            "less welcome.txt",
        ];
        assert_eq!(
            sections(&play(&app, &ms, &s.session, &lines)),
            [
                (vec![0], vec!["sudo whoami"]),
                (vec![1], vec!["for f in .; do\n  ls $f\ndone"]),
                (vec![2], vec!["less welcome.txt"]),
            ]
        );
    }

    #[test]
    fn goals_met_by_a_nano_save_show_the_line_that_opened_nano() {
        let (app, ms) = state();
        let s = start(&app, &ms, "log-spray").unwrap();
        let save = |name: &str, text: &str| format!("\0~/{name}\0{text}\n");
        let loud = save("loud.txt", "203.0.113.50");
        let spray = save("spray.txt", "198.51.100.77");
        // 저장 한 번에 목표 하나씩, 같은 nano에서 두 번.
        for line in ["ls", "nano memo", loud.as_str(), spray.as_str()] {
            input(&app, &ms, &s.session, line).unwrap();
        }
        // 이어 받아도 같다.
        let again = start(&app, &ms, "log-spray").unwrap();
        let r = play(
            &app,
            &ms,
            &again.session,
            &[
                "echo 12 > ~/count.txt",
                "nano ~/victim.txt",
                &save("victim.txt", "minji"),
            ],
        );
        assert_eq!(
            sections(&r),
            [
                (vec![0], vec!["ls", "nano memo"]),
                (vec![1], vec!["nano memo"]),
                (vec![2], vec!["echo 12 > ~/count.txt"]),
                (vec![3], vec!["nano ~/victim.txt"]),
            ]
        );
    }

    const BOSS: &str = "terminal-hoodinal";
    const SOLUTION: &[&str] = &[
        "mkdir evidence",
        "cp /srv/site/logs/access.log evidence/",
        "mv /srv/site/uploads/.sync.sh evidence/",
        "chmod 600 evidence/.sync.sh",
        "echo 203.0.113.66 > evidence/report.txt",
        "grep 203.0.113.66 evidence/access.log | wc -l >> evidence/report.txt",
        "chmod 644 /srv/site/index.html /srv/site/menu.txt",
        "chmod 600 /srv/site/config.env",
        "rm -r /tmp/.x11-cache",
    ];

    #[test]
    fn runs_saved_under_the_old_account_start_over_only_when_they_no_longer_fit() {
        let (app, ms) = state();
        let s = start(&app, &ms, FIRST).unwrap();
        solve(&app, &ms, &s.session);
        let save = |line: &str| {
            let json = format!(r#"{{"lines":["{line}","mkdir made"],"hints":[0,0,0]}}"#);
            app.store().save_run("terminal-files", &json).unwrap();
        };

        save("cd /home/student/Documents");
        let s = start(&app, &ms, "terminal-files").unwrap();
        assert!(!s.resumed && s.log.is_empty() && s.done.iter().all(|d| !d));
        assert!(app.store().run("terminal-files").unwrap().is_none());

        save("cd Documents");
        assert!(start(&app, &ms, "terminal-files").unwrap().resumed);
        assert_eq!(overview(&app, &ms).unwrap().completions.len(), 1);
    }

    #[test]
    fn boss_is_graded_only_by_check_and_records_solo() {
        let (app, ms) = state();
        let s = start(&app, &ms, BOSS).unwrap();
        assert!(s.placement);
        assert!(hint(&app, &ms, &s.session).unwrap().is_none());
        for line in SOLUTION {
            let r = input(&app, &ms, &s.session, line).unwrap();
            assert!(r.result.is_none() && !r.game_over && r.done.iter().all(|d| !d));
        }
        // 다 풀고 나갔다 와도 확인 전까지는 이어서 한다.
        let again = start(&app, &ms, BOSS).unwrap();
        assert!(again.resumed && again.done.iter().all(|d| !d));
        let Checked::Cleared { result } = check(&app, &ms, &again.session).unwrap() else {
            panic!("격파해야 한다");
        };
        assert!(!result.assisted && !result.save_failed);
        let all = overview(&app, &ms).unwrap();
        assert_eq!(all.completions.len(), 1);
        assert!(!all.completions[0].assisted);
        // 격파 뒤에는 망가뜨려도 게임오버가 아니다.
        let r = input(&app, &ms, &again.session, "rm /srv/site/index.html").unwrap();
        assert!(!r.game_over);
        assert!(!start(&app, &ms, BOSS).unwrap().resumed);
    }

    #[test]
    fn failed_check_restarts_with_lines_that_do_not_repeat() {
        let (app, ms) = state();
        let mut session = start(&app, &ms, BOSS).unwrap().session;
        let mut seen = std::collections::HashSet::new();
        for i in 0..55 {
            input(&app, &ms, &session, "touch leftover").unwrap();
            let Checked::Failed {
                line, restarted, ..
            } = check(&app, &ms, &session).unwrap()
            else {
                panic!("실패해야 한다");
            };
            assert!(seen.insert(line), "{i}번째에 겹쳤다");
            assert!(!restarted.resumed);
            session = restarted.session;
        }
        assert!(
            !input(&app, &ms, &session, "ls")
                .unwrap()
                .output
                .contains("leftover")
        );
        // 다 쓰면 다시 처음부터 뽑는다.
        assert!(matches!(
            check(&app, &ms, &session).unwrap(),
            Checked::Failed { .. }
        ));
        assert!(overview(&app, &ms).unwrap().completions.is_empty());
        let first = start(&app, &ms, FIRST).unwrap();
        assert_eq!(
            check(&app, &ms, &first.session).unwrap_err(),
            "invalid_input"
        );
    }

    #[test]
    fn failed_check_tells_only_how_many_goals_are_met() {
        let (app, ms) = state();
        let met_after = |lines: &[&str]| {
            let s = start(&app, &ms, BOSS).unwrap().session;
            for line in lines {
                input(&app, &ms, &s, line).unwrap();
            }
            match check(&app, &ms, &s).unwrap() {
                Checked::Failed { met, .. } => met,
                Checked::Cleared { .. } => panic!("실패해야 한다"),
            }
        };
        let none = met_after(&[]);
        // 마지막 정리(.x11-cache 삭제)만 빼면 목표 하나가 빈다.
        let almost = met_after(&SOLUTION[..SOLUTION.len() - 1]);
        assert_eq!(almost, 6);
        assert!(none < almost);
    }

    #[test]
    fn losing_evidence_is_game_over_until_reset() {
        let (app, ms) = state();
        let s = start(&app, &ms, BOSS).unwrap();
        input(&app, &ms, &s.session, "mkdir evidence").unwrap();
        let r = input(&app, &ms, &s.session, "rm /srv/site/logs/access.log").unwrap();
        assert!(r.game_over);
        assert_eq!(check(&app, &ms, &s.session).unwrap_err(), "unknown_session");
        assert!(!start(&app, &ms, BOSS).unwrap().resumed);
        let s = start(&app, &ms, BOSS).unwrap();
        input(&app, &ms, &s.session, "rm /srv/site/uploads/.sync.sh").unwrap();
        let again = reset(&app, &ms, &s.session).unwrap();
        assert!(!input(&app, &ms, &again.session, "ls").unwrap().game_over);
    }

    #[test]
    fn game_over_by_redirecting_onto_the_input_says_why() {
        let (app, ms) = state();
        let lost = |line: &str| {
            let s = start(&app, &ms, BOSS).unwrap();
            let r = input(&app, &ms, &s.session, line).unwrap();
            assert!(r.game_over, "{line}");
            r.reason
        };
        for line in [
            "sort /srv/site/index.html > /srv/site/index.html",
            "cd /srv/site; tr a-z A-Z < menu.txt > menu.txt",
        ] {
            let why = lost(line).unwrap();
            assert!(why.contains("> 뒤의 파일부터 비워요"), "{line}: {why}");
        }
        // 그냥 덮어쓴 것은 이 설명이 아니다.
        assert_eq!(lost("echo x > /srv/site/index.html"), None);
        assert_eq!(lost("rm /srv/site/logs/access.log"), None);
        assert_eq!(lost("sudo rm /srv/site/logs/access.log"), None);
    }
}
