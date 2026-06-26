// Tauri command 层：OpenClaw Gateway 对话桥接
use tauri::{AppHandle, State};

use crate::agent;
use crate::error::AppError;
use crate::store::AppState;
use crate::types::{ChatReply, GatewayStatusPayload, StoredMessage};

#[tauri::command]
pub async fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    text: String,
) -> Result<ChatReply, AppError> {
    agent::handle(&app, state.inner(), &text).await
}

#[tauri::command]
pub async fn send_interaction(
    app: AppHandle,
    state: State<'_, AppState>,
    region: String,
    gesture: String,
) -> Result<ChatReply, AppError> {
    agent::handle_interaction(&app, state.inner(), &region, &gesture).await
}

#[tauri::command]
pub async fn get_gateway_status(state: State<'_, AppState>) -> Result<GatewayStatusPayload, AppError> {
    Ok(agent::gateway_status(state.inner()).await)
}

#[tauri::command]
pub async fn restart_gateway(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    agent::ensure_gateway(&app, state.inner()).await
}

#[tauri::command]
pub async fn set_thinking_mode(state: State<'_, AppState>, enabled: bool) -> Result<(), AppError> {
    *state.thinking.lock().await = enabled;
    Ok(())
}

#[tauri::command]
pub async fn get_chat_history(state: State<'_, AppState>) -> Result<Vec<StoredMessage>, AppError> {
    state.memory.list_history(50)
}

#[tauri::command]
pub async fn synthesize_tts(text: String) -> Result<Vec<u8>, AppError> {
    tokio::task::spawn_blocking(move || crate::tts::synthesize_blocking(&text))
        .await
        .map_err(|e| AppError::Tts(format!("任务调度失败: {e}")))?
}

#[tauri::command]
pub async fn respond_openclaw_approval(
    state: State<'_, AppState>,
    approval_id: String,
    approved: bool,
) -> Result<(), AppError> {
    let decision = if approved { "allow-once" } else { "deny" };
    state
        .approvals
        .submit_user_decision(&approval_id, decision)
        .await
        .map_err(AppError::OpenClaw)?;
    Ok(())
}
