use core::mem::size_of;

use pinocchio::{account_info::AccountInfo, pubkey::Pubkey, ProgramResult};
use pinocchio_system::instructions::Transfer;

use crate::{error::VaultError, helper::derive_pda};
//Deposit Instruction Data (amount)
pub struct DepositInstruction {
    pub amount: u64,
}

impl<'a> TryFrom<&'a [u8]> for DepositInstruction {
    type Error = VaultError;
    // Parses and validates the data required for the Deposit instruction.
    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        // 1. Verify the data length matches a u64 (8 bytes)
        if data.len() != size_of::<u64>() {
            return Err(VaultError::InvalidAccountData.into());
        }
        // 2. Convert the byte slice to a u64
        let amount = u64::from_le_bytes(
            data.try_into()
                .map_err(|_| VaultError::InvalidAmount.into())?,
        );
        // 3. Validate the amount (ensure it's not zero)
        if amount == 0 {
            return Err(VaultError::InvalidAmount.into());
        }
        Ok(Self { amount })
    }
}
//Accounts required for Deposit Instruction.
pub struct DepositAccounts<'a> {
    pub sender: &'a AccountInfo,
    pub vault: &'a AccountInfo,
}
impl<'a> TryFrom<(&'a [AccountInfo], &'a Pubkey)> for DepositAccounts<'a> {
    type Error = VaultError;
    // Parses and validates the accounts required for the Deposit instruction.
    fn try_from(
        (accounts, program_id): (&'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        // 1. Destructure the slice
        let [sender, vault, _] = accounts else {
            return Err(VaultError::NotEnoughAccountKeys.into());
        };
        if !sender.is_signer() {
            return Err(VaultError::MissingRequiredSignature.into());
        };
        if !vault.is_writable() || !sender.is_writable() {
            return Err(VaultError::InvalidAccountData.into());
        };
        if !vault.is_owned_by(&pinocchio_system::ID) {
            return Err(VaultError::InvalidAccountOwner.into());
        };
        let vault_pda = derive_pda(&sender.key(), program_id).0;

        if vault_pda != *vault.key() {
            return Err(VaultError::PDADerivationMismatch.into());
        }

        // 2. Return the validated struct
        Ok(Self { sender, vault })
    }
}

//Required Accounts and Instruction Data for Deposit Instruction
pub struct Deposit<'a> {
    pub accounts: DepositAccounts<'a>,
    pub instruction_data: DepositInstruction,
}
impl<'a> TryFrom<(&'a [u8], &'a [AccountInfo], &'a Pubkey)> for Deposit<'a> {
    type Error = VaultError;

    // Parses and validates the data and accounts required for the Deposit instruction.
    fn try_from(
        (data, accounts, program_id): (&'a [u8], &'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        //parse and validate the accounts provided.
        let accounts = DepositAccounts::try_from((accounts, program_id))?;
        //parse and validate the instruction data (the deposit amount).
        let instruction_data = DepositInstruction::try_from(data)?;

        //If parsing steps succeed, construct and return the Deposit struct.
        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}
impl<'a> Deposit<'a> {
    //Discriminator for the Deposit instruction.
    pub const DISCRIMINATOR: &'a u8 = &1;

    //Processes the deposit instruction by transferring the specified amount from the sender's account to the vault account.
    pub fn process_deposit(&self) -> ProgramResult {
        //Create a Transfer instruction from the system program.
        Transfer {
            from: self.accounts.sender, // The account sending the lamports.
            to: self.accounts.vault,    // The account receiving the lamports (the vault).
            lamports: self.instruction_data.amount, // The amount of lamports to transfer.
        }
        //Invoke the system program's transfer instruction.
        .invoke()?;
        Ok(())
    }
}
