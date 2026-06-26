// Rust 核入口：注册插件、状态与命令，启动 Tauri 应用

mod agent;

mod commands;

mod error;

mod memory;

mod openclaw;

mod security;

mod store;

mod tts;

mod types;



use std::path::PathBuf;

use std::sync::Arc;



use openclaw::{ensure_openclaw_dirs, spawn_supervisor_task, OpenClawConfig, OpenClawSupervisor};

use store::AppState;

use tauri::menu::{MenuBuilder, MenuItemBuilder};

use tauri::tray::TrayIconBuilder;

use tauri::{Emitter, Manager};



#[cfg_attr(mobile, tauri::mobile_entry_point)]

pub fn run() {

    tracing_subscriber::fmt()

        .with_env_filter(

            tracing_subscriber::EnvFilter::try_from_default_env()

                .unwrap_or_else(|_| "info".into()),

        )

        .init();



    tauri::Builder::default()

        .plugin(tauri_plugin_shell::init())

        .plugin(tauri_plugin_dialog::init())

        .setup(|app| {

            let dir = app

                .path()

                .app_data_dir()

                .unwrap_or_else(|_| PathBuf::from("."));

            let db_path = dir.join("memory.sqlite");

            let memory = memory::MemoryStore::open(db_path)?;



            let openclaw_cfg = OpenClawConfig::load()?;

            ensure_openclaw_dirs(&openclaw_cfg)?;

            let supervisor = Arc::new(OpenClawSupervisor::new(openclaw_cfg.clone()));

            let state = AppState::new(memory, openclaw_cfg, Arc::clone(&supervisor));
            let approvals = Arc::clone(&state.approvals);
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                approvals.spawn_listener(app_handle).await;
            });
            app.manage(state);



            spawn_supervisor_task(app.handle().clone(), supervisor);

            setup_tray(app)?;

            Ok(())

        })

        .invoke_handler(tauri::generate_handler![

            commands::send_message,

            commands::send_interaction,

            commands::get_gateway_status,

            commands::restart_gateway,

            commands::set_thinking_mode,

            commands::get_chat_history,

            commands::synthesize_tts,

            commands::respond_openclaw_approval,

        ])

        .run(tauri::generate_context!())

        .expect("启动 Tauri 应用失败");

}

// 系统托盘：漫游开关 / 显隐对话 / 回到原位 / 退出（菜单事件以 tray:// 事件下发前端）
fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let roam = MenuItemBuilder::new("桌面漫游 开/关")
        .id("roam")
        .build(app)?;
    let chat = MenuItemBuilder::new("显示/隐藏对话")
        .id("chat")
        .build(app)?;
    let reset = MenuItemBuilder::new("回到原位").id("reset").build(app)?;
    let quit = MenuItemBuilder::new("退出").id("quit").build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&roam, &chat, &reset, &quit])
        .build()?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("桌面助手 安安")
        .menu(&menu);
    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder
        .on_menu_event(|app, event| match event.id().as_ref() {
            "roam" => {
                let _ = app.emit("tray://roam-toggle", ());
            }
            "chat" => {
                let _ = app.emit("tray://toggle-chat", ());
            }
            "reset" => {
                let _ = app.emit("tray://reset-position", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

