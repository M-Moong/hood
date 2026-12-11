//! 앱 업데이트 확인·설치. 앱의 유일한 외부 통신이며 Rust에서만 한다(웹뷰 CSP·권한은 그대로).
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// 확인에서 찾은 새 버전. 설치 버튼을 누를 때까지 둔다.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

impl Pending {
    fn slot(&self) -> MutexGuard<'_, Option<Update>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn failed(e: tauri_plugin_updater::Error) -> String {
    tracing::warn!(error = %e, "업데이트 실패");
    "update".to_string()
}

/// 새 버전이 있으면 그 버전.
#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    pending: State<'_, Pending>,
) -> Result<Option<String>, String> {
    // E2E 빌드는 외부에 접속하지 않는다.
    if cfg!(feature = "e2e") {
        return Ok(None);
    }
    let update = app
        .updater()
        .map_err(failed)?
        .check()
        .await
        .map_err(failed)?;
    let version = update.as_ref().map(|u| u.version.clone());
    *pending.slot() = update;
    Ok(version)
}

/// 받아서 서명을 확인하고 설치한 뒤 다시 시작한다.
#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, Pending>) -> Result<(), String> {
    let update = pending.slot().clone().ok_or("update")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(failed)?;
    app.request_restart();
    Ok(())
}
