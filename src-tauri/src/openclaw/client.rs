// Gateway WebSocket 客户端：connect 握手 + agent RPC + 流式事件
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use uuid::Uuid;

use super::config::OpenClawConfig;
use crate::error::AppError;
use crate::types::{AgentMeta, AvatarActionPayload, ChatReply, ExpressionPayload, StreamChunkPayload};

// 可被 LLM 内联到回复文本中的情感标签（与前端表情资产一一对应）
const EXPRESSION_TAGS: &[&str] = &[
    "neutral", "happy", "shy", "surprise", "think", "sad", "sleepy",
];

// 可被 LLM 内联的动作标签（与 avatar://action 执行器一一对应）
const ACTION_TAGS: &[&str] = &[
    "action:turn_left",
    "action:turn_right",
    "action:walk",
    "action:walk_on",
    "action:walk_off",
    "action:stop",
    "action:wave",
    "action:reach",
    "action:sit",
    "action:stand",
    "action:idle",
];

type WsSink = futures_util::stream::SplitSink<
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    Message,
>;

struct PendingRequest {
    expect_final: bool,
    accepted: bool,
    tx: oneshot::Sender<Result<Value, AppError>>,
}

pub struct OpenClawClient {
    cfg: OpenClawConfig,
    write: Mutex<Option<WsSink>>,
    pending: Arc<Mutex<HashMap<String, PendingRequest>>>,
    connect_nonce: Arc<Mutex<Option<String>>>,
    connected: Arc<Mutex<bool>>,
    event_tx: Arc<Mutex<Option<mpsc::UnboundedSender<Value>>>>,
    approval_tx: Arc<Mutex<Option<mpsc::UnboundedSender<Value>>>>,
}

impl OpenClawClient {
    pub fn new(cfg: OpenClawConfig) -> Self {
        Self {
            cfg,
            write: Mutex::new(None),
            pending: Arc::new(Mutex::new(HashMap::new())),
            connect_nonce: Arc::new(Mutex::new(None)),
            connected: Arc::new(Mutex::new(false)),
            event_tx: Arc::new(Mutex::new(None)),
            approval_tx: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn set_approval_sender(&self, tx: mpsc::UnboundedSender<Value>) {
        *self.approval_tx.lock().await = Some(tx);
    }

    pub async fn request_rpc(&self, method: &str, params: Value) -> Result<Value, AppError> {
        self.request(method, params, false, None).await
    }

    pub async fn connect(&self) -> Result<(), AppError> {
        if *self.connected.lock().await {
            return Ok(());
        }

        let (ws, _) = connect_async(&self.cfg.gateway_url)
            .await
            .map_err(|e| AppError::OpenClaw(format!("WebSocket 连接失败: {e}")))?;

        let (write, mut read) = ws.split();
        *self.write.lock().await = Some(write);

        let pending = Arc::clone(&self.pending);
        let connect_nonce = Arc::clone(&self.connect_nonce);
        let connected = Arc::clone(&self.connected);
        let event_tx_holder = Arc::clone(&self.event_tx);
        let approval_tx_holder = Arc::clone(&self.approval_tx);

        let _read_task = tokio::spawn(async move {
            while let Some(msg) = read.next().await {
                let Ok(Message::Text(text)) = msg else {
                    continue;
                };
                let Ok(value) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                if let Some(event) = value.get("event").and_then(|v| v.as_str()) {
                    if event == "connect.challenge" {
                        if let Some(nonce) = value
                            .pointer("/payload/nonce")
                            .and_then(|v| v.as_str())
                        {
                            *connect_nonce.lock().await = Some(nonce.to_string());
                        }
                        continue;
                    }
                    if event == "exec.approval.requested" || event == "plugin.approval.requested"
                    {
                        if let Some(tx) = approval_tx_holder.lock().await.as_ref() {
                            let _ = tx.send(value);
                        }
                        continue;
                    }
                    if let Some(tx) = event_tx_holder.lock().await.as_ref() {
                        let _ = tx.send(value);
                    }
                    continue;
                }
                if value.get("type").and_then(|v| v.as_str()) == Some("res") {
                    handle_response_frame(&pending, value).await;
                }
            }
            *connected.lock().await = false;
        });

        // 读循环在后台运行；短暂等待 challenge 帧到达
        tokio::time::sleep(std::time::Duration::from_millis(80)).await;

        self.wait_for_nonce().await?;
        self.send_connect().await?;
        *self.connected.lock().await = true;
        Ok(())
    }

    pub async fn run_agent(
        &self,
        app: &AppHandle,
        message: &str,
        thinking: bool,
        extra_system_prompt: Option<&str>,
    ) -> Result<ChatReply, AppError> {
        self.connect().await?;

        let (event_tx, mut event_rx) = mpsc::unbounded_channel();
        *self.event_tx.lock().await = Some(event_tx);

        let run_id = Uuid::new_v4().to_string();
        let thinking_level = if thinking { "medium" } else { "off" };

        let mut params = json!({
            "message": message,
            "agentId": self.cfg.agent_id,
            "sessionKey": self.cfg.session_key,
            "thinking": thinking_level,
            "idempotencyKey": run_id,
            "timeout": 600,
            "cleanupBundleMcpOnRunEnd": true
        });
        if let Some(extra) = extra_system_prompt.filter(|s| !s.is_empty()) {
            params["extraSystemPrompt"] = json!(extra);
        }

        let agent_future = self.request("agent", params, true, None);

        let app_handle = app.clone();
        let agent_meta = AgentMeta {
            agent_id: self.cfg.agent_id.clone(),
            model: "llama-cpp/Qwen3.5-9B-Q8_0.gguf".into(),
            source: "openclaw".into(),
        };
        let meta_clone = agent_meta.clone();
        let emitted_action_count = Arc::new(AtomicUsize::new(0));
        let action_count_stream = emitted_action_count.clone();

        let stream_task = tokio::spawn(async move {
            let mut last_content = String::new();
            let mut emitted_clean_len = 0usize;
            let mut last_thinking = String::new();
            while let Some(frame) = event_rx.recv().await {
                let Some(event) = frame.get("event").and_then(|v| v.as_str()) else {
                    continue;
                };
                if event != "chat" {
                    continue;
                }
                let payload = frame.get("payload").cloned().unwrap_or(Value::Null);
                let state = payload
                    .get("state")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if state == "delta" {
                    let msg = payload.get("message");
                    let thinking_text = extract_thinking(msg);
                    let content_text = extract_assistant_text(msg);
                    let mut chunk = StreamChunkPayload {
                        content_delta: None,
                        thinking_delta: None,
                        done: false,
                        agent: Some(meta_clone.clone()),
                        error: None,
                    };
                    if !thinking_text.is_empty() && thinking_text != last_thinking {
                        let delta = thinking_text.strip_prefix(&last_thinking).unwrap_or(&thinking_text);
                        if !delta.is_empty() {
                            chunk.thinking_delta = Some(delta.to_string());
                            last_thinking = thinking_text;
                        }
                    }
                    if !content_text.is_empty() && content_text != last_content {
                        last_content = content_text.clone();
                        let (clean_full, _, actions) = extract_embedded_tags(&content_text);
                        // 流式阶段：完整动作标签一出现即下发，不必等回合结束
                        if actions.len() > action_count_stream.load(Ordering::Relaxed) {
                            let prev = action_count_stream.load(Ordering::Relaxed);
                            let new_actions = actions[prev..].to_vec();
                            action_count_stream.store(actions.len(), Ordering::Relaxed);
                            let _ = app_handle.emit(
                                "avatar://action",
                                AvatarActionPayload {
                                    actions: new_actions,
                                },
                            );
                        }
                        let safe = safe_emit_boundary(&clean_full);
                        if safe > emitted_clean_len {
                            let delta: String = clean_full
                                .chars()
                                .skip(emitted_clean_len)
                                .take(safe - emitted_clean_len)
                                .collect();
                            emitted_clean_len = safe;
                            if !delta.is_empty() {
                                chunk.content_delta = Some(delta);
                            }
                        }
                    }
                    if chunk.content_delta.is_some() || chunk.thinking_delta.is_some() {
                        let _ = app_handle.emit("agent://stream", chunk);
                    }
                } else if state == "error" {
                    let err = payload
                        .get("errorMessage")
                        .and_then(|v| v.as_str())
                        .unwrap_or("agent 运行出错");
                    let _ = app_handle.emit(
                        "agent://stream",
                        StreamChunkPayload {
                            content_delta: None,
                            thinking_delta: None,
                            done: false,
                            agent: Some(meta_clone.clone()),
                            error: Some(err.to_string()),
                        },
                    );
                }
            }
        });

        let response = agent_future.await?;
        *self.event_tx.lock().await = None;
        let _ = stream_task.await;

        let (content_raw, thinking_text) = parse_agent_response(&response);
        let (clean, expr_tags, action_tags) = extract_embedded_tags(&content_raw);
        let content = clean.trim().to_string();

        if !expr_tags.is_empty() {
            let _ = app.emit("avatar://expression", ExpressionPayload { sequence: expr_tags });
        }
        let prev_actions = emitted_action_count.load(Ordering::Relaxed);
        if action_tags.len() > prev_actions {
            let _ = app.emit(
                "avatar://action",
                AvatarActionPayload {
                    actions: action_tags[prev_actions..].to_vec(),
                },
            );
        }

        let _ = app.emit(
            "agent://stream",
            StreamChunkPayload {
                content_delta: None,
                thinking_delta: None,
                done: true,
                agent: Some(agent_meta.clone()),
                error: None,
            },
        );

        Ok(ChatReply {
            content,
            thinking: thinking_text,
            agent: agent_meta,
        })
    }

    async fn wait_for_nonce(&self) -> Result<(), AppError> {
        for _ in 0..50 {
            if self.connect_nonce.lock().await.is_some() {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        Err(AppError::OpenClaw("等待 connect.challenge 超时".into()))
    }

    async fn send_connect(&self) -> Result<(), AppError> {
        let nonce = self
            .connect_nonce
            .lock()
            .await
            .clone()
            .ok_or_else(|| AppError::OpenClaw("缺少 connect nonce".into()))?;

        let params = json!({
            "minProtocol": 4,
            "maxProtocol": 4,
            "client": {
                "id": "gateway-client",
                "displayName": "windows-helper",
                "version": "0.1.0",
                "platform": "windows",
                "mode": "backend"
            },
            "caps": [],
            "auth": {
                "token": self.cfg.gateway_token
            },
            "role": "operator",
            "scopes": ["operator.admin", "operator.approvals"]
        });

        // OpenClaw v4 connect expects device.nonce in signed payload when device present;
        // loopback token auth works without device block.
        let _ = nonce;

        let hello = self.request("connect", params, false, None).await?;
        if hello.get("type").and_then(|v| v.as_str()) == Some("hello-ok")
            || hello.get("protocol").is_some()
        {
            return Ok(());
        }
        Ok(())
    }

    async fn request(
        &self,
        method: &str,
        params: Value,
        expect_final: bool,
        on_accepted: Option<oneshot::Sender<()>>,
    ) -> Result<Value, AppError> {
        let id = Uuid::new_v4().to_string();
        let frame = json!({
            "type": "req",
            "id": id,
            "method": method,
            "params": params
        });

        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(
            id.clone(),
            PendingRequest {
                expect_final,
                accepted: false,
                tx,
            },
        );

        {
            let mut guard = self.write.lock().await;
            let Some(write) = guard.as_mut() else {
                return Err(AppError::OpenClaw("WebSocket 未连接".into()));
            };
            write
                .send(Message::Text(frame.to_string()))
                .await
                .map_err(|e| AppError::OpenClaw(format!("发送请求失败: {e}")))?;
        }

        let _ = on_accepted;
        rx.await
            .map_err(|_| AppError::OpenClaw(format!("Gateway 请求 {method} 被取消")))?
    }
}

async fn handle_response_frame(pending: &Arc<Mutex<HashMap<String, PendingRequest>>>, frame: Value) {
    let Some(id) = frame.get("id").and_then(|v| v.as_str()) else {
        return;
    };
    let mut guard = pending.lock().await;
    let Some(entry) = guard.get_mut(id) else {
        return;
    };

    let ok = frame.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let payload = frame.get("payload").cloned().unwrap_or(Value::Null);
    let status = payload.get("status").and_then(|v| v.as_str()).unwrap_or("");

    if entry.expect_final && status == "accepted" && ok {
        entry.accepted = true;
        return;
    }

    let tx = guard.remove(id).map(|e| e.tx);
    let Some(tx) = tx else {
        return;
    };

    if ok {
        let _ = tx.send(Ok(payload));
    } else {
        let message = frame
            .pointer("/error/message")
            .and_then(|v| v.as_str())
            .unwrap_or("gateway error");
        let _ = tx.send(Err(AppError::OpenClaw(message.to_string())));
    }
}

fn parse_agent_response(payload: &Value) -> (String, String) {
    let mut texts = Vec::new();
    if let Some(arr) = payload
        .pointer("/result/payloads")
        .or_else(|| payload.get("payloads"))
        .and_then(|v| v.as_array())
    {
        for item in arr {
            if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                if !t.is_empty() {
                    texts.push(t.to_string());
                }
            }
        }
    }
    if texts.is_empty() {
        if let Some(summary) = payload.get("summary").and_then(|v| v.as_str()) {
            texts.push(summary.to_string());
        }
    }
    (texts.join("\n"), String::new())
}

// 从文本中剥离已知 [tag]，返回 (去标签文本, 情感序列, 动作序列)
fn extract_embedded_tags(text: &str) -> (String, Vec<String>, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let mut clean = String::with_capacity(text.len());
    let mut expressions = Vec::new();
    let mut actions = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(j) = (i + 1..chars.len()).find(|&k| chars[k] == ']') {
                let inner: String = chars[i + 1..j].iter().collect();
                let key = inner.trim().to_ascii_lowercase();
                if EXPRESSION_TAGS.contains(&key.as_str()) {
                    expressions.push(key);
                    i = j + 1;
                    continue;
                }
                if ACTION_TAGS.contains(&key.as_str()) {
                    actions.push(key);
                    i = j + 1;
                    continue;
                }
            }
        }
        clean.push(chars[i]);
        i += 1;
    }
    (clean, expressions, actions)
}

// 安全发送边界：返回可安全下发的字符数，遇到尾部未闭合的 '[' 时先扣住，避免半截标签泄漏
fn safe_emit_boundary(clean: &str) -> usize {
    let mut last_open: Option<usize> = None;
    for (idx, c) in clean.chars().enumerate() {
        match c {
            '[' => last_open = Some(idx),
            ']' => last_open = None,
            _ => {}
        }
    }
    last_open.unwrap_or_else(|| clean.chars().count())
}

fn extract_assistant_text(message: Option<&Value>) -> String {
    let Some(msg) = message else {
        return String::new();
    };
    if let Some(s) = msg.get("text").and_then(|v| v.as_str()) {
        return s.to_string();
    }
    if let Some(content) = msg.get("content") {
        return extract_text_blocks(content);
    }
    String::new()
}

fn extract_thinking(message: Option<&Value>) -> String {
    let Some(msg) = message else {
        return String::new();
    };
    msg.get("thinking")
        .or_else(|| msg.get("reasoning"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn extract_text_blocks(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .filter_map(|item| {
                item.get("text")
                    .and_then(|v| v.as_str())
                    .or_else(|| item.as_str())
            })
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}
