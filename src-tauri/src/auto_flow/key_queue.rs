use std::{thread::sleep, time::Duration};

use inputbot::KeybdKey;

pub struct KeyQueue(pub String);

impl KeyQueue {
    pub fn send(&self) {
        if self.0.len() == 0 {
            return;
        }
        let keys = self.0.split("+").collect::<Vec<_>>();
        let key_queues = keys
            .iter()
            .map(|key| get_key_by_str(key).unwrap())
            .collect::<Vec<_>>();
        key_queues.iter().for_each(|key| key.press());
        sleep(Duration::from_millis(20));
        key_queues.iter().for_each(|key| key.release());
    }
}

pub fn get_key_by_str(c: &str) -> Option<KeybdKey> {
    match c {
        // "fn" => Some(KeybdKey::FnKey),
        // "l_win" => Some(KeybdKey::LWinKey),
        // "r_win" => Some(KeybdKey::RWinKey),
        "l_ctrl" => Some(KeybdKey::LControlKey),
        "l_shift" => Some(KeybdKey::LShiftKey),
        "l_alt" => Some(KeybdKey::LAltKey),
        "r_ctrl" => Some(KeybdKey::RControlKey),
        "r_shift" => Some(KeybdKey::RShiftKey),
        "r_alt" => Some(KeybdKey::RAltKey),
        "enter" => Some(KeybdKey::EnterKey),
        "esc" => Some(KeybdKey::EscapeKey),
        "backspace" => Some(KeybdKey::BackspaceKey),
        "tab" => Some(KeybdKey::TabKey),
        "space" => Some(KeybdKey::SpaceKey),
        "delete" => Some(KeybdKey::DeleteKey),
        // "prt_sc" => Some(KeybdKey::ScrollLockKey),
        "num_lock" => Some(KeybdKey::NumLockKey),
        "scroll_lock" => Some(KeybdKey::ScrollLockKey),
        // "pause" => Some(KeybdKey::PauseKey),
        "insert" => Some(KeybdKey::InsertKey),
        "home" => Some(KeybdKey::HomeKey),
        "end" => Some(KeybdKey::EndKey),
        "page_up" => Some(KeybdKey::PageUpKey),
        "page_down" => Some(KeybdKey::PageDownKey),
        "left" => Some(KeybdKey::LeftKey),
        "right" => Some(KeybdKey::RightKey),
        "up" => Some(KeybdKey::UpKey),
        "down" => Some(KeybdKey::DownKey),
        "f1" => Some(KeybdKey::F1Key),
        "f2" => Some(KeybdKey::F2Key),
        "f3" => Some(KeybdKey::F3Key),
        "f4" => Some(KeybdKey::F4Key),
        "f5" => Some(KeybdKey::F5Key),
        "f6" => Some(KeybdKey::F6Key),
        "f7" => Some(KeybdKey::F7Key),
        "f8" => Some(KeybdKey::F8Key),
        "f9" => Some(KeybdKey::F9Key),
        "f10" => Some(KeybdKey::F10Key),
        "f11" => Some(KeybdKey::F11Key),
        "f12" => Some(KeybdKey::F12Key),
        "a" => Some(KeybdKey::AKey),
        "b" => Some(KeybdKey::BKey),
        "c" => Some(KeybdKey::CKey),
        "d" => Some(KeybdKey::DKey),
        "e" => Some(KeybdKey::EKey),
        "f" => Some(KeybdKey::FKey),
        "g" => Some(KeybdKey::GKey),
        "h" => Some(KeybdKey::HKey),
        "i" => Some(KeybdKey::IKey),
        "j" => Some(KeybdKey::JKey),
        "k" => Some(KeybdKey::KKey),
        "l" => Some(KeybdKey::LKey),
        "m" => Some(KeybdKey::MKey),
        "n" => Some(KeybdKey::NKey),
        "o" => Some(KeybdKey::OKey),
        "p" => Some(KeybdKey::PKey),
        "q" => Some(KeybdKey::QKey),
        "r" => Some(KeybdKey::RKey),
        "s" => Some(KeybdKey::SKey),
        "t" => Some(KeybdKey::TKey),
        "u" => Some(KeybdKey::UKey),
        "v" => Some(KeybdKey::VKey),
        "w" => Some(KeybdKey::WKey),
        "x" => Some(KeybdKey::XKey),
        "y" => Some(KeybdKey::YKey),
        "z" => Some(KeybdKey::ZKey),
        "0" => Some(KeybdKey::Numrow0Key),
        "1" => Some(KeybdKey::Numrow1Key),
        "2" => Some(KeybdKey::Numrow2Key),
        "3" => Some(KeybdKey::Numrow3Key),
        "4" => Some(KeybdKey::Numrow4Key),
        "5" => Some(KeybdKey::Numrow5Key),
        "6" => Some(KeybdKey::Numrow6Key),
        "7" => Some(KeybdKey::Numrow7Key),
        "8" => Some(KeybdKey::Numrow8Key),
        "9" => Some(KeybdKey::Numrow9Key),
        "`" => Some(KeybdKey::BackquoteKey),
        "/" => Some(KeybdKey::SlashKey),
        "," => Some(KeybdKey::CommaKey),
        "." => Some(KeybdKey::PeriodKey),
        "-" => Some(KeybdKey::MinusKey),
        ";" => Some(KeybdKey::SemicolonKey),
        "[" => Some(KeybdKey::LBracketKey),
        "]" => Some(KeybdKey::RBracketKey),
        "=" => Some(KeybdKey::EqualKey),
        "\\" => Some(KeybdKey::BackslashKey),
        "\"" => Some(KeybdKey::QuoteKey),
        _ => None,
    }
}
