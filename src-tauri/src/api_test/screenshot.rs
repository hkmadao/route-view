use base64::encode;
use fs_extra::dir;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Read;
use std::{fs::File, time::Instant};
use xcap::Window;

#[derive(Serialize, Deserialize, Debug)]
struct QwenRequest {
    model: String,
    messages: Vec<QwenMessage>,
    response_format: QwenResponseFormat,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponseFormat {
    #[serde(rename = "type")]
    type_: String,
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

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponse {
    choices: Vec<QwenResponseChoice>,
    usage: QwenResponseUsage,
    object: String,
    created: i32,
    system_fingerprint: Option<String>,
    model: String,
    id: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponseChoice {
    message: QwenResponseMessage,
    finish_reason: String,
    index: i32,
    logprobs: Option<QwenResponseLogprobs>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponseUsage {
    prompt_tokens: i32,
    completion_tokens: i32,
    total_tokens: i32,
    completion_tokens_details: Option<QwenCompletionTokensDetails>,
    prompt_tokens_details: Option<QwenPromptTokensDetails>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenCompletionTokensDetails {
    text_tokens: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenPromptTokensDetails {
    image_tokens: Option<i32>,
    text_tokens: Option<i32>,
    cached_tokens: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponseMessage {
    role: String,
    content: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct QwenResponseLogprobs {}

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

        if "Steam" != window.title().unwrap() {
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
                                image_url: Some(QwenImageUrl {
                                    url: image_base64.clone(),
                                }),
                            },
                            QwenContent {
                                type_: "text".to_string(),
                                image_url: None,
                                text: Some(r#"帮我找到图中“开始游戏”按钮在图片中的开始坐标和结束坐标，按如下JSON格式输出：{"success":bool,"result":["start":{"x":0,"y":0},"end":{"x":0,"y":0}]}"#.to_string()),
                            },
                        ],
                    }],
                    response_format: QwenResponseFormat {
                        type_: "json_object".to_string()
                    },
                };
                let client = reqwest::Client::new();
                let res = client
                    .post("https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions")
                    .header("Content-Type", "application/json")
                    .header(
                        "Authorization",
                        "Bearer 1234567890",
                    )
                    .body(serde_json::to_string(&qwen_request).unwrap())
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;

                let text = res.text().await.map_err(|e| e.to_string())?;
                println!("res11: {}", &text);

                let response =
                    serde_json::from_str::<QwenResponse>(&text).map_err(|e| e.to_string())?;
                println!("response:{:?}", response);

                let res_msg = response.choices[0].message.content.clone();
                println!("res_msg:{}", res_msg);

                let msg_json =
                    serde_json::from_str::<Value>(&res_msg).map_err(|e| e.to_string())?;
                let success = msg_json["success"].as_bool().ok_or("Invalid JSON")?;
                if success {
                    let result = msg_json["result"].as_array().ok_or("Invalid JSON")?;
                    let start = result[0]["start"].as_object().ok_or("Invalid JSON")?;
                    let end = result[0]["end"].as_object().ok_or("Invalid JSON")?;
                    let start_x = start["x"].as_i64().ok_or("Invalid JSON")?;
                    let start_y = start["y"].as_i64().ok_or("Invalid JSON")?;
                    let end_x = end["x"].as_i64().ok_or("Invalid JSON")?;
                    let end_y = end["y"].as_i64().ok_or("Invalid JSON")?;
                    println!("start: ({}, {}), end: ({}, {})", start_x, start_y, end_x, end_y)
                } else {
                    println!("未找到坐标")
                }

                return Ok(image_base64);
            }
            Err(e) => {
                eprintln!("Error loading image: {}", e);
            }
        }
    }

    Err("No matching window found".to_string())
}
