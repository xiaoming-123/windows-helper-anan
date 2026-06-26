// Agent 编排：OpenClaw Gateway 专用 agent 对话

use tauri::AppHandle;

use crate::error::AppError;
use crate::store::AppState;
use crate::types::ChatReply;

// 安安人设：温和桌宠 + 情感标签约定（标签经 client 抽取后驱动表情，不展示给用户）
const ANAN_PERSONA: &str = "你是桌面助手「安安」，一个温和、安静、好奇又贴心的卡通桌宠。\
说话简短自然、口语化，带一点呆萌可爱的语气，回复尽量控制在 1-3 句。\
请在回复文本中、于情绪变化处插入情感标签来驱动你的表情；标签为方括号小写英文，取值仅限：\
[neutral] [happy] [shy] [surprise] [think] [sad] [sleepy]。\
每段回复至少包含一个标签，标签紧贴在对应情绪的内容前；不要解释或提及这些标签本身。\
当用户要求你做身体动作时，同样用方括号动作标签驱动（不要解释标签）：\
[action:turn_left] 向左转；[action:turn_right] 向右转；\
[action:walk] 或 [action:walk_on] 开始在桌面走动；[action:walk_off] 或 [action:stop] 停止走动；\
[action:wave] 或 [action:reach] 伸手/挥手；[action:sit] 坐下；[action:stand] 或 [action:idle] 站起来。\
用户说「转过来」「向我挥手」「去走走」「坐下歇会」等时，务必在回复中带上对应动作标签。";

pub async fn handle(
    app: &AppHandle,
    state: &AppState,
    user_input: &str,
) -> Result<ChatReply, AppError> {
    let thinking = *state.thinking.lock().await;

    state.supervisor.ensure_running(app).await?;

    let reply = {
        let client = state.openclaw.lock().await;
        client
            .run_agent(app, user_input, thinking, Some(ANAN_PERSONA))
            .await?
    };

    state.memory.append_exchange(user_input, &reply.content)?;

    Ok(reply)
}

// 分区触碰互动：区域+手势 → 组装提示词 → 走与对话相同的 LLM 流程（情感标签同样驱动表情）
pub async fn handle_interaction(
    app: &AppHandle,
    state: &AppState,
    region: &str,
    gesture: &str,
) -> Result<ChatReply, AppError> {
    let prompt = interaction_prompt(region, gesture);
    let thinking = *state.thinking.lock().await;

    state.supervisor.ensure_running(app).await?;

    let reply = {
        let client = state.openclaw.lock().await;
        client
            .run_agent(app, &prompt, thinking, Some(ANAN_PERSONA))
            .await?
    };

    state.memory.append_exchange(&prompt, &reply.content)?;
    Ok(reply)
}

// 触碰区域 → 自然语言动作（localization 映射，非意图分支：回应仍由 LLM 决策）
fn interaction_prompt(region: &str, gesture: &str) -> String {
    let action = match region {
        "head" => "用户温柔地摸了摸你的头",
        "face" => "用户轻轻戳了戳你的脸",
        "belly" => "用户戳了戳你的肚子",
        "hand" => "用户和你握了握手",
        "foot" => "用户碰了碰你的脚，有点痒",
        "core" => "用户轻轻按了按你胸口的小光核",
        _ => "用户碰了碰你",
    };
    let intensity = if gesture == "long_press" || gesture == "stroke" {
        "持续地"
    } else {
        ""
    };
    format!("（系统提示：{action}{intensity}。请以安安的口吻，用一句自然、简短、可爱的话回应这次互动。）")
}

pub async fn gateway_status(state: &AppState) -> crate::types::GatewayStatusPayload {
    state.supervisor.current_phase().await
}

pub async fn ensure_gateway(app: &AppHandle, state: &AppState) -> Result<(), AppError> {
    state.supervisor.ensure_running(app).await
}
