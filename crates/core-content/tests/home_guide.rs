//! 홈의 예시 데이터(`daily.json`, `commands.json`)가 실습 엔진이 실제로 내는 결과와 같은지.
use core_lab_engine::{LabDef, Limits, Session};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

include!("support/columns.rs");

#[derive(Deserialize)]
struct Run {
    command: String,
    output: String,
}

#[derive(Deserialize)]
struct Daily {
    lab: LabDef,
    shown: BTreeMap<String, String>,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
struct Question {
    show: Option<String>,
    command: String,
    choices: Vec<String>,
    answer: usize,
}

/// 홈의 "오늘의 한 문제"(`src/pages/daily.json`): 정답 보기가 엔진 출력과 같은지(앞뒤 공백 제외).
#[test]
fn daily_questions_match_the_engine() {
    let daily: Daily =
        serde_saphyr::from_str(include_str!("../../../src/pages/daily.json")).unwrap();
    let run = |command: &str| {
        let mut session = Session::new(&daily.lab, Limits::default()).unwrap();
        session.run(command).text.trim().to_owned()
    };
    for (command, output) in &daily.shown {
        assert_eq!(&run(command), output, "{command}");
    }
    assert_eq!(daily.questions.len(), 30);
    let mut seen = HashSet::new();
    for q in &daily.questions {
        assert!(seen.insert(&q.command), "겹치는 문제: {}", q.command);
        assert_eq!(
            q.choices.iter().collect::<HashSet<_>>().len(),
            3,
            "{}",
            q.command
        );
        assert_eq!(run(&q.command), q.choices[q.answer].trim(), "{}", q.command);
        if let Some(show) = &q.show {
            assert!(daily.shown.contains_key(show), "{show}");
        }
    }
}

#[derive(Deserialize)]
struct Commands {
    lab: LabDef,
    examples: BTreeMap<String, Run>,
}

/// 홈 명령 설명의 예시(`src/pages/commands.json`): 적힌 출력이 터미널 화면의 엔진 출력과 같은지. 예시마다 새 세션.
#[test]
fn command_examples_match_the_engine() {
    let all: Commands =
        serde_saphyr::from_str(include_str!("../../../src/pages/commands.json")).unwrap();
    for (key, run) in &all.examples {
        let mut session = Session::new(&all.lab, Limits::default()).unwrap();
        session.mark_listings();
        let got = columns(&session.run(&run.command).text);
        assert_eq!(got, run.output, "{key}");
    }
}
