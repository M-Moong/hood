mod commands;
mod lab_commands;
#[cfg(all(feature = "e2e", target_os = "macos"))]
mod native;

use tauri::Manager;

pub fn run() {
    core_telemetry::init();
    let builder = tauri::Builder::default();
    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .setup(|app| {
            #[cfg(not(feature = "e2e"))]
            let data_dir = app.path().app_data_dir()?;
            // E2E 빌드는 임시 데이터 폴더만 쓴다. 없으면 실제 사용자 데이터를 건드리지 않도록 시작하지 않는다.
            #[cfg(feature = "e2e")]
            let data_dir = std::path::PathBuf::from(
                std::env::var_os("HOOD_E2E_DATA_DIR").ok_or("HOOD_E2E_DATA_DIR 필요(e2e 빌드)")?,
            );
            app.manage(commands::AppState {
                courses: core_content::bundled()?,
                store: core_progress::Store::open(&data_dir.join("hood.db"))?.into(),
                export_dir: data_dir.join("exports"),
            });
            app.manage(lab_commands::LabState::new(core_content::bundled_labs()?));
            // E2E 빌드: 창이 다른 앱에 가려져 hidden이 되면 웹뷰가 그리기(rAF)를 멈춰 xterm 같은 화면이 갱신되지 않는다.
            // 그래서 창을 투명·클릭 통과로 띄우고(native.rs), Dock에도 뜨지 않게 해 사용자 작업을 방해하지 않는다.
            #[cfg(all(feature = "e2e", target_os = "macos"))]
            if let Some(w) = app.get_webview_window("main") {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                native::go_dark(&w);
                w.show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_learning,
            commands::open_lesson,
            commands::complete_lesson,
            commands::get_settings,
            commands::set_settings,
            commands::export_progress,
            commands::reset_all,
            lab_commands::list_labs,
            lab_commands::start_lab,
            lab_commands::lab_input,
            lab_commands::lab_web,
            lab_commands::lab_hint,
            lab_commands::reset_lab,
            lab_commands::stop_lab,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri 앱 실행 실패");
}
