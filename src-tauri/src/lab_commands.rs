//! Practice Lab IPC command. 얇은 어댑터: 입력 검증·진행도 기록만 하고 시뮬레이션은 `core-lab-env`가 맡는다.
//! 실제 셸·프로세스·파일·네트워크를 쓰지 않는다 (ADR 0002).
use crate::commands::AppState;
use core_lab_env::{EnvConfig, EnvError, LabEnv, View};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard};
use tauri::State;

pub struct LabState(Mutex<LabEnv>);

impl LabState {
    pub fn new(labs: Vec<core_content::LabDef>) -> Self {
        Self(Mutex::new(LabEnv::new(labs, EnvConfig::default())))
    }

    fn env(&self) -> MutexGuard<'_, LabEnv> {
        // 세션은 메모리 값이라 poison 뒤에도 계속 써도 된다.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// 프런트에는 오류 코드만 준다.
fn code(e: EnvError) -> String {
    if let EnvError::Engine(inner) = &e {
        eprintln!("{inner}");
    }
    e.code().to_string()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabSummary {
    id: String,
    title: String,
    summary: String,
    minutes: u32,
    goals: usize,
    completed: bool,
    /// 처음 완료한 시각(Unix epoch 밀리초).
    completed_at: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct GoalView {
    id: String,
    text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabStarted {
    session: String,
    lab_id: String,
    title: String,
    intro: String,
    goals: Vec<GoalView>,
    done: Vec<bool>,
    hints_total: usize,
    prompt: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabReply {
    output: String,
    clear: bool,
    prompt: String,
    done: Vec<bool>,
    completed: bool,
    /// 완료했는데 진행도를 저장하지 못했다.
    save_failed: bool,
}

#[derive(Debug, Serialize)]
pub struct HintReply {
    hint: Option<String>,
    shown: usize,
    total: usize,
}

fn started(env: &LabEnv, v: View) -> Result<LabStarted, String> {
    let lab = env
        .labs()
        .iter()
        .find(|l| l.id == v.lab_id)
        .ok_or("unknown_lab")?;
    Ok(LabStarted {
        session: v.session,
        lab_id: v.lab_id,
        title: lab.title.clone(),
        intro: lab.intro.clone(),
        goals: lab
            .goals
            .iter()
            .map(|g| GoalView {
                id: g.id.clone(),
                text: g.text.clone(),
            })
            .collect(),
        done: v.goals,
        hints_total: v.hints_total,
        prompt: v.prompt,
    })
}

fn list(app: &AppState, labs: &LabState) -> Result<Vec<LabSummary>, String> {
    let done = app.store().lab_completions().map_err(|e| {
        eprintln!("{e}");
        "storage".to_string()
    })?;
    Ok(labs
        .env()
        .labs()
        .iter()
        .map(|l| {
            let at = done.iter().find(|d| d.lab_id == l.id).map(|d| d.at);
            LabSummary {
                id: l.id.clone(),
                title: l.title.clone(),
                summary: l.summary.clone(),
                minutes: l.minutes,
                goals: l.goals.len(),
                completed: at.is_some(),
                completed_at: at,
            }
        })
        .collect())
}

fn input(app: &AppState, labs: &LabState, session: &str, line: &str) -> Result<LabReply, String> {
    let r = labs.env().input(session, line).map_err(code)?;
    let mut save_failed = false;
    if r.newly_completed {
        // 이미 완료한 실습을 다시 풀어도 처음 완료 시각이 남는다.
        if let Err(e) = app.store().complete_lab(&r.lab_id) {
            eprintln!("{e}");
            save_failed = true;
        }
    }
    Ok(LabReply {
        output: r.output,
        clear: r.clear,
        prompt: r.prompt,
        done: r.goals,
        completed: r.completed,
        save_failed,
    })
}

#[tauri::command(async)]
pub fn list_labs(
    app: State<'_, AppState>,
    labs: State<'_, LabState>,
) -> Result<Vec<LabSummary>, String> {
    list(&app, &labs)
}

/// 새 실습 환경을 만든다. 프런트가 보낸 id는 번들된 실습만 받는다.
#[tauri::command(async)]
pub fn start_lab(labs: State<'_, LabState>, lab_id: String) -> Result<LabStarted, String> {
    let mut env = labs.env();
    let v = env.start(&lab_id).map_err(code)?;
    started(&env, v)
}

#[tauri::command(async)]
pub fn lab_input(
    app: State<'_, AppState>,
    labs: State<'_, LabState>,
    session: String,
    line: String,
) -> Result<LabReply, String> {
    input(&app, &labs, &session, &line)
}

#[tauri::command(async)]
pub fn lab_hint(labs: State<'_, LabState>, session: String) -> Result<HintReply, String> {
    let h = labs.env().hint(&session).map_err(code)?;
    Ok(HintReply {
        hint: h.text,
        shown: h.shown,
        total: h.total,
    })
}

/// 환경을 버리고 처음 상태로 다시 만든다.
#[tauri::command(async)]
pub fn reset_lab(labs: State<'_, LabState>, session: String) -> Result<LabStarted, String> {
    let mut env = labs.env();
    let v = env.reset(&session).map_err(code)?;
    started(&env, v)
}

#[tauri::command(async)]
pub fn stop_lab(labs: State<'_, LabState>, session: String) -> Result<(), String> {
    labs.env().stop(&session).map_err(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_progress::Store;
    use std::path::{Path, PathBuf};

    fn state() -> (AppState, LabState) {
        let app = AppState {
            courses: Vec::new(),
            store: Mutex::new(Store::open(Path::new(":memory:")).unwrap()),
            export_dir: PathBuf::new(),
        };
        (app, LabState::new(core_content::bundled_labs().unwrap()))
    }

    fn start(labs: &LabState, id: &str) -> LabStarted {
        let mut env = labs.env();
        let v = env.start(id).unwrap();
        started(&env, v).unwrap()
    }

    #[test]
    fn solving_a_lab_records_progress_once() {
        let (app, labs) = state();
        assert!(list(&app, &labs).unwrap().iter().all(|l| !l.completed));
        let s = start(&labs, "terminal-basics");
        assert_eq!(s.goals.len(), 5);
        assert_eq!(s.prompt, "student@hood:~$ ");
        for line in [
            "cat .hoodman-note",
            "cd Downloads",
            "mkdir ~/Documents/reports",
            "mv report.txt ~/Documents/reports/",
        ] {
            let r = input(&app, &labs, &s.session, line).unwrap();
            assert!(!r.completed);
            assert!(app.store().lab_completions().unwrap().is_empty());
        }
        let r = input(&app, &labs, &s.session, "chmod 600 ~/Documents/secret.txt").unwrap();
        assert!(r.completed && !r.save_failed);
        let rows = app.store().lab_completions().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].lab_id, "terminal-basics");
        let done: Vec<_> = list(&app, &labs)
            .unwrap()
            .into_iter()
            .map(|l| (l.id, l.completed))
            .collect();
        assert_eq!(
            done,
            [
                ("terminal-basics".into(), true),
                ("auth-log-hunt".into(), false)
            ]
        );
        let all = list(&app, &labs).unwrap();
        assert_eq!(all[0].completed_at, Some(rows[0].at));
        assert_eq!(all[1].completed_at, None);
    }

    #[test]
    fn reset_and_stop_and_bad_input() {
        let (app, labs) = state();
        let s = start(&labs, "auth-log-hunt");
        input(&app, &labs, &s.session, "touch x").unwrap();
        let again = {
            let mut env = labs.env();
            let v = env.reset(&s.session).unwrap();
            started(&env, v).unwrap()
        };
        assert_eq!(again.session, s.session);
        assert!(
            !input(&app, &labs, &s.session, "ls")
                .unwrap()
                .output
                .contains('x')
        );
        assert!(input(&app, &labs, &s.session, "clear").unwrap().clear);

        assert_eq!(
            input(&app, &labs, "../x", "ls").unwrap_err(),
            "invalid_input"
        );
        assert_eq!(
            input(&app, &labs, "s999", "ls").unwrap_err(),
            "unknown_session"
        );
        assert_eq!(
            input(&app, &labs, &s.session, &"a".repeat(5000)).unwrap_err(),
            "invalid_input"
        );
        assert_eq!(
            labs.env().start("../../etc").unwrap_err().code(),
            "unknown_lab"
        );

        labs.env().stop(&s.session).unwrap();
        assert_eq!(
            input(&app, &labs, &s.session, "ls").unwrap_err(),
            "unknown_session"
        );
    }

    #[test]
    fn a_new_start_replaces_the_old_session() {
        let (app, labs) = state();
        let a = start(&labs, "terminal-basics");
        let b = start(&labs, "auth-log-hunt");
        assert_ne!(a.session, b.session);
        assert_eq!(
            input(&app, &labs, &a.session, "ls").unwrap_err(),
            "unknown_session"
        );
        assert!(input(&app, &labs, &b.session, "ls").is_ok());
    }
}
