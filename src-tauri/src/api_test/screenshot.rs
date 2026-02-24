use base64::encode;
use fs_extra::dir;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::{fs::File, time::Instant};
use xcap::Window;

#[derive(Serialize, Deserialize, Debug)]
struct QwenRequest {
    model: String,
    messages: Vec<QwenMessage>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenMessage {
    role: String,
    content: Vec<QwenContent>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenContent {
    #[serde(rename = "type")]
    type_: String,
    text: Option<String>,
    image_url: Option<QwenImageUrl>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenImageUrl {
    url: String,
}

fn load_image_to_bytes(path: &str) -> Result<Vec<u8>, String> {
    // 打开文件
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    // 读取文件内容到Vec<u8>
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    Ok(buffer)
}

fn normalized(filename: &str) -> String {
    filename.replace(['|', '\\', ':', '/'], "")
}

pub fn getAllWindows() {
    let windows = Window::all().unwrap();
}

pub fn screenshot() -> Option<Vec<u8>> {
    let start = Instant::now();
    let windows = Window::all().unwrap();

    dir::create_all("target/windows", false).unwrap();

    for window in windows {
        // 最小化的窗口不能截屏
        // if window.is_minimized().unwrap() {
        //     continue;
        // }

        println!(
            "Window: {:?} {:?} {:?}",
            window.title().unwrap(),
            (
                window.x().unwrap(),
                window.y().unwrap(),
                window.width().unwrap(),
                window.height().unwrap()
            ),
            (
                window.is_minimized().unwrap(),
                window.is_maximized().unwrap()
            )
        );

        if "微信" != window.title().unwrap() {
            continue;
        }

        let image = window.capture_image().unwrap();
        println!("运行耗时: {:?}", start.elapsed());
        let data_len = image.len();
        println!("data_len: {}", data_len);

        let mut result = Vec::with_capacity(data_len);
        for data in image.iter() {
            result.push(*data);
        }
        let file_path = format!(
            "target/windows/window-{}-{}.png",
            0,
            normalized(&window.title().unwrap())
        );
        image.save(&file_path).unwrap();
        match load_image_to_bytes(&file_path) {
            Ok(bytes) => {
                // 你可以在这里处理bytes，例如发送到客户端等
                println!("Image loaded successfully!");
                return Some(bytes);
            }
            Err(e) => {
                eprintln!("Error loading image: {}", e);
            }
        }
    }

    None
}

pub async fn screenshot2base64() -> Result<String, String> {
    let start = Instant::now();
    let windows = Window::all().unwrap();

    dir::create_all("target/windows", false).unwrap();

    for window in windows {
        // 最小化的窗口不能截屏
        // if window.is_minimized().unwrap() {
        //     continue;
        // }

        println!(
            "Window: {:?} {:?} {:?}",
            window.title().unwrap(),
            (
                window.x().unwrap(),
                window.y().unwrap(),
                window.width().unwrap(),
                window.height().unwrap()
            ),
            (
                window.is_minimized().unwrap(),
                window.is_maximized().unwrap()
            )
        );

        if "微信" != window.title().unwrap() {
            continue;
        }

        let image = window.capture_image().unwrap();
        println!("运行耗时: {:?}", start.elapsed());
        let data_len = image.len();
        println!("data_len: {}", data_len);

        let mut result = Vec::with_capacity(data_len);
        for data in image.iter() {
            result.push(*data);
        }
        let file_path = format!(
            "target/windows/window-{}-{}.png",
            0,
            normalized(&window.title().unwrap())
        );
        image.save(&file_path).unwrap();
        match load_image_to_bytes(&file_path) {
            Ok(bytes) => {
                // 你可以在这里处理bytes，例如发送到客户端等
                println!("Image loaded successfully!");
                let image_base64 = format!("{}{}", "data:image/png;base64,", encode(&bytes));

                let qwen_request = QwenRequest {
                    model: "qwen3.5-plus".to_string(),
                    messages: vec![QwenMessage {
                        role: "user".to_string(),
                        content: vec![
                            QwenContent {
                                type_: "image_url".to_string(),
                                text: None,
                                image_url: Some(QwenImageUrl { url: image_base64.clone() }),
                            },
                            QwenContent {
                                type_: "text".to_string(),
                                image_url: None,
                                text: Some("图中描绘的是什么景象?".to_string()),
                            },
                        ],
                    }],
                };
                let client = reqwest::Client::new();
                let res = client
                    .post("http://127.0.0.1:8080/api/v1/screenshot")
                    .header("Content-Type", "application/json")
                    .header("Authorization", "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZG1pbiIsImlhdCI6MTY5NjE5NjQxNywiZXhwIjoxNjk2MTk5MTE3fQ.5X5qZY7yX2ZY7yX2ZY7yX2ZY7yX2Z")
                    .body(serde_json::to_string(&qwen_request).unwrap())
                    .send()
                    .await.unwrap();
                return Ok(image_base64);
            }
            Err(e) => {
                eprintln!("Error loading image: {}", e);
            }
        }
    }

    Err("No matching window found".to_string())
}
