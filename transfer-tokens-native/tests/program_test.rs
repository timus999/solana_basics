use litesvm::{ProgramTest, BanksClientExt};
use solana_sdk::{
    account::Account,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
    system_instruction,
};

use solana_program::{Instruction::Instruction};
use spl_token::state::Mint;

use solana_program::entrypoint::process_instruction;

#[tokio::test]
async fn test_create_and_mint_and_transfer() {
    // Create program test environment
    let program_id = Pubkey::new_unique();
    let mut pt = ProgramTest::new("transfer-tokens-native", program_id, process_instruction);

    let payer = Keypair::new();
    pt.add_account(
        payer.pubkey(),
        Account {
            lamports: 10_000_000_000,
            data: vec![],
            owner: solana_program::system_program::ID,
            executable: false,
            rent_epoch: 0,
        },
    );

    // Start test validator
    let (mut banks_client, payer_keypair, recent_blockhash) = pt.start().await;

    // Create accounts
    let mint = Keypair::new();
    let recipient = Keypair::new();

    // Construct instruction for "create_and_mint"
    let ix = Instruction {
        program_id,
        accounts: vec![
            solana_program::instruction::AccountMeta::new(payer.pubkey(), true),
            solana_program::instruction::AccountMeta::new(mint.pubkey(), true),
            solana_program::instruction::AccountMeta::new(recipient.pubkey(), false),
            solana_program::instruction::AccountMeta::new_readonly(solana_program::sysvar::rent::ID, false),
            solana_program::instruction::AccountMeta::new_readonly(spl_token::ID, false),
            solana_program::instruction::AccountMeta::new_readonly(spl_associated_token_account::ID, false),
            solana_program::instruction::AccountMeta::new_readonly(solana_program::system_program::ID, false),
        ],
        data: vec![0], // 0 = create_and_mint
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &mint],
        recent_blockhash,
    );

    banks_client.process_transaction(tx).await.unwrap();

    // Now call transfer instruction
    let ix_transfer = Instruction {
        program_id,
        accounts: vec![
            solana_program::instruction::AccountMeta::new(payer.pubkey(), true),
            solana_program::instruction::AccountMeta::new(mint.pubkey(), false),
            solana_program::instruction::AccountMeta::new(recipient.pubkey(), false),
            solana_program::instruction::AccountMeta::new(recipient.pubkey(), false), // recipient ATA
            solana_program::instruction::AccountMeta::new_readonly(spl_token::ID, false),
        ],
        data: vec![1], // 1 = transfer_tokens
    };

    let tx2 = Transaction::new_signed_with_payer(
        &[ix_transfer],
        Some(&payer.pubkey()),
        &[&payer],
        recent_blockhash,
    );

    banks_client.process_transaction(tx2).await.unwrap();

    }
