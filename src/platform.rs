use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::{Color, PixelFormatEnum},
    render::TextureAccess,
    Sdl,
};

use crate::constants::{VIDEO_HEIGHT, VIDEO_WIDTH};

pub struct Platform {
    _sdl: Sdl,
    pub canvas: sdl2::render::WindowCanvas,
    pub event_pump: sdl2::EventPump,
}

impl Platform {
    pub fn new(scale: u32) -> Self {
        let sdl = sdl2::init().expect("Could not initialize SDL");
        let video = sdl.video().expect("Could not initialize SDL video");

        let window = video
            .window("CHIP-8", 64 * scale, 32 * scale)
            .position_centered()
            .build()
            .expect("Could not create window");

        let canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .expect("Could not create canvas");

        let event_pump = sdl.event_pump().expect("Could not create event pump");

        Self {
            _sdl: sdl,
            canvas,
            event_pump,
        }
    }

    pub fn handle_events(&mut self, keypad: &mut [u8; 16]) -> bool {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => return false,
                Event::KeyDown {
                    keycode: Some(keycode),
                    repeat: false,
                    ..
                } => {
                    if let Some(key) = map_key(keycode) {
                        keypad[key] = 1;
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(key) = map_key(keycode) {
                        keypad[key] = 0;
                    }
                }
                _ => {}
            }
        }

        true
    }

    pub fn draw(&mut self, video: &[u32; VIDEO_WIDTH * VIDEO_HEIGHT]) {
        let texture_creator = self.canvas.texture_creator();
        let mut texture = texture_creator
            .create_texture(
                Some(PixelFormatEnum::RGBA8888),
                TextureAccess::Streaming,
                VIDEO_WIDTH as u32,
                VIDEO_HEIGHT as u32,
            )
            .expect("Could not create texture");

        let mut pixels = [0u8; VIDEO_WIDTH * VIDEO_HEIGHT * 4];
        for (index, pixel) in video.iter().enumerate() {
            let color = if *pixel == 0 {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            };
            pixels[index * 4..index * 4 + 4].copy_from_slice(&color);
        }

        texture
            .update(None, &pixels, VIDEO_WIDTH * 4)
            .expect("Could not update texture");

        self.canvas.set_draw_color(Color::BLACK);
        self.canvas.clear();
        self.canvas
            .copy(&texture, None, None)
            .expect("Could not render texture");
        self.canvas.present();
    }
}

fn map_key(keycode: Keycode) -> Option<usize> {
    match keycode {
        Keycode::Num1 => Some(0x1),
        Keycode::Num2 => Some(0x2),
        Keycode::Num3 => Some(0x3),
        Keycode::Num4 => Some(0xC),
        Keycode::Q => Some(0x4),
        Keycode::W => Some(0x5),
        Keycode::E => Some(0x6),
        Keycode::R => Some(0xD),
        Keycode::A => Some(0x7),
        Keycode::S => Some(0x8),
        Keycode::D => Some(0x9),
        Keycode::F => Some(0xE),
        Keycode::Z => Some(0xA),
        Keycode::X => Some(0x0),
        Keycode::C => Some(0xB),
        Keycode::V => Some(0xF),
        _ => None,
    }
}
