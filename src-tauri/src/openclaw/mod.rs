// OpenClaw Gateway 集成：配置、进程托管、WebSocket 客户端、审批桥接
mod approval;
mod client;
mod config;
mod supervisor;

pub use approval::ApprovalCoordinator;
pub use client::OpenClawClient;
pub use config::{ensure_openclaw_dirs, OpenClawConfig};
pub use supervisor::{spawn_supervisor_task, OpenClawSupervisor};
