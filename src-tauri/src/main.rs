// 桌面助手可执行入口：发布版隐藏控制台窗口，逻辑委托给 lib
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    windows_helper_lib::run()
}
