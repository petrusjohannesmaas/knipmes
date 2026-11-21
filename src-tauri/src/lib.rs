pub mod commands;
pub mod identity;
pub mod machine;
pub mod network;
pub mod ping;
pub mod processes;
pub mod services;
pub mod systemctl;
pub mod timers;
pub mod toolchains;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Only the e2e builds enable the `wdio` feature, so a normal build has no
    // WebDriver server to reach.
    #[cfg(feature = "wdio")]
    let builder = builder
        .plugin(tauri_plugin_wdio::init())
        .plugin(tauri_plugin_wdio_webdriver::init());

    builder
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(commands::NetRuns::default())
        .manage(commands::ProcessSampler::default())
        .invoke_handler(tauri::generate_handler![
            commands::machine_identity,
            commands::start_net_run,
            commands::stop_net_run,
            commands::list_processes,
            commands::kill_process,
            commands::renice_process,
            commands::inspect_process,
            commands::network_info,
            commands::public_ip,
            commands::list_services,
            commands::service_action,
            commands::toolchains,
            commands::list_timers,
            commands::list_cron
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
