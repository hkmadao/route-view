use std::{thread::sleep, time::Duration};

use mouse_rs::{types::keys::Keys, Mouse};
use serde::{Deserialize, Serialize};
use xcap::Monitor;

use crate::auto_flow::key_queue::KeyQueue;

const TEMP: &str = r#"[{
    "needScreenshot": true,//需要截图
    "needOcr": true,//需要ocr识别
    "ocrContent": "开始游戏",//ocr识别内容
    "needAi": true,//需要上传截图
    "inputFlows": [
        {
            "position":{
                "isStatic": true,//是否使用动态坐标
                "xKey": "startX",//x坐标的属性名称
                "yKey": "startY",//y坐标的属性名称
                "x": 1,//x坐标
                "y": 2,//y坐标
            },
            "needClick": true,
            "clickGap": 1,//点击间隔
            "clickCount": 1,//点击次数
            "clickType": "Left",//左键、右键、中键
            "needInput":true,
            "inputGap": 10,//点击间隔
            "inputCount": 1,//点击次数
            "content": [
                "H",
                "E",
                "L",
                "L",
                "O"
            ]
        }
    ]
}]"#;

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
struct ScreenshotFlow {
    #[serde(rename = "needScreenshot")]
    pub need_screenshot: bool,
    #[serde(rename = "needOcr")]
    pub need_ocr: bool,
    #[serde(rename = "ocrContent")]
    pub ocr_content: String,
    #[serde(rename = "needAi")]
    pub need_ai: bool,
    #[serde(rename = "inputFlows")]
    pub input_flows: Vec<InputFlow>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
struct InputFlow {
    position: Position,
    #[serde(rename = "needClick")]
    need_click: bool,
    #[serde(rename = "clickGap")]
    click_gap: i32,
    #[serde(rename = "clickCount")]
    click_count: i32,
    #[serde(rename = "clickType")]
    click_type: String,
    #[serde(rename = "needInput")]
    need_input: bool,
    #[serde(rename = "inputGap")]
    input_gap: i32,
    #[serde(rename = "inputCount")]
    input_count: i32,
    content: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
struct Position {
    #[serde(rename = "isStatic")]
    is_static: bool,
    #[serde(rename = "xKey")]
    x_key: String,
    #[serde(rename = "yKey")]
    y_key: String,
    x: i32,
    y: i32,
}

async fn main() {
    let mouse = Mouse::new();
    let flows: Vec<ScreenshotFlow> = serde_json::from_str(TEMP).unwrap();
    println!("{:?}", flows);
    for flow in flows {
        println!("{:?}", &flow);
        if flow.need_screenshot {
            println!("截图");
            let monitors = Monitor::all().unwrap();
            for monitor in monitors {
                let image = monitor.capture_image().unwrap();
                println!("{:?}", monitor);
            }
            if flow.need_ocr {
                println!("ocr识别");
            }
        }
        let input_flows = flow.input_flows.clone();
        for input_flow in input_flows {
            println!("{:?}", input_flow);
            if input_flow.need_click {
                println!("点击");
                let pos = &input_flow.position;
                if input_flow.position.is_static {
                    println!("静态坐标");
                    mouse.move_to(pos.x, pos.y).expect("Unable to move mouse");
                } else {
                    println!("动态坐标");
                }
            }
            if input_flow.need_click {
                mouse.press(&Keys::RIGHT).expect("Unable to press button");
            }
            if input_flow.need_input {
                println!("输入");
                for _ in 0..input_flow.input_count {
                    for key_queue_str in input_flow.content.clone() {
                        KeyQueue(key_queue_str.to_string()).send();
                        sleep(Duration::from_millis(input_flow.input_gap as u64));
                    }
                }
            }
        }
    }
}
