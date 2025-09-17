use std::{borrow::Borrow, fmt::Debug};

use windows::Win32::Foundation::CHAR;

static HEX_TABLE: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
];

pub(crate) fn to_hex(data: impl AsRef<[u8]>) -> Vec<String> {
    let data = data.as_ref();
    let len = data.len();
    let mut res = Vec::new();

    for i in 0..len {
        res.push(
            HEX_TABLE[usize::from(data[i] >> 4)].to_string()
                + &HEX_TABLE[usize::from(data[i] & 0x0F)].to_string(),
        );
    }
    res
}

pub(crate) fn to_ip(data: impl AsRef<[CHAR]>) -> Vec<String> {
    let data = data.as_ref();
    let len = data.len();
    let mut res = Vec::new();

    for i in 0..len {
        res.push(format!("{:?}", data[i].0));
    }
    res
}

pub(crate) fn u32_to_ipv4(data: u32) -> Vec<String> {
    let mut res = Vec::new();
    res.push(format!("{:?}", (data << 24) >> 24));
    res.push(format!("{:?}", (data << 16) >> 24));
    res.push(format!("{:?}", (data << 8) >> 24));
    res.push(format!("{:?}", data >> 24));
    res
}

pub(crate) fn ipv4_to_u32(ipv4: String) -> u32 {
    let ipPartStr: Vec<&str> = ipv4.split(".").collect();
    let mut ip = 0u32;
    for i in 0..ipPartStr.len() {
        let num: u32 = ipPartStr[i].parse().unwrap();
        ip = ip | (num << i * 8);
    }
    ip
}
