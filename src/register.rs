use crate::error::{LC3Error, LC3Result};

/// LC-3 Registers - Demonstrates Rust's use of enums for type-safe register access
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Register {
    /// General purpose registers R0-R7
    R0, R1, R2, R3, R4, R5, R6, R7,
    /// Program counter - holds the address of the next instruction to execute
    PC,
    /// Condition flags register - holds the result of the last operation (POS, ZRO, NEG)
    COND,
}

impl Register {
    /// Convert from register number (0-9) to Register enum
    /// This demonstrates error handling at system boundaries
    pub fn from_number(num: u16) -> LC3Result<Self> {
        match num {
            0 => Ok(Register::R0),
            1 => Ok(Register::R1),
            2 => Ok(Register::R2),
            3 => Ok(Register::R3),
            4 => Ok(Register::R4),
            5 => Ok(Register::R5),
            6 => Ok(Register::R6),
            7 => Ok(Register::R7),
            8 => Ok(Register::PC),
            9 => Ok(Register::COND),
            _ => Err(LC3Error::InvalidRegister(num)),
        }
    }
}

/// Condition flags - indicate the result of the last operation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionFlag {
    /// Positive: result > 0
    POS = 1 << 0,
    /// Zero: result == 0
    ZRO = 1 << 1,
    /// Negative: result < 0
    NEG = 1 << 2,
}

impl ConditionFlag {
    /// Get the bit representation of the condition flag
    pub fn bit_value(self) -> u16 {
        self as u16
    }
}

/// RegisterFile holds all 10 registers (R0-R7, PC, COND)
/// This demonstrates Rust's type safety and ownership through struct composition
#[derive(Debug)]
pub struct RegisterFile {
    registers: [u16; 10],
}

impl RegisterFile {
    /// Create a new RegisterFile with all registers initialized to 0
    /// PC starts at 0x3000 (standard LC-3 entry point)
    pub fn new() -> Self {
        let mut rf = RegisterFile {
            registers: [0u16; 10],
        };
        rf.registers[8] = 0x3000; // PC = 0x3000
        rf
    }

    /// Read a register value
    /// This demonstrates borrowing (immutable reference)
    pub fn read(&self, reg: Register) -> u16 {
        self.registers[reg as usize]
    }

    /// Write to a register
    /// This demonstrates borrowing (mutable reference) and bounds checking
    pub fn write(&mut self, reg: Register, value: u16) {
        self.registers[reg as usize] = value;
    }

    /// Update condition flags based on a register value
    /// Showcases pattern matching and bit operations
    pub fn update_flags(&mut self, reg: Register) {
        let value = self.read(reg);

        // Clear all condition flags
        self.registers[9] = 0;

        // Set appropriate flag based on value
        if value == 0 {
            self.registers[9] = ConditionFlag::ZRO.bit_value();
        } else if value >> 15 == 1 {
            // Check sign bit for negative
            self.registers[9] = ConditionFlag::NEG.bit_value();
        } else {
            self.registers[9] = ConditionFlag::POS.bit_value();
        }
    }

    /// Check if a condition flag is set
    pub fn is_flag_set(&self, flag: ConditionFlag) -> bool {
        (self.read(Register::COND) & flag.bit_value()) != 0
    }
}

impl Default for RegisterFile {
    fn default() -> Self {
        Self::new()
    }
}
