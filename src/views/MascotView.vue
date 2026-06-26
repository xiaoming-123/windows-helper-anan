<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import AvatarStage from "../avatar/AvatarStage.vue";
import {
  captureHomePosition,
  onAvatarPointerDown,
  onAvatarPointerUp,
  resetWindowPosition,
} from "../composables/useWindowDrag";
import { createRoamEngine } from "../composables/useRoam";
import { showChat } from "../composables/windowSync";
import { listenAvatarActions } from "../composables/useAvatarActions";
import { prepareSpeakText, speak, stopSpeak } from "../composables/useTts";
import { useAgentStore } from "../stores/agent";

const store = useAgentStore();
const avatarRef = ref<InstanceType<typeof AvatarStage> | null>(null);
const chatVisible = ref(false);
let lastPointer = { x: 0, y: 0 };

type RoamEngine = ReturnType<typeof createRoamEngine>;
let roam: RoamEngine | null = null;
const unlisteners: UnlistenFn[] = [];

onMounted(async () => {
  await store.init();
  await captureHomePosition();

  roam = createRoamEngine({
    setFacing: (d) => avatarRef.value?.setFacing(d),
    playMotion: (n) => avatarRef.value?.playMotion(n),
  });

  unlisteners.push(
    await listenAvatarActions({
      setFacing: (d) => avatarRef.value?.setFacing(d),
      playMotion: (n) => avatarRef.value?.playMotion(n),
      enableRoam: async () => {
        if (chatVisible.value) await setChat(false);
        await roam?.enable();
      },
      disableRoam: () => roam?.disable(),
      pauseRoam: (v) => roam?.setPaused(v),
    }),
  );
  unlisteners.push(await listen("tray://roam-toggle", () => void onRoamToggle()));
  unlisteners.push(await listen("tray://toggle-chat", () => void toggleChat()));
  unlisteners.push(
    await listen("tray://reset-position", () => void resetWindowPosition()),
  );
  unlisteners.push(
    await listen<{ text: string }>("tts://speak", (e) => {
      const text = prepareSpeakText(e.payload?.text ?? "");
      if (text) void speak(text, (lv) => avatarRef.value?.lipSync(lv));
    }),
  );
  unlisteners.push(await listen("tts://stop", () => stopSpeak()));
});

onUnmounted(() => {
  roam?.destroy();
  for (const u of unlisteners) u();
});

watch(
  () => store.expression,
  (name) => avatarRef.value?.setExpression(name),
);

async function setChat(visible: boolean) {
  chatVisible.value = visible;
  await showChat(visible);
  roam?.setPaused(visible); // 展开对话时暂停漫游，避免“拖着对话框走动”
}

async function toggleChat() {
  await setChat(!chatVisible.value);
}

async function onRoamToggle() {
  if (!roam) return;
  if (roam.isEnabled()) {
    roam.disable();
    return;
  }
  if (chatVisible.value) await setChat(false);
  await roam.enable();
}

async function onAvatarClick() {
  const region = avatarRef.value?.regionAtClient(lastPointer.x, lastPointer.y) ?? null;
  if (!chatVisible.value) await setChat(true); // 让回应可见
  if (region) {
    avatarRef.value?.touch(region, "tap"); // 本地即时反馈
    void store.interact(region, "tap"); // LLM 反馈
  } else {
    void store.greet();
  }
}

function onPointerDown(e: PointerEvent) {
  roam?.setPaused(true);
  onAvatarPointerDown(e);
}

function onPointerUp(e: PointerEvent) {
  lastPointer = { x: e.clientX, y: e.clientY };
  onAvatarPointerUp(
    e,
    () => void onAvatarClick(),
    () => void toggleChat(),
  );
  // 对话框可见时由 windowSync 的持续跟随负责粘住桌宠；否则恢复漫游
  if (!chatVisible.value) roam?.setPaused(false);
}
</script>

<template>
  <div class="mascot-root">
    <div
      class="avatar-zone"
      title="单击与安安互动，双击显示/隐藏对话，拖动移动"
      @pointerdown="onPointerDown"
      @pointerup="onPointerUp"
    >
      <AvatarStage ref="avatarRef" :speaking="store.speaking" />
      <span
        class="gw-dot"
        :class="store.gatewayStatus.phase"
        :title="store.gatewayStatus.message || store.gatewayStatus.phase"
      />
    </div>
  </div>
</template>

<style scoped>
.mascot-root {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
}
.avatar-zone {
  position: relative;
  cursor: grab;
  user-select: none;
  touch-action: none;
}
.avatar-zone:active {
  cursor: grabbing;
}
.gw-dot {
  position: absolute;
  top: 4px;
  right: 4px;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 2px solid rgba(255, 255, 255, 0.9);
  background: #9ca3af;
  pointer-events: none;
}
.gw-dot.starting,
.gw-dot.connecting {
  background: #f59e0b;
  animation: gw-pulse 1.2s ease-in-out infinite;
}
.gw-dot.ready {
  background: #22c55e;
}
.gw-dot.error,
.gw-dot.stopped {
  background: #ef4444;
}
@keyframes gw-pulse {
  50% {
    opacity: 0.45;
  }
}
</style>
