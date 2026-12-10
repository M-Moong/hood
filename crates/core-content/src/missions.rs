//! 미션 콘텐츠: `missions/tracks.yaml` + `missions/<트랙>/<미션 id>.yaml`(미션당 파일 하나).
//! 미션에는 실행할 코드가 없고, 채점은 `core-lab-engine`의 `Check`만 쓴다 (ADR 0004).
use crate::{ContentError, FILES, check_id, check_text, err, load, yaml};
use core_lab_engine::{Check, FileDef, GoalDef, GroupDef, LabDef, LabSession, Limits, UserDef};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub description: String,
    /// 확인 미션이 맨 앞, 그다음 `order` 순. 비어 있으면 "준비 중".
    pub missions: Vec<Mission>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    /// 파일 이름에서 온다.
    #[serde(skip)]
    pub id: String,
    pub title: String,
    order: u32,
    /// 확인 미션: 통과하면 트랙 전체를 건너뛴다.
    #[serde(default)]
    pub placement: bool,
    pub minutes: u32,
    /// HoodMan 브리핑 1~3줄.
    pub briefing: String,
    user: String,
    cwd: String,
    #[serde(default)]
    groups: Vec<GroupDef>,
    #[serde(default)]
    users: Vec<UserDef>,
    #[serde(default)]
    files: Vec<FileDef>,
    pub goals: Vec<MissionGoal>,
    #[serde(default)]
    mistakes: Vec<Mistake>,
    /// 진행이 막혔을 때 힌트를 권하는 대사.
    pub nudge: String,
    pub success: Success,
    pub cards: Vec<Card>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissionGoal {
    pub id: String,
    pub text: String,
    check: Check,
    pub hint: Hint,
}

/// 힌트 3단계: 방향 → 명령 이름 → 정답 명령.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hint {
    pub direction: String,
    pub command: String,
    pub answer: Vec<String>,
}

/// 흔한 실수: 첫 낱말이 `command`이고(`arg`가 있으면 같은 인자가 있을 때) `line`을 말한다. 대소문자를 가린다.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mistake {
    command: String,
    arg: Option<String>,
    line: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Success {
    pub line: String,
    /// 정답을 보고 끝냈을 때의 대사.
    pub assisted: String,
    /// "방금 한 일과 왜 됐는지" 세 줄.
    pub explain: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub body: String,
    /// 파일에는 레슨 id를 적고, 로드할 때 그 레슨 본문으로 바꾼다("더 보기").
    #[serde(default)]
    pub more: Option<String>,
}

impl Mission {
    /// 미션의 환경·목표 부분. `core-lab-env`가 그대로 돌린다.
    pub fn lab_def(&self) -> LabDef {
        LabDef {
            id: self.id.clone(),
            title: self.title.clone(),
            summary: self.briefing.clone(),
            order: self.order,
            minutes: self.minutes,
            intro: self.briefing.clone(),
            user: self.user.clone(),
            cwd: self.cwd.clone(),
            groups: self.groups.clone(),
            users: self.users.clone(),
            files: self.files.clone(),
            goals: self
                .goals
                .iter()
                .map(|g| GoalDef {
                    id: g.id.clone(),
                    text: g.text.clone(),
                    check: g.check.clone(),
                })
                .collect(),
            hints: Vec::new(),
            web: None,
        }
    }

    /// 입력한 줄이 미리 정해 둔 흔한 실수면 그 대사.
    pub fn mistake(&self, line: &str) -> Option<&str> {
        // `Downloads/`와 `Downloads`는 같게 보되 `/`는 그대로 둔다.
        fn trim(a: &str) -> &str {
            match a.trim_end_matches('/') {
                "" => a,
                t => t,
            }
        }
        let mut words = line.split_whitespace();
        let command = words.next()?;
        let args: Vec<&str> = words.map(trim).collect();
        self.mistakes
            .iter()
            .find(|m| {
                m.command == command && m.arg.as_deref().is_none_or(|a| args.contains(&trim(a)))
            })
            .map(|m| m.line.as_str())
    }

    fn validate(&self, file: &str) -> Result<(), ContentError> {
        check_id(file, &self.id)?;
        check_text(file, "title", &self.title)?;
        check_text(file, "briefing", &self.briefing)?;
        if self.briefing.trim().lines().count() > 3 {
            return Err(err(file, "briefing은 3줄 이하여야 합니다"));
        }
        if !(2..=4).contains(&self.goals.len()) {
            return Err(err(file, "목표는 2~4개여야 합니다"));
        }
        for g in &self.goals {
            check_text(file, "hint.direction", &g.hint.direction)?;
            check_text(file, "hint.command", &g.hint.command)?;
            check_text(file, "hint.answer", &g.hint.answer.join("\n"))?;
        }
        for m in &self.mistakes {
            check_text(file, "mistakes.command", &m.command)?;
            check_text(file, "mistakes.line", &m.line)?;
        }
        check_text(file, "nudge", &self.nudge)?;
        check_text(file, "success.line", &self.success.line)?;
        check_text(file, "success.assisted", &self.success.assisted)?;
        if self.success.explain.len() != 3 {
            return Err(err(file, "success.explain은 3줄이어야 합니다"));
        }
        if !(1..=2).contains(&self.cards.len()) {
            return Err(err(file, "개념 카드는 1~2장이어야 합니다"));
        }
        LabSession::new(&self.lab_def(), Limits::default())
            .map_err(|e| err(file, e.to_string()))?;
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TrackMeta {
    id: String,
    title: String,
    description: String,
}

const TRACKS: &str = "missions/tracks.yaml";

pub fn bundled_tracks() -> Result<Vec<Track>, ContentError> {
    load_tracks(FILES)
}

pub fn load_tracks(files: &[(&str, &str)]) -> Result<Vec<Track>, ContentError> {
    let lessons: Vec<_> = load(files)?.into_iter().flat_map(|c| c.lessons).collect();
    let text = files
        .iter()
        .find(|(file, _)| *file == TRACKS)
        .ok_or_else(|| err(TRACKS, "파일이 없습니다"))?
        .1;
    let metas: Vec<TrackMeta> = yaml(TRACKS, text)?;
    let mut tracks: Vec<Track> = Vec::new();
    for meta in metas {
        check_id(TRACKS, &meta.id)?;
        check_text(TRACKS, "title", &meta.title)?;
        check_text(TRACKS, "description", &meta.description)?;
        if tracks.iter().any(|t| t.id == meta.id) {
            return Err(err(TRACKS, format!("중복된 트랙 id: {}", meta.id)));
        }
        tracks.push(Track {
            id: meta.id,
            title: meta.title,
            description: meta.description,
            missions: Vec::new(),
        });
    }

    let (mut ids, mut card_ids) = (HashSet::new(), HashSet::new());
    for &(file, text) in files {
        let Some(rest) = file.strip_prefix("missions/").filter(|_| file != TRACKS) else {
            continue;
        };
        let (track, id) = rest
            .strip_suffix(".yaml")
            .and_then(|r| r.split_once('/'))
            .filter(|(_, id)| !id.contains('/'))
            .ok_or_else(|| err(file, "missions/<트랙>/<id>.yaml 형식이 아닙니다"))?;
        let track = tracks
            .iter_mut()
            .find(|t| t.id == track)
            .ok_or_else(|| err(file, "tracks.yaml에 없는 트랙입니다"))?;
        let mut mission: Mission = yaml(file, text)?;
        mission.id = id.to_string();
        mission.validate(file)?;
        if !ids.insert(mission.id.clone()) {
            return Err(err(file, format!("중복된 미션 id: {id}")));
        }
        for card in &mut mission.cards {
            check_id(file, &card.id)?;
            check_text(file, "cards.title", &card.title)?;
            check_text(file, "cards.body", &card.body)?;
            if !card_ids.insert(card.id.clone()) {
                return Err(err(file, format!("중복된 카드 id: {}", card.id)));
            }
            if let Some(lesson) = card.more.take() {
                let body = lessons.iter().find(|l| l.id == lesson).map(|l| &l.body);
                card.more = Some(
                    body.ok_or_else(|| err(file, format!("없는 레슨입니다: {lesson}")))?
                        .clone(),
                );
            }
        }
        if track
            .missions
            .iter()
            .any(|m| (m.placement && mission.placement) || m.order == mission.order)
        {
            return Err(err(file, "order나 확인 미션이 겹칩니다"));
        }
        track.missions.push(mission);
    }
    for track in &mut tracks {
        track.missions.sort_by_key(|m| (!m.placement, m.order));
    }
    Ok(tracks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_lab_engine::Session;

    const LIST: (&str, &str) = (
        TRACKS,
        "- { id: t, title: 트랙, description: 설명 }\n- { id: later, title: 나중, description: 설명 }\n",
    );
    const MISSION: &str = r#"
title: 미션
order: 1
minutes: 5
briefing: 해 봐라
user: s
cwd: /home/s
groups: [{ name: s, gid: 1000 }]
users: [{ name: s, uid: 1000, gid: 1000 }]
files: [{ path: /home/s, dir: true }]
goals:
  - { id: a, text: A, check: { type: ran, command: ls }, hint: { direction: d, command: c, answer: [ls] } }
  - { id: b, text: B, check: { type: ran, command: pwd }, hint: { direction: d, command: c, answer: [pwd] } }
mistakes:
  - { command: cd, arg: downloads, line: 대문자 }
  - { command: sl, line: 오타 }
  - { command: rm, arg: /, line: 뿌리 }
nudge: n
success: { line: l, assisted: a, explain: [x, y, z] }
cards: [{ id: card, title: 카드, body: 본문 }]
"#;

    fn mission(text: &str) -> Result<Vec<Track>, ContentError> {
        load_tracks(&[LIST, ("missions/t/m.yaml", text)])
    }

    #[test]
    fn loads_missions_into_tracks() {
        let tracks = mission(MISSION).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].missions[0].id, "m");
        assert!(tracks[1].missions.is_empty());
    }

    #[test]
    fn mistakes_match_whole_words_and_case() {
        let tracks = mission(MISSION).unwrap();
        let m = &tracks[0].missions[0];
        assert_eq!(m.mistake("cd downloads"), Some("대문자"));
        assert_eq!(m.mistake("  cd   downloads/ "), Some("대문자"));
        assert_eq!(m.mistake("sl -a"), Some("오타"));
        assert_eq!(m.mistake("rm -r /"), Some("뿌리"));
        for ok in ["cd Downloads", "cd downloads2", "ls", "", "rm -r /tmp"] {
            assert_eq!(m.mistake(ok), None, "{ok}");
        }
    }

    #[test]
    fn bad_missions_name_the_file() {
        let cases = [
            MISSION.replace("order: 1", "order: 1\nrun: rm"),
            MISSION.replace("briefing: 해 봐라", "briefing: \"1\\n2\\n3\\n4\""),
            MISSION.replace("explain: [x, y, z]", "explain: [x]"),
            MISSION.replace("answer: [ls]", "answer: []"),
            MISSION.replace("type: ran, command: ls", "type: shell"),
            MISSION.replace("user: s\n", "user: nobody\n"),
            MISSION.replace("body: 본문", "body: 본문, more: no-lesson"),
            MISSION.replace("  - { id: b,", "  # { id: b,"),
        ];
        for text in &cases {
            let e = mission(text).unwrap_err();
            assert_eq!(e.file, "missions/t/m.yaml", "{}", e.reason);
        }
        assert_eq!(
            load_tracks(&[LIST, ("missions/zz/m.yaml", MISSION)])
                .unwrap_err()
                .file,
            "missions/zz/m.yaml"
        );
    }

    fn session(m: &Mission) -> Session {
        Session::new(&m.lab_def(), Limits::default()).unwrap()
    }

    #[test]
    fn bundled_terminal_track_shape() {
        let tracks = bundled_tracks().unwrap();
        let ids: Vec<_> = tracks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["terminal", "logs", "web", "sqli"]);
        assert!(tracks[1..].iter().all(|t| t.missions.is_empty()));
        let terminal = &tracks[0].missions;
        assert!(terminal[0].placement);
        assert!(terminal[1..].iter().all(|m| !m.placement));
        assert!((5..=6).contains(&(terminal.len() - 1)));
        assert_eq!(terminal[1].id, "terminal-first-steps");
        assert!(
            terminal
                .iter()
                .any(|m| m.cards.iter().any(|c| c.more.is_some()))
        );
    }

    /// 정답 힌트를 차례로 치면 모든 번들 미션이 끝나고, 시작하자마자 달성되는 목표는 없다.
    #[test]
    fn every_bundled_mission_is_solved_by_its_answers() {
        for m in bundled_tracks().unwrap().iter().flat_map(|t| &t.missions) {
            let mut s = session(m);
            s.run("help");
            assert!(s.goals().iter().all(|g| !g), "{}: 시작부터 달성", m.id);
            for (i, goal) in m.goals.iter().enumerate() {
                for line in &goal.hint.answer {
                    s.run(line);
                }
                assert!(
                    s.goals()[i],
                    "{}: {} 정답이 목표를 달성하지 않음",
                    m.id,
                    goal.id
                );
            }
            assert!(s.is_complete(), "{}", m.id);
        }
    }

    /// 흔한 실수로 정한 입력은 새 환경에서 어떤 목표도 달성하지 않는다.
    #[test]
    fn bundled_mistakes_do_not_complete_goals() {
        for m in bundled_tracks().unwrap().iter().flat_map(|t| &t.missions) {
            for mistake in &m.mistakes {
                let line = match &mistake.arg {
                    Some(arg) => format!("{} {arg}", mistake.command),
                    None => mistake.command.clone(),
                };
                assert_eq!(
                    m.mistake(&line),
                    Some(mistake.line.as_str()),
                    "{}: {line}",
                    m.id
                );
                let mut s = session(m);
                s.run(&line);
                assert!(s.goals().iter().all(|g| !g), "{}: {line}", m.id);
            }
        }
    }
}
