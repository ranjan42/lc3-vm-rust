# LC-3 Virtual Machine in Rust

A complete implementation of the LC-3 (Little Computer 3) educational virtual machine in Rust. This project demonstrates key Rust concepts while implementing a fully functional computer emulator.

## What is LC-3?

The LC-3 is a simple but complete educational computer architecture with:

- **Memory**: 65,536 16-bit addressable locations (128 KB)
- **Registers**: 8 general-purpose registers (R0-R7), Program Counter (PC), and Condition Flags (COND)
- **Instructions**: 16 different opcodes covering arithmetic, logic, memory access, and control flow
- **I/O**: TRAP routines for keyboard input and display output

## Key Rust Concepts Demonstrated

### 1. **Enums and Pattern Matching**
- `Register` enum for type-safe register references
- `Opcode` enum for exhaustive instruction handling
- Pattern matching in instruction execution

### 2. **Error Handling**
- Custom `LC3Error` enum for different error types
- `Result` type for fallible operations
- Error propagation with the `?` operator

### 3. **Memory Safety and Borrowing**
- Mutable vs. immutable references in `RegisterFile` and `Memory`
- No null pointers or buffer overflows
- Ownership system prevents use-after-free

### 4. **Low-Level Bit Operations**
- Bit masking and shifting for instruction decoding
- Sign extension for two's complement numbers
- Endianness handling when loading programs

## Building

Requirements:
- Rust 1.70 or later

```bash
cd lc3-vm-rust
cargo build --release
```

## Running Programs

```bash
# Run directly with cargo
cargo run --release -- program.obj

# Or run the compiled binary
./target/release/lc3-vm-rust program.obj
```

The VM expects LC-3 binary files (`.obj`) in big-endian format with 16-bit words.

### Assembling Programs

Since this is a VM, you need compiled LC-3 object files. You can write LC-3 assembly code (`.asm`) and compile it using an assembler.

Online Assemblers:
- [LC-3 Web Assembler](https://lc3.chiragsakhuja.com/)

CLI Assemblers:
- [lc3tools](https://github.com/chiragsakhuja/lc3tools)

## Project Structure

- `src/error.rs` - Error types and handling
- `src/register.rs` - Register definitions and operations
- `src/memory.rs` - Memory model (65536 x 16-bit)
- `src/instruction.rs` - Opcode definitions and decoding
- `src/vm.rs` - Main VM implementation and instruction execution
- `src/main.rs` - CLI interface

## Implemented Instructions

All 16 LC-3 opcodes are implemented:

### Arithmetic & Logic
- **ADD**: Add two values
- **AND**: Bitwise AND
- **NOT**: Bitwise NOT

### Memory Access
- **LD**: Load from memory
- **ST**: Store to memory
- **LDR**: Load register indirect
- **STR**: Store register indirect
- **LDI**: Load indirect
- **STI**: Store indirect
- **LEA**: Load effective address

### Control Flow
- **BR**: Branch on condition
- **JMP**: Jump to address
- **JSR**: Jump to subroutine

### System
- **TRAP**: System calls (I/O, halt, etc.)

## TRAP Routines

Supported system calls:
- `0x20` - GETC: Read character from keyboard
- `0x21` - OUT: Write character to display
- `0x22` - PUTS: Write null-terminated string
- `0x23` - IN: Read character with prompt
- `0x24` - PUTSP: Write packed string
- `0x25` - HALT: End program

## Resources

- [Original LC-3 Tutorial](https://www.jmeiners.com/lc3-vm/)
- [LC-3 Specification](https://github.com/chiragsakhuja/lc3utils)
- [Rust Book](https://doc.rust-lang.org/book/)

## License

Educational use. See original LC-3 resources for details.
