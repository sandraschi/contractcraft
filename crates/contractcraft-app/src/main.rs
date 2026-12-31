#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `contractcraft-app`: Standalone binary entrypoint.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn main() -> std::process::ExitCode {
    craft_biz_ui::app::main_with(
        contractcraft_app::default_db(),
        contractcraft_app::open,
        "contract_demo_seed",
    )
}
