use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use spl_associated_token_account::get_associated_token_address;
use spl_token::instruction as token_instruction;
use std::str::FromStr;

const WSOL_MINT: &str = "So11111111111111111111111111111111111111112";
const MAINNET_RPC: &str = "https://api.mainnet-beta.solana.com";
const DEVNET_RPC: &str = "https://api.devnet.solana.com";

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Get keypair path from environment or use default
    let keypair_path = std::env::var("KEYPAIR_PATH")
        .unwrap_or_else(|_| "keypair.json".to_string());
    
    // Get recipient address (Coinbase address)
    let recipient_address = std::env::var("RECIPIENT_ADDRESS")
        .context("RECIPIENT_ADDRESS environment variable is required")?;
    
    // Get amount to send (in lamports, 1 SOL = 1_000_000_000 lamports)
    let amount_str = std::env::var("AMOUNT_LAMPORTS")
        .unwrap_or_else(|_| "1000000000".to_string()); // Default 1 SOL
    let amount = amount_str.parse::<u64>()
        .context("Invalid AMOUNT_LAMPORTS value")?;
    
    // Get network (mainnet or devnet)
    let network = std::env::var("NETWORK")
        .unwrap_or_else(|_| "devnet".to_string());
    
    let rpc_url = if network == "mainnet" {
        MAINNET_RPC
    } else {
        DEVNET_RPC
    };

    println!("Loading keypair from: {}", keypair_path);
    let keypair = load_keypair(&keypair_path)?;
    let sender_pubkey = keypair.pubkey();
    println!("Sender address: {}", sender_pubkey);

    let recipient_pubkey = Pubkey::from_str(&recipient_address)
        .context("Invalid recipient address")?;
    println!("Recipient address: {}", recipient_pubkey);

    let wsol_mint = Pubkey::from_str(WSOL_MINT)?;

    // Initialize RPC client
    let rpc_client = RpcClient::new_with_commitment(
        rpc_url.to_string(),
        CommitmentConfig::confirmed(),
    );

    // Get recent blockhash
    let recent_blockhash = rpc_client
        .get_latest_blockhash()
        .context("Failed to get recent blockhash")?;

    // Get sender's wSOL ATA
    let sender_ata = get_associated_token_address(&sender_pubkey, &wsol_mint);
    println!("Sender wSOL ATA: {}", sender_ata);

    // Get recipient's wSOL ATA
    let recipient_ata = get_associated_token_address(&recipient_pubkey, &wsol_mint);
    println!("Recipient wSOL ATA: {}", recipient_ata);

    // Check if sender ATA exists, create if not
    let sender_ata_info = rpc_client.get_account(&sender_ata);
    if sender_ata_info.is_err() {
        println!("Creating sender wSOL ATA...");
        let create_ata_ix = spl_associated_token_account::instruction::create_associated_token_account(
            &sender_pubkey,
            &sender_pubkey,
            &wsol_mint,
            &spl_token::id(),
        );

        let mut transaction = Transaction::new_with_payer(
            &[create_ata_ix],
            Some(&sender_pubkey),
        );
        transaction.sign(&[&keypair], recent_blockhash);
        
        let signature = rpc_client.send_and_confirm_transaction(&transaction)
            .context("Failed to create sender ATA")?;
        println!("Sender ATA created. Signature: {}", signature);
    }

    // Check if recipient ATA exists, create if not
    let recipient_ata_info = rpc_client.get_account(&recipient_ata);
    if recipient_ata_info.is_err() {
        println!("Creating recipient wSOL ATA...");
        let create_ata_ix = spl_associated_token_account::instruction::create_associated_token_account(
            &sender_pubkey,
            &recipient_pubkey,
            &wsol_mint,
            &spl_token::id(),
        );

        let recent_blockhash = rpc_client
            .get_latest_blockhash()
            .context("Failed to get recent blockhash")?;

        let mut transaction = Transaction::new_with_payer(
            &[create_ata_ix],
            Some(&sender_pubkey),
        );
        transaction.sign(&[&keypair], recent_blockhash);
        
        let signature = rpc_client.send_and_confirm_transaction(&transaction)
            .context("Failed to create recipient ATA")?;
        println!("Recipient ATA created. Signature: {}", signature);
    }

    // Check sender's wSOL balance
    let sender_balance = rpc_client.get_token_account_balance(&sender_ata)
        .context("Failed to get sender balance")?;
    println!("Sender wSOL balance: {}", sender_balance.amount);

    // If balance is insufficient, we need to wrap SOL first
    let balance_u64 = sender_balance.amount.parse::<u64>()?;
    if balance_u64 < amount {
        println!("Insufficient wSOL balance. Wrapping SOL...");
        let wrap_amount = amount - balance_u64;
        
        // Create instruction to wrap SOL (transfer SOL to wSOL ATA)
        let wrap_ix = system_instruction::transfer(
            &sender_pubkey,
            &sender_ata,
            wrap_amount,
        );

        let recent_blockhash = rpc_client
            .get_latest_blockhash()
            .context("Failed to get recent blockhash")?;

        let mut transaction = Transaction::new_with_payer(
            &[wrap_ix],
            Some(&sender_pubkey),
        );
        transaction.sign(&[&keypair], recent_blockhash);
        
        let signature = rpc_client.send_and_confirm_transaction(&transaction)
            .context("Failed to wrap SOL")?;
        println!("SOL wrapped. Signature: {}", signature);

        // Sync native account (to convert wrapped SOL to token)
        let sync_ix = token_instruction::sync_native(&spl_token::id(), &sender_ata)?;
        
        let recent_blockhash = rpc_client
            .get_latest_blockhash()
            .context("Failed to get recent blockhash")?;

        let mut transaction = Transaction::new_with_payer(
            &[sync_ix],
            Some(&sender_pubkey),
        );
        transaction.sign(&[&keypair], recent_blockhash);
        
        let signature = rpc_client.send_and_confirm_transaction(&transaction)
            .context("Failed to sync native account")?;
        println!("Native account synced. Signature: {}", signature);
    }

    // Transfer wSOL
    println!("Transferring {} lamports of wSOL...", amount);
    let transfer_ix = token_instruction::transfer(
        &spl_token::id(),
        &sender_ata,
        &recipient_ata,
        &sender_pubkey,
        &[],
        amount,
    )?;

    let recent_blockhash = rpc_client
        .get_latest_blockhash()
        .context("Failed to get recent blockhash")?;

    let mut transaction = Transaction::new_with_payer(
        &[transfer_ix],
        Some(&sender_pubkey),
    );
    transaction.sign(&[&keypair], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)
        .context("Failed to transfer wSOL")?;

    println!("\n✅ Transfer successful!");
    println!("Transaction signature: {}", signature);
    println!("\nView on Solscan:");
    if network == "mainnet" {
        println!("https://solscan.io/tx/{}", signature);
    } else {
        println!("https://solscan.io/tx/{}?cluster=devnet", signature);
    }

    Ok(())
}

fn load_keypair(path: &str) -> Result<Keypair> {
    let keypair_bytes = std::fs::read(path)
        .with_context(|| format!("Failed to read keypair file: {}", path))?;
    
    // Try to parse as JSON array first (Solana CLI format)
    if let Ok(keypair) = serde_json::from_slice::<Vec<u8>>(&keypair_bytes) {
        return Ok(Keypair::from_bytes(&keypair)
            .context("Invalid keypair bytes")?);
    }
    
    // Try to parse as base58 string
    if let Ok(keypair_str) = std::str::from_utf8(&keypair_bytes) {
        let decoded = bs58::decode(keypair_str.trim())
            .into_vec()
            .context("Failed to decode base58 keypair")?;
        return Ok(Keypair::from_bytes(&decoded)
            .context("Invalid keypair bytes")?);
    }
    
    // Try as raw bytes
    Keypair::from_bytes(&keypair_bytes)
        .context("Invalid keypair format")
}

