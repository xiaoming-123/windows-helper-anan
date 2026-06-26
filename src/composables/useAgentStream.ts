// 监听后端 agent://stream 流式事件
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { StreamChunkPayload } from "../types";

export async function listenAgentStream(
  onChunk: (payload: StreamChunkPayload) => void,
): Promise<UnlistenFn> {
  return listen<StreamChunkPayload>("agent://stream", (event) => {
    onChunk(event.payload);
  });
}