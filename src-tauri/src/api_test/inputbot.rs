use inputbot::{KeySequence, KeybdKey::*, MouseButton::*};
use std::{thread::sleep, time::Duration};

pub fn Num1Input() {
    KeySequence("1").send()
}
