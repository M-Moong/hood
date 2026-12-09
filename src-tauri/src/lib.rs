mod commands;
mod lab_commands;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(commands::AppState {
                courses: core_content::bundled()?,
                store: core_progress::Store::open(&data_dir.join("hood.db"))?.into(),
                export_dir: data_dir.join("exports"),
            });
            app.manage(lab_commands::LabState::new(core_content::bundled_labs()?));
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
            lab_commands::lab_hint,
            lab_commands::reset_lab,
            lab_commands::stop_lab,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri 앱 실행 실패");
}
