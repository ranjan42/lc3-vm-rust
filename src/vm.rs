use crate::error::{LC3Error, LC3Result};
use crate::instruction::{InstructionDecoder, Opcode};
use crate::memory::Memory;
use crate::register::{Register, RegisterFile};

/// The main LC-3 Virtual Machine
/// Demonstrates Rust's struct composition and encapsulation
pub struct VM {
    memory: Memory,
    registers: RegisterFile,
    running: bool,
}

impl VM {
    /// Create a new VM instance
    pub fn new() -> Self {
        VM {
            memory: Memory::new(),
            registers: RegisterFile::new(),
            running: false,
        }
    }

    /// Load a program into memory starting at the default address (0x3000)
    pub fn load_program(&mut self, data: &[u16]) -> LC3Result<()> {
        self.memory.load_program(0x3000, data)
    }

    /// Main execution loop
    /// This demonstrates the fetch-decode-execute pattern
    pub fn run(&mut self) -> LC3Result<()> {
        self.running = true;

        while self.running {
            // FETCH: Read instruction from memory at PC
            let pc = self.registers.read(Register::PC);
            let instruction = self.memory.read(pc)?;

            // DECODE and EXECUTE: Process instruction
            self.execute_instruction(instruction)?;
        }

        Ok(())
    }

    /// Execute a single instruction
    /// This is where the magic happens - decode the opcode and execute
    fn execute_instruction(&mut self, instr: u16) -> LC3Result<()> {
        // Decode the opcode from the upper 4 bits
        let opcode = Opcode::from_u16(instr)?;
        let decoder = InstructionDecoder::new(instr);

        // Pattern match on opcode and execute
        // This demonstrates Rust's powerful pattern matching capability
        match opcode {
            Opcode::ADD => self.op_add(&decoder)?,
            Opcode::AND => self.op_and(&decoder)?,
            Opcode::NOT => self.op_not(&decoder)?,
            Opcode::BR => self.op_br(&decoder)?,
            Opcode::JMP => self.op_jmp(&decoder)?,
            Opcode::JSR => self.op_jsr(&decoder)?,
            Opcode::LD => self.op_ld(&decoder)?,
            Opcode::LDI => self.op_ldi(&decoder)?,
            Opcode::LDR => self.op_ldr(&decoder)?,
            Opcode::LEA => self.op_lea(&decoder)?,
            Opcode::ST => self.op_st(&decoder)?,
            Opcode::STI => self.op_sti(&decoder)?,
            Opcode::STR => self.op_str(&decoder)?,
            Opcode::TRAP => self.op_trap(&decoder)?,
            Opcode::RTI => {
                // RTI is privileged and unused in user programs
                return Err(LC3Error::InvalidInstruction(
                    "RTI instruction not implemented".to_string(),
                ));
            }
            Opcode::RES => {
                // RES is reserved and should not be used
                return Err(LC3Error::InvalidInstruction(
                    "RES instruction is reserved".to_string(),
                ));
            }
        }

        // Increment PC for next instruction (unless modified by branch/jump)
        let pc = self.registers.read(Register::PC);
        self.registers.write(Register::PC, pc.wrapping_add(1));

        Ok(())
    }

    // ========================
    // Arithmetic Operations
    // ========================

    /// ADD - Add two values and store result
    /// Can operate in two modes:
    /// - Register mode: ADD DR, SR1, SR2
    /// - Immediate mode: ADD DR, SR1, IMM5
    fn op_add(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let sr1 = decoder.sr1()?;
        let sr1_val = self.registers.read(sr1);

        let result = if decoder.is_immediate_mode() {
            let imm = decoder.imm5() as u16;
            sr1_val.wrapping_add(imm)
        } else {
            let sr2 = decoder.sr2()?;
            let sr2_val = self.registers.read(sr2);
            sr1_val.wrapping_add(sr2_val)
        };

        self.registers.write(dr, result);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// AND - Bitwise AND two values
    /// Similar immediate/register mode dispatch as ADD
    fn op_and(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let sr1 = decoder.sr1()?;
        let sr1_val = self.registers.read(sr1);

        let result = if decoder.is_immediate_mode() {
            let imm = decoder.imm5() as u16;
            sr1_val & imm
        } else {
            let sr2 = decoder.sr2()?;
            let sr2_val = self.registers.read(sr2);
            sr1_val & sr2_val
        };

        self.registers.write(dr, result);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// NOT - Bitwise NOT (complement)
    fn op_not(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let sr = decoder.sr1()?;
        let sr_val = self.registers.read(sr);
        let result = !sr_val;

        self.registers.write(dr, result);
        self.registers.update_flags(dr);
        Ok(())
    }

    // ========================
    // Control Flow Operations
    // ========================

    /// BR - Branch if condition is met
    /// Tests condition flags and may jump to PC + 1 + SEXT(PCoffset9)
    fn op_br(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let cc = decoder.condition_code();

        // Check if any of the condition flags match
        let should_branch = (cc & 0x1) != 0 && (self.registers.read(Register::COND) & (1 << 0)) != 0
            || (cc & 0x2) != 0 && (self.registers.read(Register::COND) & (1 << 1)) != 0
            || (cc & 0x4) != 0 && (self.registers.read(Register::COND) & (1 << 2)) != 0;

        if should_branch {
            let offset = decoder.pc_offset9();
            let pc = self.registers.read(Register::PC);
            let new_pc = pc.wrapping_add(offset as u16);
            self.registers.write(Register::PC, new_pc);
            // Don't increment PC since we've set it explicitly
            self.registers
                .write(Register::PC, self.registers.read(Register::PC).wrapping_sub(1));
        }
        Ok(())
    }

    /// JMP - Unconditional jump to address in SR1
    fn op_jmp(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let sr = decoder.sr1()?;
        let addr = self.registers.read(sr);
        self.registers.write(Register::PC, addr.wrapping_sub(1)); // -1 because PC will be incremented
        Ok(())
    }

    /// JSR - Jump to subroutine
    /// Saves return address (current PC) in R7, then jumps to address
    fn op_jsr(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let pc = self.registers.read(Register::PC);
        self.registers.write(Register::R7, pc);

        // Check bit 11 to decide between JSR (register) and JSRR
        if (decoder.raw >> 11) & 0x1 == 0 {
            // JSRR - Jump to subroutine register indirect
            let sr = decoder.sr1()?;
            let addr = self.registers.read(sr);
            self.registers.write(Register::PC, addr.wrapping_sub(1));
        } else {
            // JSR - Jump to subroutine with PC-relative offset
            let offset = decoder.pc_offset9();
            let new_pc = pc.wrapping_add(offset as u16);
            self.registers.write(Register::PC, new_pc.wrapping_sub(1));
        }

        Ok(())
    }

    // ========================
    // Memory Operations
    // ========================

    /// LD - Load from memory at PC-relative address
    fn op_ld(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let pc = self.registers.read(Register::PC);
        let offset = decoder.pc_offset9();
        let addr = pc.wrapping_add(offset as u16);
        let value = self.memory.read(addr)?;

        self.registers.write(dr, value);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// LDI - Load indirect from memory
    /// Loads address from PC-relative location, then loads from that address
    fn op_ldi(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let pc = self.registers.read(Register::PC);
        let offset = decoder.pc_offset9();
        let addr_addr = pc.wrapping_add(offset as u16);
        let addr = self.memory.read(addr_addr)?;
        let value = self.memory.read(addr)?;

        self.registers.write(dr, value);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// LDR - Load register indirect
    /// Loads from memory at address: SR1 + SEXT(offset6)
    fn op_ldr(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let sr = decoder.sr1()?;
        let base_addr = self.registers.read(sr);
        let offset = decoder.offset6();
        let addr = base_addr.wrapping_add(offset as u16);
        let value = self.memory.read(addr)?;

        self.registers.write(dr, value);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// LEA - Load effective address
    /// Loads the address (not the memory contents) into destination register
    fn op_lea(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let dr = decoder.dr()?;
        let pc = self.registers.read(Register::PC);
        let offset = decoder.pc_offset9();
        let addr = pc.wrapping_add(offset as u16);

        self.registers.write(dr, addr);
        self.registers.update_flags(dr);
        Ok(())
    }

    /// ST - Store to memory at PC-relative address
    fn op_st(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let sr = decoder.dr()?;
        let pc = self.registers.read(Register::PC);
        let offset = decoder.pc_offset9();
        let addr = pc.wrapping_add(offset as u16);
        let value = self.registers.read(sr);

        self.memory.write(addr, value)?;
        Ok(())
    }

    /// STI - Store indirect
    /// Stores to address found at PC-relative location
    fn op_sti(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let sr = decoder.dr()?;
        let pc = self.registers.read(Register::PC);
        let offset = decoder.pc_offset9();
        let addr_addr = pc.wrapping_add(offset as u16);
        let addr = self.memory.read(addr_addr)?;
        let value = self.registers.read(sr);

        self.memory.write(addr, value)?;
        Ok(())
    }

    /// STR - Store register indirect
    /// Stores to address: SR1 + SEXT(offset6)
    fn op_str(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let sr = decoder.dr()?;
        let base_reg = decoder.sr1()?;
        let base_addr = self.registers.read(base_reg);
        let offset = decoder.offset6();
        let addr = base_addr.wrapping_add(offset as u16);
        let value = self.registers.read(sr);

        self.memory.write(addr, value)?;
        Ok(())
    }

    // ========================
    // System Operations
    // ========================

    /// TRAP - Execute system call
    fn op_trap(&mut self, decoder: &InstructionDecoder) -> LC3Result<()> {
        let trapvector = decoder.trapvector();

        match trapvector {
            0x20 => self.trap_getc()?,
            0x21 => self.trap_out()?,
            0x22 => self.trap_puts()?,
            0x23 => self.trap_in()?,
            0x24 => self.trap_putsp()?,
            0x25 => self.trap_halt()?,
            _ => {
                return Err(LC3Error::InvalidInstruction(format!(
                    "Unknown TRAP vector: 0x{:02x}",
                    trapvector
                )))
            }
        }

        Ok(())
    }

    // TRAP Subroutines

    /// TRAP 0x20 - GETC
    /// Read a character from keyboard and store in R0
    fn trap_getc(&mut self) -> LC3Result<()> {
        use std::io::{self, Read};
        let mut byte = [0u8; 1];
        io::stdin().read_exact(&mut byte)?;
        self.registers.write(Register::R0, byte[0] as u16);
        Ok(())
    }

    /// TRAP 0x21 - OUT
    /// Output character in R0 to display
    fn trap_out(&mut self) -> LC3Result<()> {
        use std::io::Write;
        let char_code = self.registers.read(Register::R0) as u8;
        print!("{}", char_code as char);
        std::io::stdout().flush()?;
        Ok(())
    }

    /// TRAP 0x22 - PUTS
    /// Output null-terminated string starting at address in R0
    fn trap_puts(&mut self) -> LC3Result<()> {
        use std::io::Write;
        let mut addr = self.registers.read(Register::R0);
        loop {
            let char_code = self.memory.read(addr)?;
            if char_code == 0 {
                break;
            }
            print!("{}", (char_code & 0xFF) as u8 as char);
            addr = addr.wrapping_add(1);
        }
        std::io::stdout().flush()?;
        Ok(())
    }

    /// TRAP 0x23 - IN
    /// Prompt user to input a character and store in R0
    fn trap_in(&mut self) -> LC3Result<()> {
        use std::io::{self, Read, Write};
        print!("Input a character: ");
        std::io::stdout().flush()?;
        let mut byte = [0u8; 1];
        io::stdin().read_exact(&mut byte)?;
        self.registers.write(Register::R0, byte[0] as u16);
        Ok(())
    }

    /// TRAP 0x24 - PUTSP
    /// Output null-terminated string of bytes (packed, 2 per word)
    fn trap_putsp(&mut self) -> LC3Result<()> {
        use std::io::Write;
        let mut addr = self.registers.read(Register::R0);
        loop {
            let word = self.memory.read(addr)?;
            let byte1 = (word & 0xFF) as u8;
            let byte2 = ((word >> 8) & 0xFF) as u8;

            if byte1 == 0 {
                break;
            }
            print!("{}", byte1 as char);

            if byte2 != 0 {
                print!("{}", byte2 as char);
            } else {
                break;
            }

            addr = addr.wrapping_add(1);
        }
        std::io::stdout().flush()?;
        Ok(())
    }

    /// TRAP 0x25 - HALT
    /// Halt the program
    fn trap_halt(&mut self) -> LC3Result<()> {
        println!("\n--- Halted ---");
        self.running = false;
        Ok(())
    }

    // Accessor methods for testing

    pub fn get_register(&self, reg: Register) -> u16 {
        self.registers.read(reg)
    }

    pub fn set_register(&mut self, reg: Register, value: u16) {
        self.registers.write(reg, value);
    }

    pub fn get_memory(&self, addr: u16) -> LC3Result<u16> {
        self.memory.read(addr)
    }

    pub fn set_memory(&mut self, addr: u16, value: u16) -> LC3Result<()> {
        self.memory.write(addr, value)
    }
}

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}
