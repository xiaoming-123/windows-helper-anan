<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import ChatPanel from "../components/ChatPanel.vue";
import GatewayStatusBar from "../components/GatewayStatusBar.vue";
import type { ChatSide } from "../composables/windowSync";
import { useAgentStore } from "../stores/agent";

const store = useAgentStore();
const side = ref<ChatSide>("above");
const unlisteners: UnlistenFn[] = [];

onMounted(async () => {
  await store.init();
  unlisteners.push(
    await listen<{ side: ChatSide }>("chat://placement", (e) => {
      if (e.payload?.side) side.value = e.payload.side;
    }),
  );
});

onUnmounted(() => {
  for (const u of unlisteners) u();
});
</script>

<template>
  <div class="bubble-window" :class="side">
    <div class="card">
      <GatewayStatusBar
        v-if="store.gatewayStatus.phase !== 'ready'"
        :status="store.gatewayStatus"
        @restart="store.restartGateway()"
      />
      <ChatPanel class="chat-area" />
    </div>
    <div class="tail" />
  </div>
</template>

<style scoped>
.bubble-window {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  box-sizing: border-box;
  padding: 4px;
  background: transparent;
  overflow: hidden;
}
/* 气泡在桌宠上方 → 内容贴底、尾巴在卡片下方朝下指 */
.bubble-window.above {
  justify-content: flex-end;
}
.bubble-window.above .card {
  order: 1;
}
.bubble-window.above .tail {
  order: 2;
  margin-top: -9px;
}
/* 气泡在桌宠下方 → 内容贴顶、尾巴在卡片上方朝上指 */
.bubble-window.below {
  justify-content: flex-start;
}
.bubble-window.below .card {
  order: 2;
}
.bubble-window.below .tail {
  order: 1;
  margin-bottom: -9px;
}

.card {
  width: 100%;
  max-height: calc(100% - 16px);
  display: flex;
  flex-direction: column;
  padding: 8px;
  box-sizing: border-box;
  background: rgba(255, 255, 255, 0.97);
  border-radius: 16px;
  box-shadow: 0 8px 28px rgba(15, 30, 60, 0.22);
  position: relative;
  z-index: 2;
}
.chat-area {
  flex: 1;
  min-height: 0;
  width: 100%;
  display: flex;
  flex-direction: column;
}

/* 旋转方块充当气泡尖角，被卡片遮住一半、露出指向桌宠的角 */
.tail {
  width: 18px;
  height: 18px;
  background: rgba(255, 255, 255, 0.97);
  transform: rotate(45deg);
  box-shadow: 0 8px 28px rgba(15, 30, 60, 0.16);
  z-index: 1;
}
</style>
