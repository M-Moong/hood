//! 홈 가이드(`src/pages/guide.json`)의 예시 출력이 실습 엔진이 실제로 내는 결과와 같은지.
use core_lab_engine::{LabDef, Limits, Session};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Deserialize)]
struct Guide {
    lab: LabDef,
    permission: Vec<Run>,
    logs: Vec<Run>,
    web: Vec<Run>,
    sql: Vec<Run>,
}

#[derive(Deserialize)]
struct Run {
    command: String,
    output: String,
}

#[test]
fn home_guide_examples_match_the_engine() {
    let guide: Guide =
        serde_saphyr::from_str(include_str!("../../../src/pages/guide.json")).unwrap();
    let mut session = Session::new(&guide.lab, Limits::default()).unwrap();
    for runs in [guide.permission, guide.logs, guide.web, guide.sql] {
        for run in runs {
            assert_eq!(
                session.run(&run.command).text,
                run.output,
                "{}",
                run.command
            );
        }
    }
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
    examples: BTreeMap<String, Example>,
}

#[derive(Deserialize)]
struct Example {
    pieces: Vec<Piece>,
    output: String,
}

#[derive(Deserialize)]
struct Piece {
    text: String,
}

/// 홈 명령 설명의 예시(`src/pages/commands.json`): 조각을 이어 친 결과가 엔진 출력과 같은지.
#[test]
fn command_examples_match_the_engine() {
    let all: Commands =
        serde_saphyr::from_str(include_str!("../../../src/pages/commands.json")).unwrap();
    for (key, example) in &all.examples {
        let command: Vec<_> = example.pieces.iter().map(|p| p.text.as_str()).collect();
        let mut session = Session::new(&all.lab, Limits::default()).unwrap();
        let output = session.run(&command.join(" ")).text;
        if std::env::var_os("PRINT_EXAMPLES").is_some() {
            println!("@@{key}@@{output}@@END");
            continue;
        }
        assert_eq!(output, example.output, "{key}");
    }
}
