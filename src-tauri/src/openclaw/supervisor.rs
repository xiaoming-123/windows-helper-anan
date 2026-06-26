// OpenClaw Gateway 进程托管：自动拉起与健康探测
use std::fs::OpenOptions;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::time::sleep;

use super::config::OpenClawConfig;
use crate::error::AppError;
use crate::types::GatewayStatusPayload;

const STARTUP_TIMEOUT: Duration = Duration::from_secs(90);
const POLL_INTERVAL: Duration = Duration::from_millis(800);

pub struct OpenClawSupervisor {
    cfg: OpenClawConfig,
    child: Mutex<Option<Child>>,
    phase: Mutex<GatewayPhase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GatewayPhase {
    Stopped,
    Starting,
    Ready,
    Error,
}

impl OpenClawSupervisor {
    pub fn new(cfg: OpenClawConfig) -> Self {
        Self {
            cfg,
            child: Mutex::new(None),
            phase: Mutex::new(GatewayPhase::Stopped),
        }
    }

    pub async fn ensure_running(&self, app: &AppHandle) -> Result<(), AppError> {
        if self.is_gateway_reachable().await {
            self.set_phase(GatewayPhase::Ready).await;
            self.emit_status(app, "ready", "Gateway 已就绪");
            return Ok(());
        }

        self.set_phase(GatewayPhase::Starting).await;
        self.emit_status(app, "starting", "正在启动 OpenClaw Gateway…");

        self.spawn_gateway().await?;

        let deadline = tokio::time::Instant::now() + STARTUP_TIMEOUT;
        while tokio::time::Instant::now() < deadline {
            if self.is_gateway_reachable().await {
                self.set_phase(GatewayPhase::Ready).await;
                self.emit_status(app, "ready", "Gateway 已就绪");
                return Ok(());
            }
            if !self.child_alive().await {
                let msg = "Gateway 进程意外退出";
                self.set_phase(GatewayPhase::Error).await;
                self.emit_status(app, "error", msg);
                return Err(AppError::OpenClaw(msg.into()));
            }
            sleep(POLL_INTERVAL).await;
        }

        let msg = "Gateway 启动超时，请检查 openclaw 日志";
        self.set_phase(GatewayPhase::Error).await;
        self.emit_status(app, "error", msg);
        Err(AppError::OpenClaw(msg.into()))
    }

    pub async fn current_phase(&self) -> GatewayStatusPayload {
        let phase = *self.phase.lock().await;
        GatewayStatusPayload {
            phase: phase.as_str().to_string(),
            message: phase.default_message().map(str::to_string),
            agent_id: Some(self.cfg.agent_id.clone()),
        }
    }

    async fn spawn_gateway(&self) -> Result<(), AppError> {
        let mut guard = self.child.lock().await;
        if let Some(child) = guard.as_mut() {
            if child.try_wait().ok().flatten().is_none() {
                return Ok(());
            }
        }

        let node = which_node()?;
        let mut cmd = Command::new(node);
        cmd.arg(&self.cfg.openclaw_entry)
            .arg("gateway")
            .arg("run")
            .arg("--force")
            .current_dir(&self.cfg.project_root)
            .env("OPENCLAW_STATE_DIR", &self.cfg.state_dir)
            .env("OPENCLAW_CONFIG_PATH", &self.cfg.config_path)
            .env("WINDOWS_HELPER_ROOT", &self.cfg.project_root)
            .stdout(Stdio::null())
            .stderr(open_gateway_stderr_log(&self.cfg.state_dir)?);

        if let Ok(key) = std::env::var("LOCAL_LLM_API_KEY") {
            cmd.env("LOCAL_LLM_API_KEY", key);
        }

        let child = cmd
            .spawn()
            .map_err(|e| AppError::OpenClaw(format!("启动 Gateway 失败: {e}")))?;
        *guard = Some(child);
        Ok(())
    }

    async fn child_alive(&self) -> bool {
        let mut guard = self.child.lock().await;
        let Some(child) = guard.as_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(None) => true,
            _ => false,
        }
    }

    async fn is_gateway_reachable(&self) -> bool {
        let (host, port) = match super::config::gateway_tcp_addr(&self.cfg.gateway_url) {
            Ok(v) => v,
            Err(_) => return false,
        };
        tokio::net::TcpStream::connect((host.as_str(), port))
            .await
            .is_ok()
    }

    async fn set_phase(&self, phase: GatewayPhase) {
        *self.phase.lock().await = phase;
    }

    fn emit_status(&self, app: &AppHandle, phase: &str, message: &str) {
        let payload = GatewayStatusPayload {
            phase: phase.to_string(),
            message: Some(message.to_string()),
            agent_id: Some(self.cfg.agent_id.clone()),
        };
        let _ = app.emit("openclaw://status", payload);
    }
}

impl GatewayPhase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Ready => "ready",
            Self::Error => "error",
        }
    }

    fn default_message(self) -> Option<&'static str> {
        match self {
            Self::Stopped => Some("Gateway 未运行"),
            Self::Starting => Some("正在启动…"),
            Self::Ready => Some("Gateway 已就绪"),
            Self::Error => Some("Gateway 异常"),
        }
    }
}

fn open_gateway_stderr_log(state_dir: &std::path::Path) -> Result<Stdio, AppError> {
    let log_dir = state_dir.join("logs");
    std::fs::create_dir_all(&log_dir)
        .map_err(|e| AppError::OpenClaw(format!("创建 Gateway 日志目录失败: {e}")))?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("gateway.stderr.log"))
        .map_err(|e| AppError::OpenClaw(format!("打开 Gateway 日志失败: {e}")))?;
    Ok(Stdio::from(file))
}

fn which_node() -> Result<String, AppError> {
    if let Ok(p) = std::env::var("NODE_PATH") {
        let candidate = std::path::PathBuf::from(&p);
        if candidate.is_file() {
            return Ok(p);
        }
    }
    for name in ["node", "node.exe"] {
        if let Ok(output) = Command::new("where").arg(name).output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                if let Some(line) = text.lines().next() {
                    let path = line.trim();
                    if !path.is_empty() {
                        return Ok(path.to_string());
                    }
                }
            }
        }
    }
    Ok("node".to_string())
}

pub fn spawn_supervisor_task(app: AppHandle, supervisor: Arc<OpenClawSupervisor>) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = supervisor.ensure_running(&app).await {
            tracing::warn!("OpenClaw Gateway 自动启动失败: {e}");
        }
    });
}
