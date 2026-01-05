use std::fmt;
use std::error::Error;
use std::io;

/// Custom error types for the LC-3 virtual machine.
/// This demonstrates Rust's error handling capabilities with custom error enums.
#[derive(Debug)]
pub enum LC3Error {
    /// Invalid opcode encountered
    InvalidOpcode(u16),
    /// Invalid register number
    InvalidRegister(u16),
    /// Memory access out of bounds
    InvalidMemory(u16),
    /// I/O error (keyboard, display)
    IOError(io::Error),
    /// Invalid instruction format
    InvalidInstruction(String),
}

impl fmt::Display for LC3Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LC3Error::InvalidOpcode(op) => {
                write!(f, "Invalid opcode: 0x{:04x}", op)
            }
            LC3Error::InvalidRegister(reg) => {
                write!(f, "Invalid register: {}", reg)
            }
            LC3Error::InvalidMemory(addr) => {
                write!(f, "Invalid memory address: 0x{:04x}", addr)
            }
            LC3Error::IOError(e) => {
                write!(f, "I/O error: {}", e)
            }
            LC3Error::InvalidInstruction(msg) => {
                write!(f, "Invalid instruction: {}", msg)
            }
        }
    }
}

impl Error for LC3Error {}

impl From<io::Error> for LC3Error {
    fn from(err: io::Error) -> Self {
        LC3Error::IOError(err)
    }
}

/// Result type alias for LC-3 operations
pub type LC3Result<T> = Result<T, LC3Error>;
