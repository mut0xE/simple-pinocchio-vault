#![no_std]
#![allow(unexpected_cfgs)]
use pinocchio::{
    account_info::AccountInfo, entrypoint, nostd_panic_handler, program_error::ProgramError,
    pubkey::Pubkey, ProgramResult,
};

use crate::instructions::{deposit::Deposit, initialize::Initialize};
entrypoint!(process_instruction);
nostd_panic_handler!();

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((Initialize::DISCRIMINATOR, _data)) => {
            Initialize::try_from((accounts, program_id))?.process_initialize()?
        }
        Some((Deposit::DISCRIMINATOR, data)) => {
            Deposit::try_from((data, accounts, program_id))?.process_deposit()?
        }
        _ => {
            return Err(ProgramError::InvalidInstructionData);
        }
    }

    Ok(())
}
