// 应用状态容器
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::memory::MemoryStore;
use crate::openclaw::{ApprovalCoordinator, OpenClawClient, OpenClawConfig, OpenClawSupervisor};

pub struct AppState {
    pub openclaw: Arc<Mutex<OpenClawClient>>,
    pub approvals: Arc<ApprovalCoordinator>,
    pub supervisor: Arc<OpenClawSupervisor>,
    pub thinking: Mutex<bool>,
    pub memory: Arc<MemoryStore>,
}

impl AppState {
    pub fn new(
        memory: MemoryStore,
        openclaw_cfg: OpenClawConfig,
        supervisor: Arc<OpenClawSupervisor>,
    ) -> Self {
        let memory = Arc::new(memory);
        let openclaw = Arc::new(Mutex::new(OpenClawClient::new(openclaw_cfg)));
        let approvals = Arc::new(ApprovalCoordinator::new(
            Arc::clone(&openclaw),
            Arc::clone(&memory),
        ));
        Self {
            openclaw,
            approvals,
            supervisor,
            thinking: Mutex::new(false),
            memory,
        }
    }
}
