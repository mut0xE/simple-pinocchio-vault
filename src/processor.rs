#![allow(unexpected_cfgs)]
use pinocchio::{
    account_info::AccountInfo, entrypoint, program_error::ProgramError, pubkey::Pubkey,
    ProgramResult,
};

use crate::instructions::{deposit::Deposit, initialize::Initialize, withdraw::Withdraw};
entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // Match the first byte of the instruction data to determine the instruction type.
    match instruction_data.split_first() {
        // Handle the Initialize instruction.
        Some((Initialize::DISCRIMINATOR, _data)) => {
            Initialize::try_from((accounts, program_id))?.process_initialize()?
        }
        // Handle the Deposit instruction.
        Some((Deposit::DISCRIMINATOR, data)) => {
            Deposit::try_from((data, accounts, program_id))?.process_deposit()?
        }
        // Handle the Withdraw instruction.
        Some((Withdraw::DISCRIMINATOR, data)) => {
            Withdraw::try_from((data, accounts, program_id))?.process_withdraw()?
        }
        // Return an error if the instruction discriminator is unknown.
        _ => {
            return Err(ProgramError::InvalidInstructionData);
        }
    }

    Ok(())
}
