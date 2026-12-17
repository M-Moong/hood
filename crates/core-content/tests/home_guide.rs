//! 홈 가이드(`src/pages/guide.json`)의 예시 출력이 실습 엔진이 실제로 내는 결과와 같은지.
use core_lab_engine::{LabDef, Limits, Session};
use serde::Deserialize;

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
