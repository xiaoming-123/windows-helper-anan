// 统一错误类型：可序列化后返回前端
use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("OpenClaw: {0}")]
    OpenClaw(String),
    #[error("存储失败: {0}")]
    Storage(String),
    #[error("语音合成失败: {0}")]
    Tts(String),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
