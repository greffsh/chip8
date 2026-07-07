use crate::constants::{FONTSET, FONTSET_SIZE, FONTSET_START_ADDRESS, START_ADDRESS, VIDEO_SIZE};
use std::fs;
use std::io;

#[allow(dead_code)]
pub(crate) struct Chip8 {
    pub(crate) registers: [u8; 16],
    pub(crate) memory: [u8; 4096],
    pub(crate) index: u16,
    pub(crate) pc: u16,
    pub(crate) stack: [u16; 16],
    pub(crate) sp: u8,
    pub(crate) delay_timer: u8,
    pub(crate) sound_timer: u8,
    pub(crate) keypad: [u8; 16],
    pub(crate) video: [u32; VIDEO_SIZE],
    pub(crate) opcode: u16,
}

impl Chip8 {
    pub(crate) fn new() -> Self {
        let mut memory = [0; 4096];
        let font_end = FONTSET_START_ADDRESS + FONTSET_SIZE;
        memory[FONTSET_START_ADDRESS..font_end].copy_from_slice(&FONTSET);

        Self {
            registers: [0; 16],
            memory,
            index: 0,
            pc: START_ADDRESS as u16,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            keypad: [0; 16],
            video: [0; VIDEO_SIZE],
            opcode: 0,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn load_rom(&mut self, filename: &str) -> io::Result<()> {
        let bytes = fs::read(filename)?;
        let available_bytes = self.memory.len() - START_ADDRESS;

        if bytes.len() > available_bytes {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "ROM file too large",
            ));
        }

        let rom_end = START_ADDRESS + bytes.len();
        self.memory[START_ADDRESS..rom_end].copy_from_slice(&bytes);

        Ok(())
    }
}
