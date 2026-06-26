// 与 Rust 侧 types.rs 对齐的前端类型

export interface AgentMeta {
  agent_id: string;
  model: string;
  source: string;
}

export interface ChatReply {
  content: string;
  thinking: string;
  agent: AgentMeta;
}

export interface StreamChunkPayload {
  content_delta?: string | null;
  thinking_delta?: string | null;
  done: boolean;
  agent?: AgentMeta | null;
  error?: string | null;
}

export interface ExpressionPayload {
  sequence: string[];
}

export interface AvatarActionPayload {
  actions: string[];
}

export type GatewayPhase = "stopped" | "starting" | "connecting" | "ready" | "error";

export interface GatewayStatusPayload {
  phase: GatewayPhase | string;
  message?: string | null;
  agent_id?: string | null;
}

export interface ChatTurn {
  role: "user" | "assistant";
  content: string;
  thinking?: string;
  agent?: AgentMeta;
  streaming?: boolean;
}

export interface StoredMessage {
  id: string;
  role: string;
  content: string;
  create_time: string;
}

export interface ConsentRequestPayload {
  approval_id: string;
  kind: string;
  tool_name: string;
  summary: string;
  risk_level: string;
  preview: string;
}
