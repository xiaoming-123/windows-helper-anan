// 可插拔形象渲染接口（Live2D / VRM / 精灵 / 3D / 自绘骨架适配器实现此契约）

// 情感标签（与 LLM 输出标签、表情资产一一对应，详见 docs/reviews/anan-desktop-pet）
export type Expression =
  | "neutral"
  | "happy"
  | "shy"
  | "surprise"
  | "think"
  | "sad"
  | "sleepy";

export type Facing = "left" | "right";

// 命中区域语义（点击不同身体部位触发不同反馈）
export type HitRegion = "head" | "face" | "belly" | "core" | "hand" | "foot";

export interface AvatarRenderer {
  load(container: HTMLElement): Promise<void>;
  destroy(): void;
  playMotion(name: string): void;
  setExpression(name: string): void;
  // 说话开关：等价于 lipSync(0.6) / lipSync(0)，保留以兼容现有调用方
  setSpeaking(speaking: boolean): void;
  // 实时口型：0..1 嘴开合度（TTS 音频幅度或文本节拍驱动）
  lipSync(level: number): void;
  // 朝向（走动方向镜像）
  setFacing(dir: Facing): void;
  // 命中测试：画布坐标 → 身体区域，未命中返回 null
  hitRegion(x: number, y: number): HitRegion | null;
  // 触碰反馈：区域 + 手势（tap/long_press/stroke）
  onTouch(region: HitRegion, gesture: string): void;
}
