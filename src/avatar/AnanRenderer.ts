// 默认形象「安安」：参数化 Canvas 自绘骨架
// 视觉参考：英雄联盟蒸汽机器人 iRobot 皮肤 —— 白/银金属壳、黑色面屏、大圆发光眼、关节分段、胸口指示灯
import type {
  AvatarRenderer,
  Expression,
  Facing,
  HitRegion,
} from "./AvatarRenderer";

const W = 160;
const TOP_PAD = 12; // 顶部留白，避免天线/发光球被裁切
const H = 180 + TOP_PAD;
const CX = W / 2;
const SCALE = 2;

const HEAD = { x: CX, y: 56, r: 44 };
const BODY = { x: CX, y: 118, w: 72, h: 58 };
const CORE = { x: CX, y: 122, r: 11 };

// iRobot 风色板：白/银壳体 + 深灰关节 + 青蓝发光
const C = {
  shellHi: "#fafafa",
  shellMid: "#e8e8ed",
  shellLo: "#c8c8d0",
  joint: "#0066aa",
  jointHi: "#00b8ff",
  jointGlow: "rgba(0,184,255,",
  screen: "#1a1a1c",
  glow: "#00c8ff",
  glowSoft: "rgba(0,200,255,",
  glowDim: "#0090cc",
  chrome: "#b0b0b8",
};

interface MotionState {
  name: string;
  start: number;
  dur: number;
}

export class AnanRenderer implements AvatarRenderer {
  private canvas: HTMLCanvasElement | null = null;
  private ctx: CanvasRenderingContext2D | null = null;
  private raf = 0;
  private t = 0;

  private expression: Expression = "neutral";
  private facingTarget = 1; // 1=右 -1=左，缓动实现转身
  private facingScale = 1;
  private speaking = false;
  private lipTarget = -1;
  private mouthOpen = 0;
  private blink = 0;
  private nextBlinkAt = 1.5;
  private motion: MotionState = { name: "idle", start: 0, dur: 0 };

  async load(container: HTMLElement): Promise<void> {
    const canvas = document.createElement("canvas");
    canvas.width = W * SCALE;
    canvas.height = H * SCALE;
    canvas.style.width = `${W}px`;
    canvas.style.height = `${H}px`;
    canvas.style.display = "block";
    container.replaceChildren(canvas);
    this.canvas = canvas;
    const ctx = canvas.getContext("2d");
    if (ctx) {
      ctx.scale(SCALE, SCALE);
      this.ctx = ctx;
    }
    this.loop();
  }

  destroy(): void {
    cancelAnimationFrame(this.raf);
    this.canvas?.remove();
    this.canvas = null;
    this.ctx = null;
  }

  playMotion(name: string): void {
    if (name === "idle") {
      this.motion = { name: "idle", start: this.t, dur: 0 };
      return;
    }
    const dur =
      name === "wave"
        ? 1.6
        : name === "nod"
          ? 0.9
          : name === "jump"
            ? 0.6
            : name === "sit"
              ? 0.45
              : 0;
    this.motion = { name, start: this.t, dur };
  }

  setExpression(name: string): void {
    this.expression = (name as Expression) ?? "neutral";
  }

  setSpeaking(speaking: boolean): void {
    this.speaking = speaking;
    if (!speaking) this.lipTarget = -1;
  }

  lipSync(level: number): void {
    this.lipTarget = Math.max(0, Math.min(1, level));
  }

  setFacing(dir: Facing): void {
    this.facingTarget = dir === "left" ? -1 : 1;
  }

  hitRegion(x: number, y: number): HitRegion | null {
    y -= TOP_PAD; // 命中测试在角色逻辑坐标系（不含顶栏留白）
    if (y > 156 && x > CX - 40 && x < CX + 40) return "foot";
    if ((x < CX - 38 || x > CX + 38) && y > 100 && y < 155) return "hand";
    if (Math.hypot(x - CORE.x, y - CORE.y) < CORE.r + 2) return "core";
    if (Math.hypot(x - HEAD.x, y - HEAD.y) < HEAD.r) {
      return y < HEAD.y - 6 ? "head" : "face";
    }
    if (y > 92 && y < 150 && x > CX - 36 && x < CX + 36) return "belly";
    return null;
  }

  onTouch(region: HitRegion, _gesture: string): void {
    const react: Record<HitRegion, [Expression, string]> = {
      head: ["shy", "nod"],
      face: ["surprise", "nod"],
      belly: ["surprise", "jump"],
      hand: ["happy", "wave"],
      foot: ["surprise", "jump"],
      core: ["think", "idle"],
    };
    const [expr, motion] = react[region] ?? ["happy", "wave"];
    this.expression = expr;
    this.playMotion(motion);
    window.setTimeout(() => {
      if (this.expression === expr) this.expression = "neutral";
    }, 1400);
  }

  private loop = () => {
    this.t += 0.016;
    if (this.t >= this.nextBlinkAt) {
      this.blink = 10;
      this.nextBlinkAt = this.t + 2.2 + Math.random() * 3;
    }
    if (this.blink > 0) this.blink -= 1;
    if (this.motion.dur > 0 && this.t - this.motion.start > this.motion.dur) {
      // sit 过渡结束后保持坐姿，直到 idle/stand
      if (this.motion.name === "sit") {
        this.motion = { name: "sit", start: this.t, dur: 0 };
      } else {
        this.motion = { name: "idle", start: this.t, dur: 0 };
      }
    }
    // 朝向缓动：scaleX 1→0→-1，过零时收窄 = 转身感
    this.facingScale += (this.facingTarget - this.facingScale) * 0.14;
    this.draw();
    this.raf = requestAnimationFrame(this.loop);
  };

  private motionPhase(): number {
    if (this.motion.dur <= 0) return (this.t - this.motion.start) % 1;
    return (this.t - this.motion.start) / this.motion.dur;
  }

  // —— 绘制工具 ——

  /** 金属壳体径向渐变（白/银高光） */
  private shellGrad(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    r: number,
  ): CanvasGradient {
    const g = ctx.createRadialGradient(
      x - r * 0.35,
      y - r * 0.4,
      r * 0.05,
      x,
      y + r * 0.05,
      r,
    );
    g.addColorStop(0, C.shellHi);
    g.addColorStop(0.5, C.shellMid);
    g.addColorStop(0.85, C.shellLo);
    g.addColorStop(1, C.chrome);
    return g;
  }

  /** 绘制机器人壳体部件 */
  private drawPart(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    rx: number,
    ry: number,
    rot = 0,
  ) {
    ctx.save();
    ctx.translate(x, y);
    if (rot) ctx.rotate(rot);

    ctx.shadowColor = "rgba(0,0,0,0.15)";
    ctx.shadowBlur = 6;
    ctx.shadowOffsetY = 2;
    ctx.fillStyle = this.shellGrad(ctx, 0, 0, Math.max(rx, ry));
    ctx.beginPath();
    ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.shadowBlur = 0;
    ctx.shadowOffsetY = 0;

    // 顶部高光条
    ctx.fillStyle = "rgba(255,255,255,0.55)";
    ctx.beginPath();
    ctx.ellipse(-rx * 0.2, -ry * 0.35, rx * 0.55, ry * 0.22, -0.15, 0, Math.PI * 2);
    ctx.fill();

    // 细描边
    ctx.strokeStyle = "rgba(160,160,168,0.6)";
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
    ctx.stroke();

    ctx.restore();
  }

  /** 关节环（科技蓝连接圈 + 微光） */
  private drawJoint(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    w: number,
    h: number,
  ) {
    // 外圈光晕
    ctx.fillStyle = `${C.jointGlow}0.25)`;
    ctx.beginPath();
    ctx.ellipse(x, y, w + 1.5, h + 1.5, 0, 0, Math.PI * 2);
    ctx.fill();

    const g = ctx.createLinearGradient(x - w, y, x + w, y);
    g.addColorStop(0, C.joint);
    g.addColorStop(0.35, C.jointHi);
    g.addColorStop(0.65, C.glow);
    g.addColorStop(1, C.joint);
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.ellipse(x, y, w, h, 0, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = `${C.jointGlow}0.6)`;
    ctx.lineWidth = 0.8;
    ctx.beginPath();
    ctx.ellipse(x, y, w, h, 0, 0, Math.PI * 2);
    ctx.stroke();
  }

  /** 发光圆环（眼睛/指示灯） */
  private drawGlowRing(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    r: number,
    intensity: number,
  ) {
    const outer = ctx.createRadialGradient(x, y, r * 0.5, x, y, r + 4);
    outer.addColorStop(0, `${C.glowSoft}${0.9 * intensity})`);
    outer.addColorStop(0.6, `${C.glowSoft}${0.35 * intensity})`);
    outer.addColorStop(1, `${C.glowSoft}0)`);
    ctx.fillStyle = outer;
    ctx.beginPath();
    ctx.arc(x, y, r + 4, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = C.screen;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fill();

    const ring = ctx.createRadialGradient(x, y, r * 0.3, x, y, r * 0.85);
    ring.addColorStop(0, C.glow);
    ring.addColorStop(0.7, C.glowDim);
    ring.addColorStop(1, "rgba(0,100,140,0.8)");
    ctx.fillStyle = ring;
    ctx.beginPath();
    ctx.arc(x, y, r * 0.85, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = `rgba(255,255,255,${0.85 * intensity})`;
    ctx.beginPath();
    ctx.arc(x - r * 0.15, y - r * 0.15, r * 0.22, 0, Math.PI * 2);
    ctx.fill();
  }

  // —— 主绘制 ——

  private draw() {
    const ctx = this.ctx;
    if (!ctx) return;
    ctx.clearRect(0, 0, W, H);

    const breathe = Math.sin(this.t * 2) * 0.012;
    const p = this.motionPhase();
    const walking = this.motion.name === "walk";
    const sitting = this.motion.name === "sit";
    const walkSin = walking ? Math.sin(p * Math.PI * 2) : 0;
    const legSwing = walkSin * 9;
    const armSwing = walkSin * 0.36;
    const walkBob = walking ? Math.abs(walkSin) * 2.5 : 0;

    let bodyDY = walking ? -walkBob : sitting ? 10 : 0;
    let armRaise = 0;
    let headDY = Math.sin(this.t * 1.5) * (sitting ? 0.4 : 1.0) + (walking ? walkBob * 0.35 : 0);
    if (this.motion.name === "jump") bodyDY = -Math.abs(Math.sin(p * Math.PI)) * 20;
    if (this.motion.name === "nod") headDY += Math.sin(p * Math.PI * 2) * 6;
    if (this.motion.name === "wave") armRaise = Math.sin(p * Math.PI * 8) * 0.55 - 0.75;
    if (sitting && this.motion.dur > 0) {
      // 坐下过渡：缓降
      bodyDY *= Math.min(1, p * 2);
    }

    ctx.save();
    // 转身：水平 scale 缓动（过 0 时侧身收窄）
    if (Math.abs(this.facingScale) > 0.02) {
      ctx.translate(CX, 0);
      ctx.scale(this.facingScale, 1);
      ctx.translate(-CX, 0);
    }
    ctx.translate(0, bodyDY);

    ctx.translate(0, TOP_PAD);

    this.drawShadow(ctx, bodyDY);
    if (sitting) {
      this.drawLegsSit(ctx);
      this.drawArm(ctx, -1, 0.62);
      this.drawArm(ctx, 1, -0.62);
    } else {
      this.drawLegs(ctx, legSwing);
      this.drawArm(
        ctx,
        -1,
        walking ? armSwing : Math.sin(this.t * 1.5 + 1) * 0.06,
      );
      this.drawArm(ctx, 1, walking ? -armSwing : armRaise);
    }
    this.drawBody(ctx, sitting ? 0.88 + breathe * 0.5 : 1 + breathe);
    this.drawCore(ctx);
    this.drawNeck(ctx, headDY);
    this.drawHead(ctx, headDY);
    this.drawFaceScreen(ctx, headDY);
    this.drawAntenna(ctx, headDY);

    ctx.restore();
  }

  private drawShadow(ctx: CanvasRenderingContext2D, dy: number) {
    const spread = 36 - dy * 0.5;
    const g = ctx.createRadialGradient(CX, H - 5, 0, CX, H - 5, spread);
    g.addColorStop(0, `rgba(0,0,0,${0.18 - dy * 0.003})`);
    g.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.ellipse(CX, H - 5, spread, 6, 0, 0, Math.PI * 2);
    ctx.fill();
  }

  private drawLegs(ctx: CanvasRenderingContext2D, swing: number) {
    for (const [side, lx] of [[-1, CX - 16], [1, CX + 16]] as const) {
      const ox = side * swing;
      this.drawPart(ctx, lx + ox, 139, 8, 16); // 腿
      this.drawJoint(ctx, lx + ox * 0.7, 153, 9, 3.5); // 关节
      this.drawPart(ctx, lx + ox * 0.55, 165, 11, 8); // 脚
    }
  }

  /** 坐姿：腿弯曲收拢 */
  private drawLegsSit(ctx: CanvasRenderingContext2D) {
    for (const [side, lx] of [[-1, CX - 20], [1, CX + 20]] as const) {
      this.drawPart(ctx, lx, 154, 9, 8);
      this.drawJoint(ctx, lx + side * 4, 148, 7.5, 3);
      this.drawPart(ctx, lx + side * 10, 142, 10, 7);
    }
  }

  private drawArm(ctx: CanvasRenderingContext2D, side: -1 | 1, raise: number) {
    const baseX = CX + side * 42;
    const baseY = 111;
    ctx.save();
    ctx.translate(baseX, baseY);
    ctx.rotate(raise * side);
    this.drawPart(ctx, side * 1.5, 10, 7.5, 17, side * 0.22); // 胳膊
    this.drawJoint(ctx, side * 3.5, 22, 8, 3); // 关节
    this.drawPart(ctx, side * 4.5, 32, 10, 10, side * 0.3); // 圆爪手
    ctx.restore();
  }

  private drawBody(ctx: CanvasRenderingContext2D, scaleY: number) {
    ctx.save();
    ctx.translate(BODY.x, BODY.y);
    ctx.scale(1, scaleY);
    this.drawPart(ctx, 0, 0, BODY.w / 2, BODY.h / 2);
    // 胸甲中线装饰
    ctx.strokeStyle = "rgba(160,160,168,0.4)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, -BODY.h / 2 + 8);
    ctx.lineTo(0, BODY.h / 2 - 8);
    ctx.stroke();
    ctx.restore();
  }

  private drawNeck(ctx: CanvasRenderingContext2D, headDY: number) {
    this.drawJoint(ctx, CX, HEAD.y + HEAD.r - 8 + headDY, 14, 4);
  }

  private drawCore(ctx: CanvasRenderingContext2D) {
    const ex = this.expression;
    const lively =
      this.speaking || this.lipTarget > 0 || ex === "think" ? 1 : 0.4;
    const pulse = 0.7 + Math.sin(this.t * 2.8) * 0.25;
    const cx = CORE.x;
    const cy = CORE.y;

    // 外圈凹槽（科技蓝暗环）
    ctx.fillStyle = C.joint;
    ctx.beginPath();
    ctx.arc(cx, cy, CORE.r + 3, 0, Math.PI * 2);
    ctx.fill();

    // 发光核心（Apple 风指示灯）
    const outer = ctx.createRadialGradient(cx, cy, 0, cx, cy, CORE.r + 8);
    outer.addColorStop(0, `${C.glowSoft}${0.7 * pulse * lively})`);
    outer.addColorStop(0.5, `${C.glowSoft}${0.25 * pulse * lively})`);
    outer.addColorStop(1, `${C.glowSoft}0)`);
    ctx.fillStyle = outer;
    ctx.beginPath();
    ctx.arc(cx, cy, CORE.r + 8, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = C.glow;
    ctx.globalAlpha = pulse * lively;
    ctx.beginPath();
    ctx.arc(cx, cy, CORE.r, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;

    ctx.fillStyle = "rgba(255,255,255,0.7)";
    ctx.beginPath();
    ctx.arc(cx - 2, cy - 2, CORE.r * 0.35, 0, Math.PI * 2);
    ctx.fill();
  }

  private drawHead(ctx: CanvasRenderingContext2D, dy: number) {
    const y = HEAD.y + dy;
    this.drawPart(ctx, HEAD.x, y, HEAD.r, HEAD.r * 0.96);
  }

  /** 头顶天线（替代呆毛，iRobot 风） */
  private drawAntenna(ctx: CanvasRenderingContext2D, dy: number) {
    const ex = this.expression;
    const baseX = HEAD.x;
    const baseY = HEAD.y - HEAD.r + 4 + dy;
    let sway = Math.sin(this.t * 2.5) * 3;
    if (ex === "surprise") sway = Math.sin(this.t * 8) * 2;
    if (ex === "happy") sway += Math.sin(this.t * 4) * 2;

    ctx.save();
    ctx.strokeStyle = C.shellLo;
    ctx.lineWidth = 3;
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(baseX, baseY);
    ctx.lineTo(baseX + sway, baseY - 14);
    ctx.stroke();

    // 天线顶端小球
    const tipX = baseX + sway;
    const tipY = baseY - 14;
    this.drawGlowRing(ctx, tipX, tipY, 3, ex === "think" ? 1 : 0.5);
    ctx.restore();
  }

  /** 黑色面屏 + 发光圆眼 + LED 嘴 */
  private drawFaceScreen(ctx: CanvasRenderingContext2D, dy: number) {
    const hy = HEAD.y + dy;
    const sx = HEAD.x;
    const sy = hy + 4;
    const sw = 52;
    const sh = 38;

    // 面屏底板
    ctx.fillStyle = C.screen;
    ctx.beginPath();
    ctx.roundRect(sx - sw / 2, sy - sh / 2, sw, sh, 10);
    ctx.fill();
    ctx.strokeStyle = "rgba(80,80,88,0.8)";
    ctx.lineWidth = 1.5;
    ctx.stroke();

    this.drawRobotEyes(ctx, sy, dy);
    this.drawStatusLeds(ctx, sy, dy);
    this.drawLedMouth(ctx, sy + 14, dy);
  }

  private drawRobotEyes(
    ctx: CanvasRenderingContext2D,
    sy: number,
    _dy: number,
  ) {
    const ex = this.expression;
    const blinking = this.blink > 0;
    const blinkT = blinking ? 1 - this.blink / 10 : 0;
    let eyeR = 9;
    if (ex === "surprise") eyeR = 11;
    if (ex === "sleepy") eyeR = 5;
    if (ex === "shy") eyeR = 7.5;
    eyeR *= 1 - blinkT * 0.85;

    const eyeY = sy - 2;
    const eo = 16;
    const glowInt =
      ex === "happy" || ex === "surprise" || this.speaking ? 1 : 0.75;

    for (const s of [-1, 1] as const) {
      const cx = HEAD.x + s * eo;

      if ((ex === "happy" || ex === "sleepy") && !blinking && eyeR > 4) {
        // 弯月 LED 眼
        ctx.strokeStyle = C.glow;
        ctx.lineWidth = 2.5;
        ctx.shadowColor = C.glow;
        ctx.shadowBlur = 6;
        ctx.beginPath();
        ctx.arc(cx, eyeY + 2, eyeR * 0.85, Math.PI * 1.15, Math.PI * 1.85);
        ctx.stroke();
        ctx.shadowBlur = 0;
        continue;
      }

      if (eyeR > 2) {
        this.drawGlowRing(ctx, cx, eyeY, eyeR, glowInt);
      }
    }
  }

  /** 脸颊状态灯（替代腮红） */
  private drawStatusLeds(
    ctx: CanvasRenderingContext2D,
    sy: number,
    _dy: number,
  ) {
    const ex = this.expression;
    const on =
      ex === "shy" || ex === "happy" || ex === "surprise" ? 0.9 : 0.25;
    const color = ex === "shy" ? "#ff6688" : C.glow;
    for (const s of [-1, 1] as const) {
      const lx = HEAD.x + s * 24;
      const ly = sy + 6;
      ctx.fillStyle = color;
      ctx.globalAlpha = on;
      ctx.shadowColor = color;
      ctx.shadowBlur = on > 0.5 ? 5 : 0;
      ctx.beginPath();
      ctx.arc(lx, ly, 2, 0, Math.PI * 2);
      ctx.fill();
      ctx.shadowBlur = 0;
      ctx.globalAlpha = 1;
    }
  }

  private drawLedMouth(ctx: CanvasRenderingContext2D, my: number, _dy: number) {
    const ex = this.expression;
    let target = ex === "surprise" ? 0.7 : ex === "happy" ? 0.3 : 0;
    if (this.lipTarget >= 0) target = this.lipTarget;
    else if (this.speaking) target = 0.2 + Math.abs(Math.sin(this.t * 10)) * 0.6;
    this.mouthOpen += (target - this.mouthOpen) * 0.38;

    ctx.shadowColor = C.glow;
    ctx.shadowBlur = 4;
    ctx.strokeStyle = C.glow;
    ctx.fillStyle = C.glow;
    ctx.lineWidth = 2;
    ctx.lineCap = "round";

    if (this.mouthOpen > 0.15) {
      // 说话：LED 竖条音波
      const bars = 5;
      const gap = 3.5;
      const totalW = (bars - 1) * gap;
      for (let i = 0; i < bars; i++) {
        const h = 2 + this.mouthOpen * (3 + Math.sin(this.t * 12 + i) * 2);
        const bx = HEAD.x - totalW / 2 + i * gap;
        ctx.globalAlpha = 0.6 + this.mouthOpen * 0.4;
        ctx.fillRect(bx - 1, my - h / 2, 2, h);
      }
      ctx.globalAlpha = 1;
      ctx.shadowBlur = 0;
      return;
    }

    ctx.beginPath();
    if (ex === "happy") {
      ctx.arc(HEAD.x, my - 2, 8, 0.15 * Math.PI, 0.85 * Math.PI);
    } else if (ex === "sad") {
      ctx.strokeStyle = C.glowDim;
      ctx.arc(HEAD.x, my + 6, 6, 1.15 * Math.PI, 1.85 * Math.PI);
    } else if (ex === "think") {
      ctx.moveTo(HEAD.x - 6, my);
      ctx.lineTo(HEAD.x + 6, my);
    } else if (ex === "sleepy") {
      ctx.moveTo(HEAD.x - 5, my);
      ctx.lineTo(HEAD.x + 5, my);
    } else {
      ctx.moveTo(HEAD.x - 5, my);
      ctx.lineTo(HEAD.x + 5, my);
    }
    ctx.stroke();
    ctx.shadowBlur = 0;
  }
}
