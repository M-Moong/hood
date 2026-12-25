//! 콘텐츠 로드·검증(파일→모델). Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3).
//!
//! 형식: `content/<course-id>/course.yaml` + `content/<course-id>/*.md`(YAML front matter).
//! 미션은 `content/missions/`(`missions.rs`). 레슨 본문은 개념 카드의 "더 보기"로 쓴다.
mod missions;
mod tones;
pub use core_lab_engine::{LabDef, ROOT_DENIED};
use core_lab_engine::{LabSession, Limits};
pub use missions::{
    Card, Hint, Mission, MissionGoal, Piece, Success, Track, bundled_fail_lines, bundled_tracks,
    load_tracks,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
pub use tones::{Voices, bundled_tones};

/// 빌드 시 번들한 `(상대 경로, 내용)` 목록.
static FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/files.rs"));

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{file}: {reason}")]
pub struct ContentError {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(skip)]
    order: u32,
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Serialize)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub minutes: u32,
    #[serde(skip)]
    order: u32,
    /// 본문은 목록 응답에 싣지 않는다.
    #[serde(skip)]
    pub body: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseMeta {
    title: String,
    description: String,
    order: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonMeta {
    id: String,
    title: String,
    order: u32,
    minutes: u32,
}

pub fn bundled() -> Result<Vec<Course>, ContentError> {
    load(FILES)
}

/// 번들한 실습 정의(`content/labs/<id>.yaml`), `order` 순.
pub fn bundled_labs() -> Result<Vec<LabDef>, ContentError> {
    load_labs(FILES)
}

/// `labs/<id>.yaml`을 읽어 검증한다. 파일 이름은 정의의 `id`와 같아야 하고, 초기 상태를 실제로 만들어 본다.
pub fn load_labs(files: &[(&str, &str)]) -> Result<Vec<LabDef>, ContentError> {
    let mut labs: Vec<LabDef> = Vec::new();
    for &(file, text) in files {
        let Some(name) = file.strip_prefix("labs/") else {
            continue;
        };
        let id = name
            .strip_suffix(".yaml")
            .filter(|id| !id.contains('/'))
            .ok_or_else(|| err(file, "labs/<id>.yaml 형식이 아닙니다"))?;
        let def: LabDef = yaml(file, text)?;
        if def.id != id {
            return Err(err(file, format!("파일 이름과 id가 다릅니다: {}", def.id)));
        }
        if labs.iter().any(|l| l.order == def.order) {
            return Err(err(file, format!("중복된 order: {}", def.order)));
        }
        LabSession::new(&def, Limits::default()).map_err(|e| err(file, e.to_string()))?;
        labs.push(def);
    }
    labs.sort_by_key(|l| l.order);
    Ok(labs)
}

fn err(file: &str, reason: impl Into<String>) -> ContentError {
    ContentError {
        file: file.to_string(),
        reason: reason.into(),
    }
}

fn check_id(file: &str, id: &str) -> Result<(), ContentError> {
    let ok = (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    ok.then_some(())
        .ok_or_else(|| err(file, format!("id는 a-z, 0-9, - 1~64자여야 합니다: {id:?}")))
}

fn check_text(file: &str, field: &str, value: &str) -> Result<(), ContentError> {
    (!value.trim().is_empty())
        .then_some(())
        .ok_or_else(|| err(file, format!("{field}이(가) 비어 있습니다")))
}

fn yaml<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> Result<T, ContentError> {
    serde_saphyr::from_str(text).map_err(|e| err(file, format!("메타데이터 오류: {e}")))
}

pub fn load(files: &[(&str, &str)]) -> Result<Vec<Course>, ContentError> {
    // `labs/`(`load_labs`), `missions/`(`load_tracks`), `tones/`(`bundled_tones`)는 과정 로더가 다루지 않는다.
    let files: Vec<_> = files
        .iter()
        .filter(|(file, _)| {
            !["labs/", "missions/", "tones/"]
                .iter()
                .any(|dir| file.starts_with(dir))
        })
        .collect();
    let mut courses = BTreeMap::new();
    for &&(file, text) in &files {
        if let Some(id) = file.strip_suffix("/course.yaml") {
            check_id(file, id)?;
            let meta: CourseMeta = yaml(file, text)?;
            check_text(file, "title", &meta.title)?;
            check_text(file, "description", &meta.description)?;
            let course = Course {
                id: id.to_string(),
                title: meta.title,
                description: meta.description,
                order: meta.order,
                lessons: Vec::new(),
            };
            courses.insert(id, course);
        }
    }

    let mut lesson_ids = HashSet::new();
    for &&(file, text) in &files {
        if file.ends_with("/course.yaml") {
            continue;
        }
        let course = file
            .split_once('/')
            .filter(|(_, name)| name.ends_with(".md") && !name.contains('/'))
            .and_then(|(dir, _)| courses.get_mut(dir))
            .ok_or_else(|| err(file, "course.yaml이 있는 과정 폴더의 .md 파일이 아닙니다"))?;
        let text = text.replace("\r\n", "\n");
        let (front, body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .ok_or_else(|| err(file, "'---'로 감싼 YAML 메타데이터가 없습니다"))?;
        let meta: LessonMeta = yaml(file, front)?;
        check_id(file, &meta.id)?;
        check_text(file, "title", &meta.title)?;
        check_text(file, "본문", body)?;
        if !lesson_ids.insert(meta.id.clone()) {
            return Err(err(file, format!("중복된 lesson id: {}", meta.id)));
        }
        if course.lessons.iter().any(|l| l.order == meta.order) {
            return Err(err(file, format!("중복된 order: {}", meta.order)));
        }
        course.lessons.push(Lesson {
            id: meta.id,
            title: meta.title,
            minutes: meta.minutes,
            order: meta.order,
            body: body.trim().to_string(),
        });
    }

    let mut courses: Vec<Course> = courses.into_values().collect();
    for course in &mut courses {
        if course.lessons.is_empty() {
            let file = format!("{}/course.yaml", course.id);
            return Err(err(&file, "레슨이 없는 과정입니다"));
        }
        course.lessons.sort_by_key(|l| l.order);
    }
    courses.sort_by_key(|c| c.order);
    Ok(courses)
}

#[cfg(test)]
mod tests {
    use super::*;

    const COURSE: (&str, &str) = (
        "c/course.yaml",
        "title: 과정\ndescription: 설명\norder: 1\n",
    );
    const OK: &str = "---\nid: a\ntitle: A\norder: 2\nminutes: 3\n---\n본문\n";
    const FIRST: &str = "---\r\nid: b\r\ntitle: B\r\norder: 1\r\nminutes: 3\r\n---\r\n본문\r\n";

    #[test]
    fn loads_and_orders_lessons() {
        let courses = load(&[COURSE, ("c/a.md", OK), ("c/b.md", FIRST)]).unwrap();
        let ids: Vec<_> = courses[0].lessons.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(courses[0].lessons[1].body, "본문");
    }

    #[test]
    fn bad_content_names_the_file() {
        let bad = [
            "본문만",
            "---\nid: x\ntitle: X\norder: 1\n---\n본문",
            "---\nid: x\ntitle: X\norder: 1\nminutes: 1\nrun: rm\n---\n본문",
            "---\nid: ../x\ntitle: X\norder: 1\nminutes: 1\n---\n본문",
            "---\nid: x\ntitle: ''\norder: 1\nminutes: 1\n---\n본문",
            "---\nid: x\ntitle: X\norder: 1\nminutes: 1\n---\n  ",
            "---\nid: [\n---\n본문",
            // id 중복
            OK,
        ];
        for text in bad {
            let e = load(&[COURSE, ("c/a.md", OK), ("c/bad.md", text)]).unwrap_err();
            assert_eq!(e.file, "c/bad.md", "{text}");
            assert!(e.to_string().starts_with("c/bad.md: "));
        }
        assert_eq!(
            load(&[("c/course.yaml", "title: x")]).unwrap_err().file,
            "c/course.yaml"
        );
        assert_eq!(load(&[("z/a.md", OK)]).unwrap_err().file, "z/a.md");
        assert_eq!(load(&[COURSE]).unwrap_err().file, "c/course.yaml");
    }

    #[test]
    fn labs_are_loaded_apart_from_courses() {
        let lab = include_str!("../../../content/labs/terminal-basics.yaml");
        let files = [COURSE, ("c/a.md", OK), ("labs/terminal-basics.yaml", lab)];
        assert_eq!(load(&files).unwrap().len(), 1);
        let labs = load_labs(&files).unwrap();
        assert_eq!(labs.len(), 1);
        assert_eq!(labs[0].id, "terminal-basics");
    }

    #[test]
    fn bad_labs_name_the_file() {
        let lab = include_str!("../../../content/labs/terminal-basics.yaml");
        let cases = [
            ("labs/other.yaml", lab.to_string()),
            ("labs/terminal-basics.md", lab.to_string()),
            (
                "labs/terminal-basics.yaml",
                lab.replace("order: 1", "order: 1\nrun: rm"),
            ),
            (
                "labs/terminal-basics.yaml",
                lab.replace("user: rookie", "user: nobody"),
            ),
            (
                "labs/terminal-basics.yaml",
                lab.replace("type: cwd", "type: shell"),
            ),
            ("labs/terminal-basics.yaml", "id: [".to_string()),
        ];
        for (file, text) in &cases {
            let e = load_labs(&[(file, text)]).unwrap_err();
            assert_eq!(&e.file, file, "{}", e.reason);
        }
    }

    #[test]
    fn bundled_labs_are_valid() {
        let labs = bundled_labs().unwrap();
        let ids: Vec<_> = labs.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["terminal-basics", "auth-log-hunt", "mock-login-sqli"]);
    }

    #[test]
    fn bundled_content_is_valid() {
        let courses = bundled().unwrap();
        assert!(courses.iter().any(|c| c.id == "linux-terminal"));
        assert!(courses.iter().any(|c| c.id == "web-basics"));
    }

    #[test]
    fn bundled_log_reading_follows_terminal() {
        let ids: Vec<_> = bundled().unwrap().into_iter().map(|c| c.id).collect();
        let pos = |id: &str| ids.iter().position(|c| c == id).unwrap();
        assert!(pos("linux-terminal") < pos("log-reading"));
    }
}
