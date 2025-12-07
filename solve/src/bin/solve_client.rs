use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    system_program,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::str::FromStr;
use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "31337".to_string());
    let addr = format!("{}:{}", host, port);

    println!("Connecting to {}", addr);
    let mut stream = TcpStream::connect(addr)?;

    // Read banner and challenge info
    let mut buffer = [0; 1024];
    let mut output = String::new();

    // Read loop until we see "Submit Your Solution"
    loop {
        let n = stream.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        let chunk = String::from_utf8_lossy(&buffer[..n]);
        print!("{}", chunk);
        output.push_str(&chunk);

        if output.contains("Submit Your Solution") {
            break;
        }
    }

    // Parse Program ID, Vault, Player from output
    let program_id = extract_pubkey(&output, "Program ID: ").expect("Failed to find Program ID");
    let vault = extract_pubkey(&output, "Vault: ").expect("Failed to find Vault");
    let player = extract_pubkey(&output, "Player: ").expect("Failed to find Player");

    println!("\nParsed Info:");
    println!("Program ID: {}", program_id);
    println!("Vault: {}", vault);
    println!("Player: {}", player);

    // Load solve program
    // Assuming solve.so is in the current directory or target
    let _solve_so_path = "solve.so"; // User needs to build this first
    // If not found, try common paths
    let possible_paths = [
        "solve.so",
        "solve/target/deploy/solve.so",
        "target/deploy/solve.so",
        "target/sbf-solana-solana/release/solve.so",
    ];

    let mut file = None;
    for path in &possible_paths {
        if let Ok(f) = File::open(path) {
            println!("Found solve program at {}", path);
            file = Some(f);
            break;
        }
    }

    let mut file = file.expect("Could not find solve.so. Make sure to build the solve program first!");
    let mut program_data = Vec::new();
    file.read_to_end(&mut program_data)?;

    // Send program
    let len = (program_data.len() as u32).to_le_bytes();
    stream.write_all(&len)?;
    stream.write_all(&program_data)?;
    println!("Sent solve program ({} bytes)", program_data.len());

    // Construct instruction
    // Accounts:
    // 0. VIP Lounge Program
    // 1. Vault
    // 2. Member (Player/Signer)
    // 3. System Program

    #[allow(deprecated)]
    let accounts = vec![
        AccountMeta::new_readonly(program_id, false),
        AccountMeta::new(vault, false),
        AccountMeta::new(player, true),
        AccountMeta::new_readonly(system_program::id(), false),
    ];

    // Instruction data is empty for our exploit entrypoint
    let data = vec![];

    let instruction = Instruction {
        program_id: Pubkey::default(), // Placeholder
        accounts,
        data,
    };

    let serialized_ix = bincode::serialize(&instruction)?;
    let ix_len = (serialized_ix.len() as u32).to_le_bytes();

    stream.write_all(&ix_len)?;
    stream.write_all(&serialized_ix)?;
    println!("Sent instruction");

    // Read result
    let mut result_output = String::new();
    stream.read_to_string(&mut result_output)?;
    println!("{}", result_output);

    Ok(())
}

fn extract_pubkey(text: &str, prefix: &str) -> Option<Pubkey> {
    for line in text.lines() {
        if let Some(key_str) = line.strip_prefix(prefix) {
            return Pubkey::from_str(key_str.trim()).ok();
        }
    }
    None
}
