use crate::error::{LC3Error, LC3Result};
use std::io::{self, Read, Write};

/// Memory-mapped I/O addresses for keyboard input
pub const KEYBOARD_STATUS_REG: u16 = 0xFE00;
pub const KEYBOARD_DATA_REG: u16 = 0xFE02;

/// LC-3 Memory - 65536 16-bit words (128 KB)
/// This demonstrates Rust's memory safety guarantees:
/// - No buffer overflows (bounds checking with Result types)
/// - No uninitialized memory (explicitly initialized array)
/// - No use-after-free (ownership system)
#[derive(Debug)]
pub struct Memory {
    data: [u16; 65536],
}

impl Memory {
    /// Create a new Memory instance with all values initialized to 0
    pub fn new() -> Self {
        Memory {
            data: [0u16; 65536],
        }
    }

    /// Read a 16-bit word from memory
    /// Returns an error if the address is out of bounds (though with array indexing,
    /// 65536 addresses covers the full u16 range, so this always succeeds for valid u16)
    pub fn read(&self, address: u16) -> LC3Result<u16> {
        Ok(self.data[address as usize])
    }

    /// Write a 16-bit word to memory
    /// Demonstrates Result types for potential error conditions
    pub fn write(&mut self, address: u16, value: u16) -> LC3Result<()> {
        // Check for memory-mapped I/O regions
        // In a real implementation, these would trigger actual I/O operations
        match address {
            KEYBOARD_STATUS_REG | KEYBOARD_DATA_REG => {
                // Memory-mapped I/O addresses are read-only on these registers
                if address == KEYBOARD_DATA_REG {
                    // Allow reading from keyboard data register
                }
                // For now, we'll allow writes to these regions (real LC-3 may have restrictions)
            }
            _ => {}
        }

        self.data[address as usize] = value;
        Ok(())
    }

    /// Load a program into memory starting at the specified address
    /// Demonstrates Result types with error propagation via ?
    pub fn load_program(&mut self, address: u16, data: &[u16]) -> LC3Result<()> {
        for (i, &word) in data.iter().enumerate() {
            let addr = address
                .checked_add(i as u16)
                .ok_or(LC3Error::InvalidMemory(address))?;
            self.write(addr, word)?;
        }
        Ok(())
    }

    /// Get a mutable reference to internal data for direct access
    /// This demonstrates controlled access to internal state
    pub fn raw_data(&self) -> &[u16; 65536] {
        &self.data
    }

    /// Get a mutable reference to internal data
    pub fn raw_data_mut(&mut self) -> &mut [u16; 65536] {
        &mut self.data
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper function to read a byte from stdin
/// This demonstrates proper error handling for I/O operations
pub fn read_byte_from_stdin() -> LC3Result<u8> {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    let mut byte = [0u8; 1];
    handle.read_exact(&mut byte)?;
    Ok(byte[0])
}

/// Helper function to write a byte to stdout
pub fn write_byte_to_stdout(byte: u8) -> LC3Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&[byte])?;
    handle.flush()?;
    Ok(())
}
