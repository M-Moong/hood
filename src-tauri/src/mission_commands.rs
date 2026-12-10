//! 미션 IPC command. 얇은 어댑터: 입력 검증·진행도 기록만 하고 시뮬레이션은 `core-lab-env`가 맡는다.
//! 실제 셸·프로세스·파일·네트워크를 쓰지 않는다 (ADR 0002).
use crate::commands::{AppState, storage};
use core_content::{Card, Mission, Track};
use core_lab_env::{EnvConfig, EnvError, LabEnv, View};
use core_progress::Completion;
use serde::Serialize;
use std::sync::{Mutex, MutexGuard};
use tauri::State;

/// 정답 명령까지 연 힌트 단계.
const ANSWER: u8 = 3;

/// 진행 중인 미션 하나(환경은 동시에 하나뿐이다).
struct Run {
    session: String,
    mission: String,
    done: Vec<bool>,
    /// 목표별로 연 힌트 단계(0~3).
    hints: Vec<u8>,
}

struct Inner {
    env: LabEnv,
    run: Option<Run>,
}

pub struct MissionState {
    tracks: Vec<Track>,
    inner: Mutex<Inner>,
}

impl MissionState {
    pub fn new(tracks: Vec<Track>) -> Self {
        let defs = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .map(Mission::lab_def)
            .collect();
        Self {
            tracks,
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
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionResult {
    assisted: bool,
    line: String,
    explain: Vec<String>,
    /// 끝냈는데 진행도를 저장하지 못했다.
    save_failed: bool,
}

#[derive(Debug, Serialize)]
pub struct MissionReply {
    output: String,
    clear: bool,
    prompt: String,
    done: Vec<bool>,
    failed: bool,
    /// 흔한 실수일 때 HoodMan의 한마디.
    mistake: Option<String>,
    /// 이번 입력으로 미션을 끝냈을 때만 있다.
    result: Option<MissionResult>,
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

/// 환경을 막 만들었거나 초기화했을 때: 진행 상태를 새로 두고 화면 정보를 돌려준다.
fn begin(missions: &MissionState, inner: &mut Inner, v: View) -> Result<MissionStarted, String> {
    let m = missions.mission(&v.lab_id)?;
    inner.run = Some(Run {
        session: v.session.clone(),
        mission: m.id.clone(),
        done: v.goals.clone(),
        hints: vec![0; m.goals.len()],
    });
    Ok(MissionStarted {
        session: v.session,
        mission_id: v.lab_id,
        briefing: m.briefing.clone(),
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
        nudge: m.nudge.clone(),
    })
}

fn start(missions: &MissionState, mission_id: &str) -> Result<MissionStarted, String> {
    let mut inner = missions.lock();
    let v = inner.env.start(mission_id).map_err(code)?;
    begin(missions, &mut inner, v)
}

fn reset(missions: &MissionState, session: &str) -> Result<MissionStarted, String> {
    let mut inner = missions.lock();
    let v = inner.env.reset(session).map_err(code)?;
    begin(missions, &mut inner, v)
}

fn input(
    app: &AppState,
    missions: &MissionState,
    session: &str,
    line: &str,
) -> Result<MissionReply, String> {
    let mut inner = missions.lock();
    let r = inner.env.input(session, line).map_err(code)?;
    let run = run_of(&mut inner.run, session)?;
    let m = missions.mission(&run.mission)?;
    let progressed = r.goals.iter().zip(&run.done).any(|(now, was)| *now && !was);
    run.done = r.goals.clone();
    let result = r.newly_completed.then(|| {
        let assisted = run.hints.contains(&ANSWER);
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
            line: line.clone(),
            explain: m.success.explain.clone(),
            save_failed,
        }
    });
    Ok(MissionReply {
        output: r.output,
        clear: r.clear,
        prompt: r.prompt,
        done: r.goals,
        failed: r.failed,
        mistake: (!progressed)
            .then(|| m.mistake(line))
            .flatten()
            .map(str::to_string),
        result,
    })
}

/// 아직 못 끝낸 첫 목표의 다음 힌트. 더 없으면 `None`.
fn hint(missions: &MissionState, session: &str) -> Result<Option<HintView>, String> {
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
    run.hints[goal] += 1;
    let h = &m.goals[goal].hint;
    let text = match run.hints[goal] {
        1 => h.direction.clone(),
        2 => h.command.clone(),
        _ => h.answer.join("\n"),
    };
    Ok(Some(HintView {
        goal,
        level: run.hints[goal],
        text,
    }))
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
    missions: State<'_, MissionState>,
    mission_id: String,
) -> Result<MissionStarted, String> {
    start(&missions, &mission_id)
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
    missions: State<'_, MissionState>,
    session: String,
) -> Result<Option<HintView>, String> {
    hint(&missions, &session)
}

/// 환경을 버리고 처음 상태로 다시 만든다.
#[tauri::command(async)]
pub fn reset_mission(
    missions: State<'_, MissionState>,
    session: String,
) -> Result<MissionStarted, String> {
    reset(&missions, &session)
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
        };
        (
            app,
            MissionState::new(core_content::bundled_tracks().unwrap()),
        )
    }

    fn solve(app: &AppState, ms: &MissionState, session: &str) -> MissionReply {
        for line in ["whoami", "ls"] {
            assert!(input(app, ms, session, line).unwrap().result.is_none());
        }
        input(app, ms, session, "cat welcome.txt").unwrap()
    }

    #[test]
    fn solving_alone_records_solo_once() {
        let (app, ms) = state();
        let s = start(&ms, FIRST).unwrap();
        // 방향·명령 힌트는 "혼자 완료"를 깨지 않는다.
        assert_eq!(hint(&ms, &s.session).unwrap().unwrap().level, 1);
        assert_eq!(hint(&ms, &s.session).unwrap().unwrap().level, 2);
        let r = solve(&app, &ms, &s.session).result.unwrap();
        assert!(!r.assisted && !r.save_failed);
        assert_eq!(r.explain.len(), 3);
        let all = overview(&app, &ms).unwrap();
        assert_eq!(all.completions.len(), 1);
        assert!(!all.completions[0].assisted);
        assert!(input(&app, &ms, &s.session, "ls").unwrap().result.is_none());
    }

    #[test]
    fn seeing_an_answer_marks_assisted_until_solved_alone() {
        let (app, ms) = state();
        let s = start(&ms, FIRST).unwrap();
        for level in 1..=3 {
            let h = hint(&ms, &s.session).unwrap().unwrap();
            assert_eq!((h.goal, h.level), (0, level));
        }
        assert!(hint(&ms, &s.session).unwrap().is_none());
        assert!(solve(&app, &ms, &s.session).result.unwrap().assisted);
        assert!(overview(&app, &ms).unwrap().completions[0].assisted);

        // 처음부터 다시: 힌트도 처음으로.
        let again = reset(&ms, &s.session).unwrap();
        assert!(again.done.iter().all(|d| !d));
        assert!(!solve(&app, &ms, &again.session).result.unwrap().assisted);
        assert!(!overview(&app, &ms).unwrap().completions[0].assisted);
    }

    #[test]
    fn hints_follow_the_first_unfinished_goal() {
        let (app, ms) = state();
        let s = start(&ms, FIRST).unwrap();
        input(&app, &ms, &s.session, "whoami").unwrap();
        assert_eq!(hint(&ms, &s.session).unwrap().unwrap().goal, 1);
    }

    #[test]
    fn mistakes_speak_only_when_defined() {
        let (app, ms) = state();
        let s = start(&ms, FIRST).unwrap();
        let r = input(&app, &ms, &s.session, "sl").unwrap();
        assert!(r.failed && r.mistake.is_some());
        let r = input(&app, &ms, &s.session, "nope").unwrap();
        assert!(r.failed && r.mistake.is_none());
        let r = input(&app, &ms, &s.session, "pwd").unwrap();
        assert!(!r.failed && r.mistake.is_none());
    }

    #[test]
    fn missions_start_clean_and_reject_bad_ids() {
        let (app, ms) = state();
        let a = start(&ms, FIRST).unwrap();
        input(&app, &ms, &a.session, "touch leftover").unwrap();
        let b = start(&ms, "terminal-paths").unwrap();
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
        assert_eq!(hint(&ms, &a.session).unwrap_err(), "unknown_session");
        assert_eq!(start(&ms, "../../etc").unwrap_err(), "unknown_lab");
        assert_eq!(input(&app, &ms, "../x", "ls").unwrap_err(), "invalid_input");
        assert_eq!(
            input(&app, &ms, &b.session, &"a".repeat(5000)).unwrap_err(),
            "invalid_input"
        );
        assert!(!overview(&app, &ms).unwrap().intro_seen);
    }
}
