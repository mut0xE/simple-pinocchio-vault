use core::mem::size_of;

use pinocchio::{
    account_info::AccountInfo,
    pubkey::{find_program_address, Pubkey},
    ProgramResult,
};
use pinocchio_system::instructions::Transfer;

use crate::{error::VaultError, helper::derive_pda};

pub struct DepositInstruction {
    pub amount: u64,
}
impl<'a> TryFrom<&'a [u8]> for DepositInstruction {
    type Error = VaultError;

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
pub struct DepositAccounts<'a> {
    pub sender: &'a AccountInfo,
    pub vault: &'a AccountInfo,
}
impl<'a> TryFrom<(&'a [AccountInfo], &'a Pubkey)> for DepositAccounts<'a> {
    type Error = VaultError;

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
        let (vault_pda, bump) = derive_pda(&sender.key(), program_id);

        if vault_pda != *vault.key() {
            return Err(VaultError::PDADerivationMismatch.into());
        }

        // 3. Return the validated struct
        Ok(Self { sender, vault })
    }
}

pub struct Deposit<'a> {
    pub accounts: DepositAccounts<'a>,
    pub instruction_data: DepositInstruction,
}
impl<'a> TryFrom<(&'a [u8], &'a [AccountInfo], &'a Pubkey)> for Deposit<'a> {
    type Error = VaultError;

    fn try_from(
        (data, accounts, program_id): (&'a [u8], &'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        let accounts = DepositAccounts::try_from((accounts, program_id))?;
        let instruction_data = DepositInstruction::try_from(data)?;
        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}
impl<'a> Deposit<'a> {
    pub const DISCRIMINATOR: &'a u8 = &1;
    pub fn process_deposit(&self) -> ProgramResult {
        Transfer {
            from: self.accounts.sender,
            to: self.accounts.vault,
            lamports: self.instruction_data.amount,
        }
        .invoke()?;
        Ok(())
    }
}
