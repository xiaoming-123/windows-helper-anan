// 监听 OpenClaw Gateway 启动状态
import { listen } from "@tauri-apps/api/event";
import type { GatewayStatusPayload } from "../types";

export function listenGatewayStatus(
  handler: (payload: GatewayStatusPayload) => void,
) {
  return listen<GatewayStatusPayload>("openclaw://status", (event) => {
    handler(event.payload);
  });
}
