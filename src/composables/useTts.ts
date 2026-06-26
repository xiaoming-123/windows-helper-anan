// TTS 播放 + 口型驱动：调用后端合成 mp3 → WebAudio AnalyserNode 取音频幅度 → lipSync(0..1)
// 引擎无关：换任何能产出音频字节的 TTS 都复用本管道；合成失败时静默回退（调用方仍有文本节拍口型）
import { invoke } from "@tauri-apps/api/core";

const MOUTH_GAIN = 2.2;

let audioCtx: AudioContext | null = null;
let current: HTMLAudioElement | null = null;
let activeSpeak: Promise<void> | null = null;
let lastSpeakKey = "";

/** 剥离情感/动作方括号标签、emoji 与多余空白，供 TTS 朗读（不读表情） */
export function prepareSpeakText(raw: string): string {
  return raw
    .replace(/\[[^\]]*]/g, "")
    .replace(/\p{Extended_Pictographic}/gu, "")
    .replace(/\s+/g, " ")
    .trim();
}

function ctx(): AudioContext {
  audioCtx ??= new AudioContext();
  return audioCtx;
}

export function stopSpeak(): void {
  if (current) {
    current.pause();
    current.src = "";
    current = null;
  }
  activeSpeak = null;
  lastSpeakKey = "";
}

// 合成并播放文本，按音频幅度回调口型开合度；播放结束 resolve
export async function speak(
  text: string,
  onLevel: (level: number) => void,
): Promise<void> {
  const normalized = prepareSpeakText(text);
  if (!normalized) return;

  // 同一段正文正在播或刚播完，避免重复触发
  if (normalized === lastSpeakKey && activeSpeak) return;

  stopSpeak();
  lastSpeakKey = normalized;

  let bytes: number[];
  try {
    bytes = await invoke<number[]>("synthesize_tts", { text: normalized });
  } catch (e) {
    console.warn("[tts] 合成失败，回退文本节拍口型:", e);
    lastSpeakKey = "";
    return;
  }
  if (!bytes?.length) {
    lastSpeakKey = "";
    return;
  }
  const blob = new Blob([new Uint8Array(bytes)], { type: "audio/mpeg" });
  const url = URL.createObjectURL(blob);
  const audio = new Audio(url);
  current = audio;

  const ac = ctx();
  await ac.resume().catch(() => {});
  const srcNode = ac.createMediaElementSource(audio);
  const analyser = ac.createAnalyser();
  analyser.fftSize = 256;
  srcNode.connect(analyser);
  analyser.connect(ac.destination);
  const data = new Uint8Array(analyser.frequencyBinCount);

  let raf = 0;
  const tick = () => {
    analyser.getByteTimeDomainData(data);
    let sum = 0;
    for (let i = 0; i < data.length; i++) {
      const v = (data[i] - 128) / 128;
      sum += v * v;
    }
    const rms = Math.sqrt(sum / data.length);
    onLevel(Math.min(1, rms * MOUTH_GAIN));
    raf = requestAnimationFrame(tick);
  };

  const playPromise = new Promise<void>((resolve) => {
    const cleanup = () => {
      cancelAnimationFrame(raf);
      onLevel(0);
      URL.revokeObjectURL(url);
      if (current === audio) current = null;
      if (activeSpeak === playPromise) activeSpeak = null;
      resolve();
    };
    audio.onended = cleanup;
    audio.onerror = cleanup;
    void audio
      .play()
      .then(() => {
        raf = requestAnimationFrame(tick);
      })
      .catch(cleanup);
  });

  activeSpeak = playPromise;
  return playPromise;
}
