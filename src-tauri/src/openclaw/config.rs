// OpenClaw 项目内配置：读取 openclaw/.env 与路径
use std::path::PathBuf;

use crate::error::AppError;

pub const AGENT_ID: &str = "desktop-helper";
pub const SESSION_KEY: &str = "agent:desktop-helper:main";
pub const DEFAULT_GATEWAY_URL: &str = "ws://127.0.0.1:18789";

#[derive(Debug, Clone)]
pub struct OpenClawConfig {
    pub project_root: PathBuf,
    pub gateway_url: String,
    pub gateway_token: String,
    pub agent_id: String,
    pub session_key: String,
    pub state_dir: PathBuf,
    pub config_path: PathBuf,
    pub openclaw_entry: PathBuf,
}

impl OpenClawConfig {
    pub fn load() -> Result<Self, AppError> {
        let project_root = resolve_project_root();
        load_dotenv(project_root.join("openclaw").join(".env"));

        let gateway_url = std::env::var("OPENCLAW_GATEWAY_URL")
            .unwrap_or_else(|_| DEFAULT_GATEWAY_URL.to_string());
        let gateway_token = std::env::var("OPENCLAW_GATEWAY_TOKEN").map_err(|_| {
            AppError::OpenClaw("缺少 OPENCLAW_GATEWAY_TOKEN，请配置 openclaw/.env".into())
        })?;

        let state_dir = std::env::var("OPENCLAW_STATE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| project_root.join("openclaw").join("state"));
        let config_path = std::env::var("OPENCLAW_CONFIG_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| project_root.join("openclaw").join("openclaw.json"));
        let openclaw_entry = project_root.join("node_modules").join("openclaw").join("openclaw.mjs");

        if !openclaw_entry.is_file() {
            return Err(AppError::OpenClaw(format!(
                "未找到 OpenClaw 入口: {}",
                openclaw_entry.display()
            )));
        }

        Ok(Self {
            project_root,
            gateway_url,
            gateway_token,
            agent_id: AGENT_ID.to_string(),
            session_key: SESSION_KEY.to_string(),
            state_dir,
            config_path,
            openclaw_entry,
        })
    }
}

fn resolve_project_root() -> PathBuf {
    if let Ok(dir) = std::env::var("WINDOWS_HELPER_ROOT") {
        return PathBuf::from(dir);
    }
    let mut dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for _ in 0..6 {
        if dir.join("openclaw").join("openclaw.json").is_file() {
            return dir;
        }
        if !dir.pop() {
            break;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn load_dotenv(path: PathBuf) {
    let Ok(content) = std::fs::read_to_string(&path) else {
        return;
    };
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"');
        if !key.is_empty() && std::env::var(key).is_err() {
            std::env::set_var(key, value);
        }
    }
}

pub fn ensure_openclaw_dirs(cfg: &OpenClawConfig) -> Result<(), AppError> {
    std::fs::create_dir_all(&cfg.state_dir)
        .map_err(|e| AppError::OpenClaw(format!("创建 state 目录失败: {e}")))?;
    if let Some(parent) = cfg.config_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AppError::OpenClaw(format!("创建配置目录失败: {e}")))?;
    }
    let workspace = cfg.project_root.join("openclaw").join("workspace");
    std::fs::create_dir_all(&workspace)
        .map_err(|e| AppError::OpenClaw(format!("创建 workspace 失败: {e}")))?;
    let memory_md = workspace.join("MEMORY.md");
    if !memory_md.is_file() {
        std::fs::write(
            &memory_md,
            "# MEMORY.md\n\n长期记忆由助手在对话中维护。\n",
        )
        .map_err(|e| AppError::OpenClaw(format!("创建 MEMORY.md 失败: {e}")))?;
    }
    clear_failed_agent_session(cfg)?;
    Ok(())
}

/// 清除因 context overflow 等原因标记为 failed 的会话映射，下次对话自动新建 session
fn clear_failed_agent_session(cfg: &OpenClawConfig) -> Result<(), AppError> {
    let sessions_path = cfg
        .state_dir
        .join("agents")
        .join(&cfg.agent_id)
        .join("sessions")
        .join("sessions.json");
    if !sessions_path.is_file() {
        return Ok(());
    }
    let raw = std::fs::read_to_string(&sessions_path)
        .map_err(|e| AppError::OpenClaw(format!("读取 sessions.json 失败: {e}")))?;
    let mut root: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| AppError::OpenClaw(format!("解析 sessions.json 失败: {e}")))?;
    let Some(obj) = root.as_object_mut() else {
        return Ok(());
    };
    let session_key = cfg.session_key.clone();
    let Some(entry) = obj.get(&session_key) else {
        return Ok(());
    };
    let status = entry.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if status == "failed" {
        obj.remove(&session_key);
        let updated = serde_json::to_string_pretty(&root)
            .map_err(|e| AppError::OpenClaw(format!("序列化 sessions.json 失败: {e}")))?;
        std::fs::write(&sessions_path, updated)
            .map_err(|e| AppError::OpenClaw(format!("写入 sessions.json 失败: {e}")))?;
        tracing::info!("已清除 failed 状态的 OpenClaw 会话: {session_key}");
    }
    Ok(())
}

fn url_from_ws(gateway_url: &str) -> Result<(String, u16), AppError> {
    let trimmed = gateway_url.trim();
    let without_scheme = trimmed
        .strip_prefix("ws://")
        .or_else(|| trimmed.strip_prefix("wss://"))
        .unwrap_or(trimmed);
    let (host, port) = without_scheme
        .split_once(':')
        .map(|(h, p)| (h.to_string(), p.parse::<u16>().unwrap_or(18789)))
        .unwrap_or((without_scheme.to_string(), 18789));
    Ok((host, port))
}

pub fn gateway_tcp_addr(gateway_url: &str) -> Result<(String, u16), AppError> {
    url_from_ws(gateway_url)
}
