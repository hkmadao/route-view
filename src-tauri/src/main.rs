#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod network;
mod route;
mod util;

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
fn remove_route(deleteAll: bool, dest: String) -> String {
    delete_route(deleteAll, dest);
    "hello".to_string()
}

#[tauri::command]
fn add_route(addTable: IpStaticForwardTable) -> String {
    insert_route(addTable);
    "hello".to_string()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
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
