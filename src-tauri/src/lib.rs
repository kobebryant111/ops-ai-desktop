mod collect_guard;
mod commands;
mod crypto;
mod db;
mod diagnosis_runner;
mod discovery;
mod llm;
mod models;
mod scenarios;
mod ssh;
mod state;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            crypto::init_master_key(&app_data).expect("failed to init master key");
            let db_path = db::db_path(&app_data);
            log::info!("database: {:?}", db_path);
            let conn = db::init_db(&db_path).expect("failed to init db");
            app.manage(Arc::new(AppState {
                db: std::sync::Mutex::new(conn),
                diagnosis_progress: std::sync::Mutex::new(std::collections::HashMap::new()),
                cancelled_diagnoses: std::sync::Mutex::new(std::collections::HashSet::new()),
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::test_ai_connection,
            commands::list_servers,
            commands::get_server,
            commands::create_server,
            commands::update_server,
            commands::delete_server,
            commands::test_server_connection,
            commands::probe_server_credentials,
            commands::list_resources,
            commands::create_resource,
            commands::update_resource,
            commands::delete_resource,
            commands::discover_server_resources,
            commands::probe_resource_config,
            commands::get_dashboard_stats,
            commands::get_dashboard_overview,
            commands::list_server_cards,
            commands::list_recent_diagnosis,
            commands::list_scenarios_cmd,
            commands::get_scenario_plan_cmd,
            commands::list_custom_scenarios,
            commands::save_custom_scenario,
            commands::delete_custom_scenario,
            commands::collect_diagnosis_evidence,
            commands::analyze_diagnosis,
            commands::start_diagnosis,
            commands::cancel_diagnosis,
            commands::get_diagnosis_status,
            commands::get_diagnosis_result,
            commands::diagnosis_chat_cmd,
            commands::save_diagnosis_report,
            commands::save_batch_inspection_report,
            commands::list_reports,
            commands::get_report,
            commands::delete_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
