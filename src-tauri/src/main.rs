#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod network;
mod route;
mod util;
mod api_test {
    pub mod inputbot;
    pub mod mouse;
    pub mod screenshot;
}

use network::{fetch_network, NetWork};

use route::{
    delete_route, fetch_ip_manual_forward_table, fetch_ip_manual_forward_table2, insert_route,
    IpStaticForwardTable,
};
use std::process::Command;

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    return format!("Hello, {}! You've been greeted from Rust!", name);
}

#[tauri::command]
fn call_window_api() {
    api_test::inputbot::Num1Input();
    api_test::mouse::mouseMove();
}

#[tauri::command]
fn call_screen_shot() -> Vec<u8> {
    if let Some(bytes) = api_test::screenshot::screenshot() {
        return bytes;
    } else {
        return vec![];
    }
}

#[tauri::command]
async fn call_screen_shot_base64() -> Result<String, String> {
    return api_test::screenshot::screenshot2base64().await;
    // 模拟异步操作，例如网络请求
    // let data = reqwest::get("https://api.example.com/data").await.map_err(|e| e.to_string())?;
    // let body = data.text().await.map_err(|e| e.to_string())?;
    // Ok(body)
}

#[tauri::command]
fn get_network() -> Vec<NetWork> {
    let nework = fetch_network();
    nework
}

#[tauri::command]
fn get_route() -> Vec<IpStaticForwardTable> {
    let route = fetch_ip_manual_forward_table();
    route
}

#[tauri::command]
fn remove_route(deleteAll: bool, dest: String) -> bool {
    delete_route(deleteAll, dest)
}

#[tauri::command]
fn add_route(addTable: IpStaticForwardTable) -> bool {
    insert_route(addTable)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            call_window_api,
            call_screen_shot,
            call_screen_shot_base64,
            get_route,
            get_network,
            remove_route,
            add_route,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn run_cmd_test() {
    let output = Command::new("cmd") // CMD命令的路径或名称
        .arg("/C") // /c参数表示要运行的命令后跟随的字符串作为单个命令
        .arg("route print") // 这里以"dir"命令为例，可根据需求更改为其他命令
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        println!("Output:\n{:?}", String::from_utf8_lossy(&output.stdout));
    } else {
        eprintln!("Error executing command.");
    }
}
