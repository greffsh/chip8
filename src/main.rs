use rand::RngExt;
use std::fs;
use std::io;

const START_ADDRESS: usize = 0x200;
const FONTSET_SIZE: usize = 80;
const FONTSET_START_ADDRESS: usize = 0x50;

const FONTSET: [u8; FONTSET_SIZE] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

struct Chip8 {
    registers: [u8; 16],
    memory: [u8; 4096],
    index: u16,
    pc: u16,
    stack: [u16; 16],
    sp: u8,
    delay_timer: u8,
    sound_timer: u8,
    keypad: [u8; 16],
    video: [u32; 64 * 32],
    opcode: u16,
}

impl Chip8 {
    fn new() -> Self {
        let mut memory = [0; 4096];
        let font_end = FONTSET_START_ADDRESS + FONTSET_SIZE;
        memory[FONTSET_START_ADDRESS..font_end].copy_from_slice(&FONTSET);

        let mut rng = rand::rng();
        let rand_byte = rng.random_range(0..=255);
        println!("{}", rand_byte);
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
            video: [0; 64 * 32],
            opcode: 0,
        }
    }

    fn load_rom(&mut self, filename: &str) -> io::Result<()> {
        match fs::read(filename) {
            Ok(bytes) => {
                let available_bytes = 4096 - START_ADDRESS;
                if bytes.len() > available_bytes {
                    return Err(io::Error::new(
                        io::ErrorKind::StorageFull,
                        "ROM file too large",
                    ));
                }

                self.memory
                    .copy_from_slice(&bytes[START_ADDRESS..START_ADDRESS + bytes.len()]);
            }
            Err(e) => return Err(e),
        }

        Ok(())
    }

    /// Clear the display setting all pixels to zero
    fn OP_00E0(&mut self) {
        self.video.fill(0);
    }

    /// Return from a subroutine
    fn OP_00EE(&mut self) {
        self.sp -= 1;
        self.pc = self.stack[self.sp as usize];
    }

    /// Jump to addr using bitwise AND
    /// opcode: 0001 NNNN NNNN NNNN
    /// mask:   0000 1111 1111 1111
    /// result: 0000 NNNN NNNN NNNN
    fn OP_1nnn(&mut self) {
        let address = self.opcode & 0x0FFF;
        self.pc = address;
    }

    /// Call subroutine at nnn
    fn OP_2nnn(&mut self) {
        let address = self.opcode & 0x0FFF;
        self.stack[self.sp as usize] = self.pc;
        self.sp += 1;
        self.pc = address;
    }

    fn OP_3xkk(&mut self) {
        let vx = (self.opcode & 0x0F00) >> 8;
        let byte = self.opcode & 0x00FF;
        if self.registers[vx as usize] == byte as u8 {
            self.pc += 2;
        }
    }
}

fn main() {
    Chip8::new();
}
