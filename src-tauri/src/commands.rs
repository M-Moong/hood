//! IPC command 핸들러. 얇은 어댑터만 둔다 (docs/ARCHITECTURE.md §3).
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
}

fn info() -> AppInfo {
    AppInfo {
        name: "Hood",
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    info()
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
