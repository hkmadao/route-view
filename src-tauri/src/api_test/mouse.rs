use mouse_rs::{Mouse, types::keys::Keys};

pub fn mouseMove() {
    let mouse = Mouse::new();
    mouse.move_to(500, 500).expect("Unable to move mouse");
    mouse.press(&Keys::RIGHT).expect("Unable to press button");
    mouse
        .release(&Keys::RIGHT)
        .expect("Unable to release button");
}
