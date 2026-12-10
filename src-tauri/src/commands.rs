//! IPC command 핸들러. 얇은 어댑터만 둔다 (docs/ARCHITECTURE.md §3).
//! DB 접근이 UI 스레드를 막지 않도록 `command(async)`를 쓴다.
use core_progress::{Settings, Store, StoreError};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};
use tauri::State;

pub struct AppState {
    pub store: Mutex<Store>,
    pub export_dir: PathBuf,
}

impl AppState {
    pub(crate) fn store(&self) -> MutexGuard<'_, Store> {
        // 트랜잭션은 drop 시 롤백되므로 poison 뒤에도 계속 써도 된다.
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub(crate) fn storage(e: StoreError) -> String {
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
}
