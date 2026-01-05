use crate::error::{LC3Error, LC3Result};
use crate::register::Register;

/// LC-3 Opcodes - 16 different instruction types
/// This demonstrates Rust's powerful enum feature for type-safe instruction representation
/// Using a discriminant value that matches the actual opcode nibble
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    BR = 0x0,    // Branch
    ADD = 0x1,   // Add
    LD = 0x2,    // Load
    ST = 0x3,    // Store
    JSR = 0x4,   // Jump to subroutine
    AND = 0x5,   // Bitwise AND
    LDR = 0x6,   // Load register (indirect)
    STR = 0x7,   // Store register (indirect)
    RTI = 0x8,   // Return from interrupt (unused)
    NOT = 0x9,   // Bitwise NOT
    LDI = 0xA,   // Load indirect
    STI = 0xB,   // Store indirect
    JMP = 0xC,   // Jump
    RES = 0xD,   // Reserved
    LEA = 0xE,   // Load effective address
    TRAP = 0xF,  // Trap (system call)
}

impl Opcode {
    /// Decode an opcode from the upper 4 bits of an instruction
    /// This demonstrates exhaustive pattern matching and error handling
    pub fn from_u16(value: u16) -> LC3Result<Self> {
        let opcode_bits = (value >> 12) & 0xF;
        match opcode_bits {
            0x0 => Ok(Opcode::BR),
            0x1 => Ok(Opcode::ADD),
            0x2 => Ok(Opcode::LD),
            0x3 => Ok(Opcode::ST),
            0x4 => Ok(Opcode::JSR),
            0x5 => Ok(Opcode::AND),
            0x6 => Ok(Opcode::LDR),
            0x7 => Ok(Opcode::STR),
            0x8 => Ok(Opcode::RTI),
            0x9 => Ok(Opcode::NOT),
            0xA => Ok(Opcode::LDI),
            0xB => Ok(Opcode::STI),
            0xC => Ok(Opcode::JMP),
            0xD => Ok(Opcode::RES),
            0xE => Ok(Opcode::LEA),
            0xF => Ok(Opcode::TRAP),
            _ => Err(LC3Error::InvalidOpcode(value)),
        }
    }
}

/// Helper struct to extract fields from instruction
/// Demonstrates low-level bit manipulation in a type-safe way
pub struct InstructionDecoder {
    pub raw: u16,
}

impl InstructionDecoder {
    pub fn new(instr: u16) -> Self {
        InstructionDecoder { raw: instr }
    }

    /// Extract a register at the given bit position (for 3-bit register field)
    /// Demonstrates bit masking and shifting
    pub fn extract_register(&self, position: u8) -> LC3Result<Register> {
        let reg_bits = (self.raw >> position) & 0x7;
        Register::from_number(reg_bits)
    }

    /// Extract destination register (bits 9-11)
    pub fn dr(&self) -> LC3Result<Register> {
        self.extract_register(9)
    }

    /// Extract source register 1 (bits 6-8)
    pub fn sr1(&self) -> LC3Result<Register> {
        self.extract_register(6)
    }

    /// Extract source register 2 (bits 0-2)
    pub fn sr2(&self) -> LC3Result<Register> {
        self.extract_register(0)
    }

    /// Check if immediate mode is used (bit 5)
    pub fn is_immediate_mode(&self) -> bool {
        ((self.raw >> 5) & 0x1) != 0
    }

    /// Extract 5-bit immediate value (bits 0-4) - sign extended to 16 bits
    pub fn imm5(&self) -> i16 {
        let imm = (self.raw & 0x1F) as i16;
        sign_extend(imm, 5)
    }

    /// Extract offset for branch (bits 0-8, 9 bits) - sign extended
    pub fn pc_offset9(&self) -> i16 {
        let offset = (self.raw & 0x1FF) as i16;
        sign_extend(offset, 9)
    }

    /// Extract offset for load/store (bits 0-5, 6 bits) - sign extended
    pub fn pc_offset6(&self) -> i16 {
        let offset = (self.raw & 0x3F) as i16;
        sign_extend(offset, 6)
    }

    /// Extract offset for indirect access (bits 0-5, 6 bits) - sign extended
    pub fn offset6(&self) -> i16 {
        let offset = (self.raw & 0x3F) as i16;
        sign_extend(offset, 6)
    }

    /// Extract trapvector (bits 0-7)
    pub fn trapvector(&self) -> u8 {
        (self.raw & 0xFF) as u8
    }

    /// Extract condition code (bits 9-11)
    pub fn condition_code(&self) -> u16 {
        (self.raw >> 9) & 0x7
    }
}

/// Sign extend a value from a given bit width to 16 bits
/// This is crucial for LC-3 as many instructions use immediate values
/// Demonstrates bit manipulation: detecting sign bit, extending with 1s
#[inline]
pub fn sign_extend(value: i16, bit_count: u8) -> i16 {
    let sign_bit = 1 << (bit_count - 1);
    if (value & sign_bit) != 0 {
        value | !(sign_bit - 1)
    } else {
        value & ((1 << bit_count) - 1)
    }
}

/// Alternative sign extend for unsigned types
#[inline]
pub fn sign_extend_u16(value: u16, bit_count: u8) -> u16 {
    let sign_bit = 1u16 << (bit_count - 1);
    if (value & sign_bit) != 0 {
        value | (0xFFFFu16 << bit_count)
    } else {
        value & ((1u16 << bit_count) - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcode_decoding() {
        // ADD instruction with opcode 0x1
        let instr: u16 = 0x1000;
        assert_eq!(Opcode::from_u16(instr).unwrap(), Opcode::ADD);
    }

    #[test]
    fn test_sign_extend() {
        // Negative 5-bit value: -1 = 0b11111
        assert_eq!(sign_extend(0b11111 as i16, 5), -1);

        // Positive 5-bit value: 15 = 0b01111
        assert_eq!(sign_extend(0b01111 as i16, 5), 15);
    }

    #[test]
    fn test_instruction_decoder() {
        // Construct ADD R2, R3, #5
        // Opcode ADD (0x1), DR=2 (bits 9-11), SR1=3 (bits 6-8), imm=5 (bits 0-4)
        let instr: u16 = 0x1265; // ADD with immediate mode
        let decoder = InstructionDecoder::new(instr);

        assert_eq!(decoder.dr().unwrap(), Register::R2);
        assert_eq!(decoder.sr1().unwrap(), Register::R3);
        assert!(decoder.is_immediate_mode());
        assert_eq!(decoder.imm5(), 5);
    }
}
