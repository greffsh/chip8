use crate::constants::{FONTSET, FONTSET_SIZE, FONTSET_START_ADDRESS, START_ADDRESS, VIDEO_SIZE};
use std::fs;
use std::io;

type Chip8Func = fn(&mut Chip8);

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
    table: [Chip8Func; 16],
    table0: [Chip8Func; 15],
    table8: [Chip8Func; 15],
    table_e: [Chip8Func; 15],
    table_f: [Chip8Func; 0x66],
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
            table: Self::build_table(),
            table0: Self::build_table0(),
            table8: Self::build_table8(),
            table_e: Self::build_table_e(),
            table_f: Self::build_table_f(),
        }
    }

    pub(crate) fn cycle(&mut self) {
        let pc = self.pc as usize;
        self.opcode = (u16::from(self.memory[pc]) << 8) | u16::from(self.memory[pc + 1]);
        self.pc += 2;
        self.execute_opcode();

        if self.delay_timer > 0 {
            self.delay_timer = self.delay_timer - 1;
        }

        if self.sound_timer > 0 {
            self.sound_timer = self.sound_timer - 1;
        }
    }

    fn build_table() -> [Chip8Func; 16] {
        [
            Self::table_0,
            Self::op_1nnn,
            Self::op_2nnn,
            Self::op_3xkk,
            Self::op_4xkk,
            Self::op_5xy0,
            Self::op_6xkk,
            Self::op_7xkk,
            Self::table_8,
            Self::op_9xy0,
            Self::op_annn,
            Self::op_bnnn,
            Self::op_cxkk,
            Self::op_dxyn,
            Self::table_e,
            Self::table_f,
        ]
    }

    fn build_table0() -> [Chip8Func; 15] {
        let mut table = [Self::op_null as Chip8Func; 15];
        table[0x0] = Self::op_00e0;
        table[0xE] = Self::op_00ee;
        table
    }

    fn build_table8() -> [Chip8Func; 15] {
        let mut table = [Self::op_null as Chip8Func; 15];
        table[0x0] = Self::op_8xy0;
        table[0x1] = Self::op_8xy1;
        table[0x2] = Self::op_8xy2;
        table[0x3] = Self::op_8xy3;
        table[0x4] = Self::op_8xy4;
        table[0x5] = Self::op_8xy5;
        table[0x6] = Self::op_8xy6;
        table[0x7] = Self::op_8xy7;
        table[0xE] = Self::op_8xye;
        table
    }

    fn build_table_e() -> [Chip8Func; 15] {
        let mut table = [Self::op_null as Chip8Func; 15];
        table[0x1] = Self::op_exa1;
        table[0xE] = Self::op_ex9e;
        table
    }

    fn build_table_f() -> [Chip8Func; 0x66] {
        let mut table = [Self::op_null as Chip8Func; 0x66];
        table[0x07] = Self::op_fx07;
        table[0x0A] = Self::op_fx0a;
        table[0x15] = Self::op_fx15;
        table[0x18] = Self::op_fx18;
        table[0x1E] = Self::op_fx1e;
        table[0x29] = Self::op_fx29;
        table[0x33] = Self::op_fx33;
        table[0x55] = Self::op_fx55;
        table[0x65] = Self::op_fx65;
        table
    }

    fn op_null(&mut self) {}

    fn table_0(&mut self) {
        (self.table0[(self.opcode & 0x000F) as usize])(self);
    }

    fn table_8(&mut self) {
        (self.table8[(self.opcode & 0x000F) as usize])(self);
    }

    fn table_e(&mut self) {
        (self.table_e[(self.opcode & 0x000F) as usize])(self);
    }

    fn table_f(&mut self) {
        (self.table_f[(self.opcode & 0x00FF) as usize])(self);
    }

    pub(crate) fn execute_opcode(&mut self) {
        (self.table[((self.opcode >> 12) & 0x000F) as usize])(self);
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
