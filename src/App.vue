<script setup lang="ts">
// 多窗入口：按当前窗口 label 分流（mascot 桌宠窗 / chat 对话窗）
import { getCurrentWindow } from "@tauri-apps/api/window";
import ConsentDialog from "./components/ConsentDialog.vue";
import MascotView from "./views/MascotView.vue";
import ChatView from "./views/ChatView.vue";

// 浏览器预览（无 Tauri 运行时）下回退到 mascot，避免空白
let label = "mascot";
try {
  label = getCurrentWindow().label;
} catch {
  label = "mascot";
}
</script>

<template>
  <MascotView v-if="label === 'mascot'" />
  <ChatView v-else />
  <ConsentDialog />
</template>
