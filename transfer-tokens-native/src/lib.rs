use solana_program::{
    entrypoint,
    entrypoint::ProgramResult,
    system_instruction,
    pubkey::Pubkey,
    account_info::{next_account_info, AccountInfo},
    program_error::ProgramError,
    msg,
    program::{invoke, invoke_signed},
    sysvar::{rent::Rent, Sysvar},
};

use borsh::{BorshSerialize, BorshDeserialize};

use spl_token::instruction as token_instruction;
use spl_associated_token_account::instruction as ata_instruction;

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instructions_data: &[u8],
) -> ProgramResult {

    match instructions_data[0] {
        0 => create_and_mint(program_id, accounts),
        1 => transfer_tokens(program_id, accounts),
        _ => {
            msg!("Unknown instruction");
            Ok(())
        }
    }
}


fn create_and_mint(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {

    let account_iter = &mut accounts.iter();

    let payer = next_account_info(account_iter)?;
    let mint = next_account_info(account_iter)?;
    let token_account = next_account_info(account_iter)?;
    let rent_sysvar = next_account_info(account_iter)?;
    let token_program = next_account_info(account_iter)?;
    let ata_program = next_account_info(account_iter)?;
    let system_program = next_account_info(account_iter)?;


    invoke(
        &system_instruction::create_account(
            payer.key,
            mint.key,
            1_000_000_000,
            82 as u64,
            token_program.key,
        ),
        &[
            payer.clone(),
            mint.clone(),
            system_program.clone(),
        ],
    )?;

    invoke(
        &token_instruction::initialize_mint(
            token_program.key,
            mint.key,
            mint.key,
            Some(mint.key),
            6,
        )?,
        &[
            mint.clone(),
            rent_sysvar.clone(),
            token_program.clone(),
        ],
    )?;

    invoke(
        &ata_instruction::create_associated_token_account(
            payer.key,
            payer.key,
            mint.key,
            token_program.key,
        ),
        &[
            payer.clone(),
            token_account.clone(),
            payer.clone(),
            mint.clone(),
            system_program.clone(),
            token_program.clone(),
            ata_program.clone(),
        ],
    )?;


    invoke_signed(
        &token_instruction::mint_to(
            token_program.key,
            mint.key,
            token_account.key,
            mint.key,
            &[],
            1_000_000,
        )?,
        &[
            mint.clone(),
            token_account.clone(),
            token_program.clone(),
        ],
        &[&[b"mint", &[255]]],
    )?;


    Ok(())
}

pub fn transfer_tokens(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {

    let accounts_iter = &mut accounts.iter();

        let payer = next_account_info(accounts_iter )?;
    let mint = next_account_info(accounts_iter )?;
    let sender_ata = next_account_info(accounts_iter )?;
    let recipient_ata = next_account_info(accounts_iter )?;
    let token_program = next_account_info(accounts_iter )?;

        let amount = 500_000; // Example
    let decimals = 6;

    invoke_signed(
        &token_instruction::transfer_checked(
            token_program.key,
            sender_ata.key,
            mint.key,
            recipient_ata.key,
            sender_ata.key, // authority = sender’s ATA PDA
            &[],
            amount,
            decimals,
        )?,
        &[
            sender_ata.clone(),
            mint.clone(),
            recipient_ata.clone(),
            token_program.clone(),
        ],
        &[&[b"token", &[200]]], // seeds for sender_token_account PDA
    )?;
    Ok(())
}
