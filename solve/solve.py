import socket
import struct
import sys
import time

def get_pubkey(lines, prefix):
    for line in lines:
        if line.startswith(prefix):
            return line.split(prefix)[1].strip()
    return None

def main():
    if len(sys.argv) < 2:
        print("Usage: python3 solve.py <solve.so path> [host] [port]")
        print("Default: host=localhost, port=31337")
        sys.exit(1)

    so_path = sys.argv[1]
    host = sys.argv[2] if len(sys.argv) > 2 else "localhost"
    port = int(sys.argv[3]) if len(sys.argv) > 3 else 31337

    print(f"Connecting to {host}:{port}")
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.connect((host, port))

    # Read banner
    data = b""
    while b"Submit Your Solution" not in data:
        chunk = s.recv(4096)
        if not chunk:
            break
        data += chunk
        print(chunk.decode("utf-8", errors="ignore"), end="")

    lines = data.decode("utf-8", errors="ignore").splitlines()
    program_id_str = get_pubkey(lines, "Program ID: ")
    vault_str = get_pubkey(lines, "Vault: ")
    player_str = get_pubkey(lines, "Player: ")

    if not program_id_str or not vault_str or not player_str:
        print("Failed to parse connection info")
        return

    print(f"\nTarget Program: {program_id_str}")
    print(f"Vault: {vault_str}")
    print(f"Player: {player_str}")

    # Read solve program
    with open(so_path, "rb") as f:
        prog_data = f.read()

    # Send program
    s.sendall(struct.pack("<I", len(prog_data)))
    s.sendall(prog_data)
    print(f"Sent program ({len(prog_data)} bytes)")

    # Construct instruction
    # Protocol: u32(len) + bincode(Instruction)
    # Instruction:
    # - program_id: 32 bytes
    # - accounts_len: u64
    # - accounts: list
    #   - pubkey: 32 bytes
    #   - is_signer: 1 byte (bool)
    #   - is_writable: 1 byte (bool)
    # - data_len: u64
    # - data: bytes

    # Dependencies
    from base58 import b58decode

    vip_program_id = b58decode(program_id_str)
    vault_key = b58decode(vault_str)
    player_key = b58decode(player_str)
    system_program = b58decode("11111111111111111111111111111111")

    # We use a dummy pubkey for the instruction's program_id,
    # as we don't know the solve program's ID yet.
    # Some frameworks ignore this check or we hope for the best.
    solve_program_id = b"\x00" * 32

    accounts = [
        (vip_program_id, False, False),   # VIP Lounge Program
        (vault_key, False, True),         # Vault (Writable)
        (player_key, True, True),         # Player (Signer, Writable)
        (system_program, False, False),   # System Program
    ]

    # Manual Bincode Serialization
    ix_data = b""
    ix_data += solve_program_id
    ix_data += struct.pack("<Q", len(accounts))

    for pubkey, is_signer, is_writable in accounts:
        ix_data += pubkey
        ix_data += struct.pack("B", 1 if is_signer else 0) # bincode bool is 1 byte
        ix_data += struct.pack("B", 1 if is_writable else 0)

    data = b"" # No instruction data needed for entrypoint
    ix_data += struct.pack("<Q", len(data))
    ix_data += data

    s.sendall(struct.pack("<I", len(ix_data)))
    s.sendall(ix_data)
    print("Sent instruction")

    # Read response
    while True:
        chunk = s.recv(4096)
        if not chunk:
            break
        print(chunk.decode("utf-8", errors="ignore"), end="")

if __name__ == "__main__":
    main()
