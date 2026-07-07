use crate::chip8::Chip8;
use crate::constants::{FONTSET_START_ADDRESS, VIDEO_HEIGHT, VIDEO_WIDTH};
use rand::RngExt;

#[allow(dead_code)]
impl Chip8 {
    /// 00E0 - CLS: clear the display by turning every pixel off.
    pub(crate) fn op_00e0(&mut self) {
        self.video.fill(0);
    }

    /// 00EE - RET: return from a subroutine by popping the saved address into PC.
    pub(crate) fn op_00ee(&mut self) {
        self.sp -= 1;
        self.pc = self.stack[self.sp as usize];
    }

    /// 1nnn - JP addr: jump to address nnn.
    pub(crate) fn op_1nnn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.pc = address;
    }

    /// 2nnn - CALL addr: call subroutine at nnn and save the return address on the stack.
    pub(crate) fn op_2nnn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.stack[self.sp as usize] = self.pc;
        self.sp += 1;
        self.pc = address;
    }

    /// 3xkk - SE Vx, byte: skip the next instruction when Vx equals kk.
    pub(crate) fn op_3xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte = (self.opcode & 0x00FF) as u8;

        if self.registers[vx] == byte {
            self.pc += 2;
        }
    }

    /// 4xkk - SNE Vx, byte: skip the next instruction when Vx does not equal kk.
    pub(crate) fn op_4xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte = (self.opcode & 0x00FF) as u8;

        if self.registers[vx] != byte {
            self.pc += 2;
        }
    }

    /// 5xy0 - SE Vx, Vy: skip the next instruction when Vx equals Vy.
    pub(crate) fn op_5xy0(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        if self.registers[vx] == self.registers[vy] {
            self.pc += 2;
        }
    }

    /// 6xkk - LD Vx, byte: load kk into Vx.
    pub(crate) fn op_6xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte = (self.opcode & 0x00FF) as u8;

        self.registers[vx] = byte;
    }

    /// 7xkk - ADD Vx, byte: add kk to Vx, wrapping to 8 bits and leaving VF unchanged.
    pub(crate) fn op_7xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte = (self.opcode & 0x00FF) as u8;

        self.registers[vx] = self.registers[vx].wrapping_add(byte);
    }

    /// 8xy0 - LD Vx, Vy: copy Vy into Vx.
    pub(crate) fn op_8xy0(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        self.registers[vx] = self.registers[vy];
    }

    /// 8xy1 - OR Vx, Vy: store bitwise OR of Vx and Vy in Vx.
    pub(crate) fn op_8xy1(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        self.registers[vx] |= self.registers[vy];
    }

    /// 8xy2 - AND Vx, Vy: store bitwise AND of Vx and Vy in Vx.
    pub(crate) fn op_8xy2(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        self.registers[vx] &= self.registers[vy];
    }

    /// 8xy3 - XOR Vx, Vy: store bitwise XOR of Vx and Vy in Vx.
    pub(crate) fn op_8xy3(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        self.registers[vx] ^= self.registers[vy];
    }

    /// 8xy4 - ADD Vx, Vy: add Vy to Vx and set VF to 1 when the sum carries past 255.
    pub(crate) fn op_8xy4(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;
        let (result, carry) = self.registers[vx].overflowing_add(self.registers[vy]);

        self.registers[0xF] = u8::from(carry);
        self.registers[vx] = result;
    }

    /// 8xy5 - SUB Vx, Vy: subtract Vy from Vx and set VF to 1 when no borrow occurs.
    pub(crate) fn op_8xy5(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;
        let (result, borrow) = self.registers[vx].overflowing_sub(self.registers[vy]);

        self.registers[0xF] = u8::from(!borrow);
        self.registers[vx] = result;
    }

    /// 8xy6 - SHR Vx: shift Vx right once, storing the original least-significant bit in VF.
    pub(crate) fn op_8xy6(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.registers[0xF] = self.registers[vx] & 0x1;
        self.registers[vx] >>= 1;
    }

    /// 8xy7 - SUBN Vx, Vy: set Vx to Vy - Vx and set VF to 1 when no borrow occurs.
    pub(crate) fn op_8xy7(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;
        let (result, borrow) = self.registers[vy].overflowing_sub(self.registers[vx]);

        self.registers[0xF] = u8::from(!borrow);
        self.registers[vx] = result;
    }

    /// 8xyE - SHL Vx: shift Vx left once, storing the original most-significant bit in VF.
    pub(crate) fn op_8xye(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.registers[0xF] = (self.registers[vx] & 0x80) >> 7;
        self.registers[vx] <<= 1;
    }

    /// 9xy0 - SNE Vx, Vy: skip the next instruction when Vx does not equal Vy.
    pub(crate) fn op_9xy0(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;

        if self.registers[vx] != self.registers[vy] {
            self.pc += 2;
        }
    }

    /// Annn - LD I, addr: load address nnn into the index register I.
    pub(crate) fn op_annn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.index = address;
    }

    /// Bnnn - JP V0, addr: jump to address nnn plus the value in V0.
    pub(crate) fn op_bnnn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.pc = address + u16::from(self.registers[0]);
    }

    /// Cxkk - RND Vx, byte: store a random byte AND kk in Vx.
    pub(crate) fn op_cxkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let byte = (self.opcode & 0x00FF) as u8;
        let mut rng = rand::rng();

        self.registers[vx] = rng.random_range(0..=u8::MAX) & byte;
    }

    /// Dxyn - DRW Vx, Vy, nibble: draw n sprite bytes at (Vx, Vy), XOR pixels, and set VF on collision.
    pub(crate) fn op_dxyn(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;
        let height = (self.opcode & 0x000F) as usize;
        let x_pos = self.registers[vx] as usize % VIDEO_WIDTH;
        let y_pos = self.registers[vy] as usize % VIDEO_HEIGHT;

        self.registers[0xF] = 0;

        for row in 0..height {
            let sprite_byte = self.memory[self.index as usize + row];

            for col in 0..8 {
                let sprite_pixel = sprite_byte & (0x80 >> col);

                if sprite_pixel != 0 {
                    let screen_x = (x_pos + col) % VIDEO_WIDTH;
                    let screen_y = (y_pos + row) % VIDEO_HEIGHT;
                    let screen_pixel = &mut self.video[screen_y * VIDEO_WIDTH + screen_x];

                    if *screen_pixel == 0xFFFFFFFF {
                        self.registers[0xF] = 1;
                    }

                    *screen_pixel ^= 0xFFFFFFFF;
                }
            }
        }
    }

    /// Ex9E - SKP Vx: skip the next instruction when the key stored in Vx is pressed.
    pub(crate) fn op_ex9e(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let key = self.registers[vx] as usize;

        if key < self.keypad.len() && self.keypad[key] != 0 {
            self.pc += 2;
        }
    }

    /// ExA1 - SKNP Vx: skip the next instruction when the key stored in Vx is not pressed.
    pub(crate) fn op_exa1(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let key = self.registers[vx] as usize;

        if key >= self.keypad.len() || self.keypad[key] == 0 {
            self.pc += 2;
        }
    }

    /// Fx07 - LD Vx, DT: copy the delay timer value into Vx.
    pub(crate) fn op_fx07(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.registers[vx] = self.delay_timer;
    }

    /// Fx0A - LD Vx, K: wait for a key press and store that key index in Vx.
    pub(crate) fn op_fx0a(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let Some(key) = self.keypad.iter().position(|&pressed| pressed != 0) else {
            self.pc -= 2;
            return;
        };

        self.registers[vx] = key as u8;
    }

    /// Fx15 - LD DT, Vx: copy Vx into the delay timer.
    pub(crate) fn op_fx15(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.delay_timer = self.registers[vx];
    }

    /// Fx18 - LD ST, Vx: copy Vx into the sound timer.
    pub(crate) fn op_fx18(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.sound_timer = self.registers[vx];
    }

    /// Fx1E - ADD I, Vx: add Vx to the index register I.
    pub(crate) fn op_fx1e(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        self.index += u16::from(self.registers[vx]);
    }

    /// Fx29 - LD F, Vx: set I to the start of the 5-byte font sprite for digit Vx.
    pub(crate) fn op_fx29(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let digit = self.registers[vx] as u16;

        self.index = FONTSET_START_ADDRESS as u16 + (5 * digit);
    }

    /// Fx33 - LD B, Vx: store hundreds, tens, and ones digits of Vx at I, I+1, and I+2.
    pub(crate) fn op_fx33(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let value = self.registers[vx];
        let index = self.index as usize;

        self.memory[index] = value / 100;
        self.memory[index + 1] = (value / 10) % 10;
        self.memory[index + 2] = value % 10;
    }

    /// Fx55 - LD [I], Vx: store registers V0 through Vx into memory starting at I.
    pub(crate) fn op_fx55(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let index = self.index as usize;

        for register in 0..=vx {
            self.memory[index + register] = self.registers[register];
        }
    }

    /// Fx65 - LD Vx, [I]: load registers V0 through Vx from memory starting at I.
    pub(crate) fn op_fx65(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let index = self.index as usize;

        for register in 0..=vx {
            self.registers[register] = self.memory[index + register];
        }
    }
}
