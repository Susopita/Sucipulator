use rv32i_sim::{Cpu, FlatMemory, Memory, SimError};
use std::env;
use std::fs::File;
use std::io::{self, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <program.bin>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    println!("📂 Loading binary file: {}", filename);
    let mut file = File::open(filename)?;
    let mut binary = Vec::new();
    file.read_to_end(&mut binary)?;

    // 64 KB of RAM
    let mut memory = FlatMemory::new(64 * 1024);
    let mut cpu = Cpu::new();

    memory.load_binary(0, &binary)?;
    println!("🚀 Loaded {} bytes at address 0x00000000", binary.len());
    println!("💡 Entering interactive mode. Type 'help' for commands.");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut last_command = String::new();

    loop {
        print!("(sim) ");
        stdout.flush()?;
        let mut input = String::new();
        if stdin.read_line(&mut input)? == 0 {
            break; // EOF
        }

        let mut cmd = input.trim();
        // Repeat previous command if Enter is pressed
        if cmd.is_empty() && !last_command.is_empty() {
            cmd = &last_command;
        } else {
            last_command = cmd.to_string();
        }

        if cmd.is_empty() {
            continue;
        }

        let parts: Vec<&str> = cmd.split_whitespace().collect();
        match parts[0] {
            "help" => {
                println!("Commands:");
                println!("  step              - Execute a single instruction");
                println!("  pc                - Print current Program Counter");
                println!("  regs              - Print current general-purpose registers");
                println!("  mem <addr> <size> - Print a hex dump of memory starting at <addr>");
                println!("  exit / quit       - Exit the simulator");
            }
            "step" => {
                let current_pc = cpu.pc;
                match cpu.step(&mut memory) {
                    Ok(insn) => {
                        println!("Executed: PC [0x{:08X}] -> {}", current_pc, insn);
                    }
                    Err(SimError::Breakpoint) => {
                        println!("🛑 Halt: EBREAK instruction at PC 0x{:08X}", current_pc);
                    }
                    Err(SimError::EnvironmentCall) => {
                        println!("📞 Halt: ECALL instruction at PC 0x{:08X}", current_pc);
                    }
                    Err(e) => {
                        println!("⚠️ CPU Trap Exception: {}", e);
                    }
                }
            }
            "pc" => {
                println!("PC: 0x{:08X}", cpu.pc);
            }
            "regs" => {
                print_cpu_state(&cpu);
            }
            "mem" => {
                if parts.len() < 3 {
                    println!("Usage: mem <addr> <size>");
                    continue;
                }
                let addr = match parse_int(parts[1]) {
                    Some(a) => a,
                    None => {
                        println!("Invalid address: {}", parts[1]);
                        continue;
                    }
                };
                let size = match parse_int(parts[2]) {
                    Some(s) => s,
                    None => {
                        println!("Invalid size: {}", parts[2]);
                        continue;
                    }
                };
                dump_memory(&memory, addr, size);
            }
            "exit" | "quit" => {
                break;
            }
            _ => {
                println!(
                    "Unknown command: '{}'. Type 'help' for a list of commands.",
                    parts[0]
                );
            }
        }
    }

    Ok(())
}

fn parse_int(s: &str) -> Option<u32> {
    if s.starts_with("0x") || s.starts_with("0X") {
        u32::from_str_radix(&s[2..], 16).ok()
    } else {
        s.parse::<u32>().ok()
    }
}

fn dump_memory(mem: &FlatMemory, start_addr: u32, size: u32) {
    let end_addr = start_addr.saturating_add(size);
    println!("Memory Dump [0x{:08X} .. 0x{:08X}]:", start_addr, end_addr);

    let mut addr = start_addr;
    while addr < end_addr {
        let line_len = std::cmp::min(16, end_addr - addr);
        print!("  0x{:08X}: ", addr);

        let mut bytes = Vec::new();
        for i in 0..16 {
            if i < line_len {
                match mem.read_u8(addr + i) {
                    Ok(b) => {
                        print!("{:02X} ", b);
                        bytes.push(b);
                    }
                    Err(_) => {
                        print!("?? ");
                    }
                }
            } else {
                print!("   ");
            }
        }

        print!(" | ");
        for b in bytes {
            if b.is_ascii_graphic() || b == b' ' {
                print!("{}", b as char);
            } else {
                print!(".");
            }
        }
        println!();
        addr += 16;
    }
}

fn print_cpu_state(cpu: &Cpu) {
    println!("-----------------------------------------------------------------");
    println!(" PC: 0x{:08X}", cpu.pc);
    println!("-----------------------------------------------------------------");
    for row in 0..8 {
        let mut row_str = String::new();
        for col in 0..4 {
            let reg_idx = row + col * 8;
            let val = cpu.read_reg(reg_idx);
            row_str.push_str(&format!("x{:<2}: 0x{:08X}   ", reg_idx, val));
        }
        println!(" {}", row_str);
    }
    println!("-----------------------------------------------------------------");
}
