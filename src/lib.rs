/// LC-3 Virtual Machine implementation in Rust
///
/// This library provides a complete implementation of the LC-3 educational
/// virtual machine, showcasing key Rust concepts:
/// - Type safety with enums and pattern matching
/// - Memory safety and borrowing
/// - Error handling with Result types
/// - Low-level bit manipulation
///
/// # Example
///
/// ```ignore
/// use lc3_vm_rust::VM;
///
/// let mut vm = VM::new();
/// let program = vec![
///     0x1004, // ADD R0, R0, #4
///     0xF025, // TRAP HALT
/// ];
///
/// vm.load_program(&program).unwrap();
/// vm.run().unwrap();
/// ```

pub mod error;
pub mod instruction;
pub mod memory;
pub mod register;
pub mod vm;

pub use error::{LC3Error, LC3Result};
pub use instruction::Opcode;
pub use register::{ConditionFlag, Register};
pub use vm::VM;
