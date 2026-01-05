use lc3_vm_rust::VM;
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <program.obj>", args[0]);
        eprintln!("\nLC-3 Virtual Machine - Execute compiled LC-3 programs");
        eprintln!("\nExample: {} hello.obj", args[0]);
        process::exit(1);
    }

    let filename = &args[1];

    // Load the program file
    match load_and_run_program(filename) {
        Ok(_) => {},
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}

/// Load a program from file and execute it
fn load_and_run_program(filename: &str) -> io::Result<()> {
    // Open and read the program file
    let mut file = File::open(filename)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    // Convert bytes to 16-bit words (big-endian)
    if buffer.len() % 2 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Program file must have even number of bytes",
        ));
    }

    let mut program = Vec::new();
    for i in (0..buffer.len()).step_by(2) {
        let word = ((buffer[i] as u16) << 8) | (buffer[i + 1] as u16);
        program.push(word);
    }

    // Create and run VM
    let mut vm = VM::new();

    if let Err(e) = vm.load_program(&program) {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("Failed to load program: {}", e),
        ));
    }

    if let Err(e) = vm.run() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("VM execution error: {}", e),
        ));
    }

    Ok(())
}
