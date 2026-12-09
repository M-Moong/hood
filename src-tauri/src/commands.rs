//! IPC command 핸들러. 얇은 어댑터만 둔다 (docs/ARCHITECTURE.md §3).
//! DB 접근이 UI 스레드를 막지 않도록 `command(async)`를 쓴다.
use core_content::{Course, Lesson};
use core_progress::{Entry, Settings, Store, StoreError};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};
use tauri::State;

pub struct AppState {
    pub courses: Vec<Course>,
    pub store: Mutex<Store>,
    pub export_dir: PathBuf,
}

impl AppState {
    pub(crate) fn store(&self) -> MutexGuard<'_, Store> {
        // 트랜잭션은 drop 시 롤백되므로 poison 뒤에도 계속 써도 된다.
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 프런트가 보낸 id는 번들 콘텐츠에 있는 것만 받는다.
    fn lesson(&self, id: &str) -> Result<&Lesson, String> {
        self.courses
            .iter()
            .flat_map(|c| &c.lessons)
            .find(|l| l.id == id)
            .ok_or_else(|| "unknown_lesson".to_string())
    }
}

fn storage(e: StoreError) -> String {
    tracing::error!(error = %e, "진행도 저장소 오류");
    "storage".to_string()
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "Hood",
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[derive(Serialize)]
pub struct Learning {
    courses: serde_json::Value,
    completions: Vec<Entry>,
    recent: Vec<Entry>,
}

#[tauri::command(async)]
pub fn get_learning(state: State<'_, AppState>) -> Result<Learning, String> {
    let store = state.store();
    Ok(Learning {
        courses: serde_json::to_value(&state.courses).map_err(|e| e.to_string())?,
        completions: store.completions().map_err(storage)?,
        recent: store.recent().map_err(storage)?,
    })
}

/// 본문을 돌려주고 최근 학습에 기록한다.
#[tauri::command(async)]
pub fn open_lesson(state: State<'_, AppState>, lesson_id: String) -> Result<String, String> {
    let lesson = state.lesson(&lesson_id)?;
    state.store().touch_recent(&lesson.id).map_err(storage)?;
    Ok(lesson.body.clone())
}

#[tauri::command(async)]
pub fn complete_lesson(state: State<'_, AppState>, lesson_id: String) -> Result<(), String> {
    let lesson = state.lesson(&lesson_id)?;
    state.store().complete(&lesson.id).map_err(storage)
}

#[tauri::command(async)]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    state.store().settings().map_err(storage)
}

#[tauri::command(async)]
pub fn set_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    state.store().set_settings(settings).map_err(storage)
}

#[tauri::command(async)]
pub fn export_progress(state: State<'_, AppState>) -> Result<String, String> {
    let path = state.store().export(&state.export_dir).map_err(storage)?;
    Ok(path.display().to_string())
}

#[tauri::command(async)]
pub fn reset_all(state: State<'_, AppState>) -> Result<(), String> {
    state.store().reset().map_err(storage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_returns_name_and_version() {
        let i = app_info();
        assert_eq!(i.name, "Hood");
        assert_eq!(i.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn only_bundled_lesson_ids_are_accepted() {
        let state = AppState {
            courses: core_content::bundled().unwrap(),
            store: Mutex::new(Store::open(std::path::Path::new(":memory:")).unwrap()),
            export_dir: PathBuf::new(),
        };
        assert!(state.lesson(&state.courses[0].lessons[0].id).is_ok());
        for bad in ["", "../etc/passwd", &"a".repeat(10_000)] {
            assert_eq!(state.lesson(bad).unwrap_err(), "unknown_lesson");
        }
    }
}
