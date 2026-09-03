mod chip8;
mod constants;
mod instructions;
mod platform;

use chip8::Chip8;
use platform::Platform;
use std::{env, thread, time::Duration};

fn main() {
    let rom = env::args()
        .nth(1)
        .expect("usage: cargo run -- <path-to-rom>");
    let mut chip8 = Chip8::new();
    chip8.load_rom(&rom).expect("Could not load ROM");

    let mut platform = Platform::new(20);
    loop {
        if !platform.handle_events(&mut chip8.keypad) {
            break;
        }

        chip8.cycle();
        platform.draw(&chip8.video);
        thread::sleep(Duration::from_millis(2));
    }
}
