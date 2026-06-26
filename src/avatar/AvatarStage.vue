<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { AnanRenderer } from "./AnanRenderer";
import type { AvatarRenderer, Facing, HitRegion } from "./AvatarRenderer";

const props = defineProps<{ speaking: boolean }>();

const root = ref<HTMLElement | null>(null);
let renderer: AvatarRenderer | null = null;

onMounted(async () => {
  if (!root.value) return;
  renderer = new AnanRenderer();
  await renderer.load(root.value);
  renderer.setSpeaking(props.speaking);
});

onUnmounted(() => {
  renderer?.destroy();
  renderer = null;
});

watch(
  () => props.speaking,
  (v) => renderer?.setSpeaking(v),
);

function setExpression(name: string) {
  renderer?.setExpression(name);
}

function playMotion(name: string) {
  renderer?.playMotion(name);
}

function setFacing(dir: Facing) {
  renderer?.setFacing(dir);
}

function lipSync(level: number) {
  renderer?.lipSync(level);
}

// 屏幕坐标 → 画布坐标 → 命中区域（逻辑尺寸 160×192，含顶栏留白）
function regionAtClient(clientX: number, clientY: number): HitRegion | null {
  if (!root.value || !renderer) return null;
  const rect = root.value.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return null;
  const x = ((clientX - rect.left) / rect.width) * 160;
  const y = ((clientY - rect.top) / rect.height) * 192;
  return renderer.hitRegion(x, y);
}

function touch(region: HitRegion, gesture: string) {
  renderer?.onTouch(region, gesture);
}

defineExpose({ setExpression, playMotion, setFacing, lipSync, regionAtClient, touch });
</script>

<template>
  <div ref="root" class="stage" />
</template>

<style scoped>
.stage {
  width: 160px;
  height: 192px;
  pointer-events: none;
}
</style>
