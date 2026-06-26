// 跨层共享数据类型，命名与前端 TS types 对齐
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMeta {
    pub agent_id: String,
    pub model: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatReply {
    pub content: String,
    pub thinking: String,
    pub agent: AgentMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChunkPayload {
    pub content_delta: Option<String>,
    pub thinking_delta: Option<String>,
    pub done: bool,
    pub agent: Option<AgentMeta>,
    pub error: Option<String>,
}

// 情感标签事件：LLM 文本内 [happy] 等标签抽取后驱动形象表情（avatar://expression）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionPayload {
    pub sequence: Vec<String>,
}

// 动作标签事件：LLM 文本内 [action:wave] 等标签抽取后驱动转身/走动/伸手/坐下（avatar://action）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarActionPayload {
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayStatusPayload {
    pub phase: String,
    pub message: Option<String>,
    pub agent_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub create_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsentRequestPayload {
    pub approval_id: String,
    pub kind: String,
    pub tool_name: String,
    pub summary: String,
    pub risk_level: String,
    pub preview: String,
}
