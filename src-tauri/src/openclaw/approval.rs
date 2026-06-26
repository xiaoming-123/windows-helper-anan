// OpenClaw exec/plugin 审批桥接：Gateway 事件 → 桌宠确认弹窗 → exec.approval.resolve
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, oneshot, Mutex};
use tracing::{info, warn};

use crate::memory::MemoryStore;
use crate::openclaw::OpenClawClient;
use crate::security::{ConsentPolicy, SecurityGateway};
use crate::types::ConsentRequestPayload;

const APPROVAL_TIMEOUT: Duration = Duration::from_secs(300);

pub struct ApprovalCoordinator {
    client: Arc<Mutex<OpenClawClient>>,
    memory: Arc<MemoryStore>,
    user_waiters: Mutex<HashMap<String, oneshot::Sender<String>>>,
}

impl ApprovalCoordinator {
    pub fn new(client: Arc<Mutex<OpenClawClient>>, memory: Arc<MemoryStore>) -> Self {
        Self {
            client,
            memory,
            user_waiters: Mutex::new(HashMap::new()),
        }
    }

    /// 处理 Gateway 广播的审批请求事件
    pub async fn handle_gateway_event(&self, app: &AppHandle, frame: Value) {
        let Some(event) = frame.get("event").and_then(|v| v.as_str()) else {
            return;
        };
        let payload = frame.get("payload").cloned().unwrap_or(Value::Null);

        match event {
            "exec.approval.requested" => {
                self.handle_exec_requested(app, payload).await;
            }
            "plugin.approval.requested" => {
                self.handle_plugin_requested(app, payload).await;
            }
            _ => {}
        }
    }

    /// 用户在前端确认/拒绝后回传决策
    pub async fn submit_user_decision(&self, approval_id: &str, decision: &str) -> Result<(), String> {
        let tx = self.user_waiters.lock().await.remove(approval_id);
        match tx {
            Some(sender) => {
                let _ = sender.send(decision.to_string());
                Ok(())
            }
            None => Err("审批已过期或不存在".into()),
        }
    }

    async fn handle_exec_requested(&self, app: &AppHandle, payload: Value) {
        let approval_id = payload
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if approval_id.is_empty() {
            return;
        }

        let request = payload.get("request").cloned().unwrap_or(Value::Null);
        let tool_name = "exec".to_string();
        let preview = request
            .get("commandPreview")
            .or_else(|| request.get("commandText"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        self.run_approval_flow(
            app,
            &approval_id,
            "exec",
            &tool_name,
            &preview,
            "exec.approval.resolve",
        )
        .await;
    }

    async fn handle_plugin_requested(&self, app: &AppHandle, payload: Value) {
        let approval_id = payload
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if approval_id.is_empty() {
            return;
        }

        let request = payload.get("request").cloned().unwrap_or(Value::Null);
        let tool_name = request
            .get("toolName")
            .and_then(|v| v.as_str())
            .unwrap_or("plugin")
            .to_string();
        let preview = request
            .get("summary")
            .or_else(|| request.get("preview"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        self.run_approval_flow(
            app,
            &approval_id,
            "plugin",
            &tool_name,
            &preview,
            "plugin.approval.resolve",
        )
        .await;
    }

    async fn run_approval_flow(
        &self,
        app: &AppHandle,
        approval_id: &str,
        kind: &str,
        tool_name: &str,
        preview: &str,
        resolve_method: &str,
    ) {
        let assessment = SecurityGateway::assess(tool_name, preview);
        let risk = assessment.risk.label().to_string();

        let decision = if assessment.policy == ConsentPolicy::Deny {
            let reason = assessment
                .reason
                .clone()
                .unwrap_or_else(|| "策略拒绝".into());
            warn!("审批自动拒绝 {approval_id}: {reason}");
            self.audit(tool_name, preview, &risk, false, Some(&reason));
            "deny".to_string()
        } else if assessment.policy == ConsentPolicy::Auto {
            info!("审批自动通过 {approval_id} ({tool_name})");
            self.audit(tool_name, preview, &risk, true, None);
            "allow-once".to_string()
        } else {
            let (tx, rx) = oneshot::channel();
            self.user_waiters
                .lock()
                .await
                .insert(approval_id.to_string(), tx);

            let consent = ConsentRequestPayload {
                approval_id: approval_id.to_string(),
                kind: kind.to_string(),
                tool_name: tool_name.to_string(),
                summary: summarize(tool_name, preview),
                risk_level: risk.clone(),
                preview: preview.chars().take(2000).collect(),
            };
            let _ = app.emit("tool://consent", consent);

            match tokio::time::timeout(APPROVAL_TIMEOUT, rx).await {
                Ok(Ok(d)) => d,
                Ok(Err(_)) => "deny".to_string(),
                Err(_) => {
                    self.user_waiters.lock().await.remove(approval_id);
                    warn!("审批超时 {approval_id}");
                    "deny".to_string()
                }
            }
        };

        let approved = decision == "allow-once" || decision == "allow-always";
        if assessment.policy == ConsentPolicy::Confirm {
            self.audit(
                tool_name,
                preview,
                &risk,
                approved,
                if approved {
                    None
                } else {
                    Some("用户拒绝或超时")
                },
            );
        }

        if let Err(e) = self
            .resolve_approval(approval_id, &decision, resolve_method)
            .await
        {
            warn!("回传审批失败 {approval_id}: {e}");
            let _ = app.emit(
                "tool://consent-resolved",
                json!({ "approval_id": approval_id, "error": e.to_string() }),
            );
        } else {
            let _ = app.emit(
                "tool://consent-resolved",
                json!({ "approval_id": approval_id, "decision": decision }),
            );
        }
    }

    async fn resolve_approval(
        &self,
        approval_id: &str,
        decision: &str,
        method: &str,
    ) -> Result<(), String> {
        let client = self.client.lock().await;
        let params = json!({
            "id": approval_id,
            "decision": decision
        });
        client
            .request_rpc(method, params)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn audit(
        &self,
        tool: &str,
        params_preview: &str,
        risk: &str,
        approved: bool,
        reason: Option<&str>,
    ) {
        if let Err(e) = self.memory.append_audit(
            tool,
            params_preview,
            risk,
            approved,
            reason.unwrap_or(""),
        ) {
            warn!("审计写入失败: {e}");
        }
    }

    /// 注册审批事件接收端（桌宠权限网关监听）
    pub async fn spawn_listener(self: Arc<Self>, app: AppHandle) {
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.client.lock().await.set_approval_sender(tx).await;
        tauri::async_runtime::spawn(async move {
            while let Some(frame) = rx.recv().await {
                self.handle_gateway_event(&app, frame).await;
            }
        });
    }
}

fn summarize(tool_name: &str, preview: &str) -> String {
    let p = preview.trim();
    if p.is_empty() {
        format!("OpenClaw 请求执行工具: {tool_name}")
    } else if p.len() <= 120 {
        format!("{tool_name}: {p}")
    } else {
        format!("{tool_name}: {}…", p.chars().take(120).collect::<String>())
    }
}
