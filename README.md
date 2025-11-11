# wSOL Transfer Tool

A Rust CLI tool to send wrapped SOL (wSOL) to a Coinbase address using a keypair wallet. This tool creates the necessary Associated Token Accounts (ATAs) and performs the SPL token transfer.

## Prerequisites

- Rust (latest stable version)
- A Solana keypair file (JSON format from Solana CLI)
- A Coinbase Solana address to receive wSOL
- Sufficient SOL balance for transaction fees and the transfer amount

## Setup

1. Clone or navigate to this project directory
2. Build the project:
```bash
cargo build --release
```

## Configuration

Create a `.env` file in the project root with the following variables:

```env
# Path to your keypair file (default: keypair.json)
KEYPAIR_PATH=keypair.json

# Coinbase address to receive wSOL (required)
RECIPIENT_ADDRESS=YourCoinbaseAddressHere

# Amount to send in lamports (1 SOL = 1,000,000,000 lamports, default: 1000000000)
AMOUNT_LAMPORTS=1000000000

# Network: "mainnet" or "devnet" (default: devnet)
NETWORK=mainnet
```

## Usage

1. Place your keypair file in the project root (or specify path in `.env`)
2. Set up your `.env` file with the required variables
3. Run the tool:

```bash
cargo run --release
```

Or if you've built it:

```bash
./target/release/wsol-transfer
```

## What the Tool Does

1. **Loads your keypair** from the specified file
2. **Creates wSOL ATAs** for both sender and recipient if they don't exist
3. **Wraps SOL to wSOL** if your balance is insufficient
4. **Transfers wSOL** to the recipient address
5. **Displays the transaction signature** and Solscan link for verification

## Example Output

```
Loading keypair from: keypair.json
Sender address: 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU
Recipient address: YourCoinbaseAddressHere
Sender wSOL ATA: ...
Recipient wSOL ATA: ...
Creating recipient wSOL ATA...
Recipient ATA created. Signature: ...
Transferring 1000000000 lamports of wSOL...

✅ Transfer successful!
Transaction signature: 5j7s8K9...
View on Solscan:
https://solscan.io/tx/5j7s8K9...
```

## Important Notes

- **Mainnet vs Devnet**: Make sure to set `NETWORK=mainnet` for production use
- **Keypair Security**: Never commit your keypair file to version control
- **Transaction Fees**: Ensure you have enough SOL for transaction fees (typically 0.000005 SOL per transaction)
- **wSOL Mint**: The tool uses the official wSOL mint address: `So11111111111111111111111111111111111111112`

## Troubleshooting

- **"Failed to read keypair file"**: Ensure the keypair path is correct and the file exists
- **"Insufficient funds"**: Make sure you have enough SOL in your wallet
- **"Invalid recipient address"**: Verify the Coinbase address is a valid Solana public key
- **RPC errors**: The default RPC endpoints may be rate-limited. Consider using a custom RPC endpoint

## Custom RPC Endpoint

To use a custom RPC endpoint, modify the `MAINNET_RPC` or `DEVNET_RPC` constants in `src/main.rs`, or add an `RPC_URL` environment variable.

