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
    pub log_dir: PathBuf,
    pub notice: Option<StartupNotice>,
}

/// 시작 때 저장 파일에 문제가 있었을 때 화면에 알릴 내용.
#[derive(Debug, Clone, Serialize)]
pub struct StartupNotice {
    /// `recovered`(백업 후 새로 시작) / `newer`(더 새 앱의 파일) / `unavailable`(열지 못함).
    pub kind: &'static str,
    /// `recovered`는 백업 파일, 나머지는 건드리지 않은 원래 파일.
    pub path: String,
}

/// 저장 파일을 연다. 실패해도 앱은 안내 화면을 띄울 수 있어야 하므로 임시 저장소로 대신한다.
pub fn open_store(path: &std::path::Path) -> Result<(Store, Option<StartupNotice>), StoreError> {
    let notice = |kind, path: &std::path::Path| StartupNotice {
        kind,
        path: path.display().to_string(),
    };
    match Store::open_or_recover(path) {
        Ok((store, backup)) => {
            if backup.is_some() {
                tracing::warn!("손상된 저장 파일을 백업하고 새로 시작");
            }
            Ok((store, backup.map(|b| notice("recovered", &b))))
        }
        Err(e) => {
            tracing::error!(error = %e, "저장 파일을 열지 못함");
            let kind = match e {
                StoreError::NewerSchema(_) => "newer",
                _ => "unavailable",
            };
            Ok((Store::in_memory()?, Some(notice(kind, path))))
        }
    }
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

/// 파일 경로가 아니라 내용만 받는다.
#[tauri::command(async)]
pub fn import_progress(state: State<'_, AppState>, content: String) -> Result<(), String> {
    state.store().import(&content).map_err(|e| match e {
        StoreError::InvalidImport => "import_invalid".to_string(),
        StoreError::ImportVersion => "import_version".to_string(),
        e => storage(e),
    })
}

#[tauri::command]
pub fn startup_notice(state: State<'_, AppState>) -> Option<StartupNotice> {
    state.notice.clone()
}

#[tauri::command]
pub fn log_dir(state: State<'_, AppState>) -> String {
    state.log_dir.display().to_string()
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
