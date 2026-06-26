// 权限网关：工具风险分级、确认策略与路径/命令黑名单
mod gateway;

pub use gateway::{ConsentPolicy, SecurityGateway};
