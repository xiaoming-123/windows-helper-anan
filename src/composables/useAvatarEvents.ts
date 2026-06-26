// 监听后端 avatar://expression 情感标签事件（驱动形象表情）
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ExpressionPayload } from "../types";

export async function listenAvatarExpression(
  onExpression: (payload: ExpressionPayload) => void,
): Promise<UnlistenFn> {
  return listen<ExpressionPayload>("avatar://expression", (event) => {
    onExpression(event.payload);
  });
}
