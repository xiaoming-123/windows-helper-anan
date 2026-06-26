// 前端调用 Rust command 的统一桥接（OpenClaw Gateway）
import { invoke } from "@tauri-apps/api/core";
import type { ChatReply, GatewayStatusPayload, StoredMessage } from "../types";

export const backend = {
  sendMessage: (text: string) => invoke<ChatReply>("send_message", { text }),
  sendInteraction: (region: string, gesture: string) =>
    invoke<ChatReply>("send_interaction", { region, gesture }),
  getGatewayStatus: () => invoke<GatewayStatusPayload>("get_gateway_status"),
  restartGateway: () => invoke<void>("restart_gateway"),
  setThinkingMode: (enabled: boolean) => invoke<void>("set_thinking_mode", { enabled }),
  getChatHistory: () => invoke<StoredMessage[]>("get_chat_history"),
  respondOpenclawApproval: (approvalId: string, approved: boolean) =>
    invoke<void>("respond_openclaw_approval", { approvalId, approved }),
};
