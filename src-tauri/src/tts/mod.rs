// 语音合成（Edge Read Aloud / Edge TTS）：文本 → mp3 字节，供前端播放并以音频幅度驱动口型
// 起步采用微软在线 Read Aloud，token 由 msedge-tts 内部生成；后续可替换为本地 TTS。
use msedge_tts::tts::{client::connect, SpeechConfig};

use crate::error::AppError;

// 默认中文女声（可后续做成配置项）
const VOICE_NAME: &str = "Microsoft Server Speech Text to Speech Voice (zh-CN, XiaoxiaoNeural)";
const AUDIO_FORMAT: &str = "audio-24khz-48kbitrate-mono-mp3";

fn speech_config() -> SpeechConfig {
    SpeechConfig {
        voice_name: VOICE_NAME.to_owned(),
        audio_format: AUDIO_FORMAT.to_owned(),
        pitch: 0,
        rate: 0,
        volume: 0,
    }
}

// 阻塞式合成：在 spawn_blocking 中调用，返回 mp3 字节
pub fn synthesize_blocking(text: &str) -> Result<Vec<u8>, AppError> {
    let spoken = strip_for_speech(text);
    if spoken.is_empty() {
        return Err(AppError::Tts("无可朗读文本".into()));
    }
    let config = speech_config();
    let mut client =
        connect().map_err(|e| AppError::Tts(format!("连接 Edge TTS 失败: {e:?}")))?;
    let audio = client
        .synthesize(&spoken, &config)
        .map_err(|e| AppError::Tts(format!("合成失败: {e:?}")))?;
    Ok(audio.audio_bytes)
}

/// 去掉方括号标签与常见 emoji，避免 TTS 朗读表情标记
fn strip_for_speech(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(j) = (i + 1..chars.len()).find(|&k| chars[k] == ']') {
                i = j + 1;
                continue;
            }
        }
        if is_emoji(chars[i]) {
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_emoji(c: char) -> bool {
    matches!(c,
        '\u{1F300}'..='\u{1FAFF}'
            | '\u{2600}'..='\u{27BF}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{200D}'
    )
}
