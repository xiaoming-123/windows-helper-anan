// 桌宠权限网关：评估 OpenClaw / MCP 工具调用风险，决定 AUTO / CONFIRM / DENY
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ToolRiskLevel {
    ReadOnly,
    Write,
    Execute,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentPolicy {
    Auto,
    Confirm,
    Deny,
}

#[derive(Debug, Clone)]
pub struct SecurityAssessment {
    pub risk: ToolRiskLevel,
    pub policy: ConsentPolicy,
    pub reason: Option<String>,
}

impl ToolRiskLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "READ_ONLY",
            Self::Write => "WRITE",
            Self::Execute => "EXECUTE",
            Self::System => "SYSTEM",
        }
    }
}

pub struct SecurityGateway;

impl SecurityGateway {
    /// 根据工具名与预览文本评估风险与确认策略
    pub fn assess(tool_name: &str, preview: &str) -> SecurityAssessment {
        let name = tool_name.to_ascii_lowercase();
        let preview_lc = preview.to_ascii_lowercase();

        if is_blocked_preview(&preview_lc) {
            return SecurityAssessment {
                risk: ToolRiskLevel::System,
                policy: ConsentPolicy::Deny,
                reason: Some("命中危险命令/路径黑名单".into()),
            };
        }

        let risk = classify_tool_name(&name, &preview_lc);
        let policy = match risk {
            ToolRiskLevel::ReadOnly => ConsentPolicy::Auto,
            ToolRiskLevel::Write => ConsentPolicy::Confirm,
            ToolRiskLevel::Execute | ToolRiskLevel::System => ConsentPolicy::Confirm,
        };

        SecurityAssessment {
            risk,
            policy,
            reason: None,
        }
    }
}

fn classify_tool_name(name: &str, preview: &str) -> ToolRiskLevel {
    if name.contains("exec")
        || name.contains("process")
        || name.contains("shell")
        || name.contains("code_execution")
        || preview.contains("powershell")
        || preview.contains("cmd.exe")
        || preview.contains("bash ")
    {
        return ToolRiskLevel::Execute;
    }

    if name.contains("write")
        || name.contains("edit")
        || name.contains("apply_patch")
        || name.contains("delete")
        || name.contains("move")
    {
        return ToolRiskLevel::Write;
    }

    if name.starts_with("mcp__") && (preview.contains("write") || preview.contains("delete")) {
        return ToolRiskLevel::Write;
    }

    ToolRiskLevel::ReadOnly
}

fn is_blocked_preview(preview: &str) -> bool {
    const BLOCKED: &[&str] = &[
        "format ",
        "diskpart",
        "reg delete",
        "reg add",
        "remove-item -recurse",
        "rm -rf /",
        "del /f /s /q",
        "shutdown",
        "restart-computer",
        "stop-process -name",
        "invoke-webrequest",
        "curl http",
        "wget http",
        "\\windows\\system32",
        "id_rsa",
        ".env",
        "credentials",
    ];
    BLOCKED.iter().any(|b| preview.contains(b))
}
