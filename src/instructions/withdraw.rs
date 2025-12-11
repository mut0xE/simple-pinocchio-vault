use pinocchio::{account_info::AccountInfo, pubkey::Pubkey, ProgramResult};
use pinocchio_log::log;

use crate::{error::VaultError, helper::derive_pda};

pub struct WithdrawInstruction {
    pub amount: u64,
}
impl<'a> TryFrom<&'a [u8]> for WithdrawInstruction {
    type Error = VaultError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.len() != std::mem::size_of::<u64>() {
            return Err(VaultError::InvalidAccountData.into());
        };
        let amount = u64::from_le_bytes(
            data.try_into()
                .map_err(|_| VaultError::InvalidAccountData.into())?,
        );
        if amount.eq(&0) {
            return Err(VaultError::InvalidAmount.into());
        }
        Ok(Self { amount })
    }
}

pub struct WithdrawAccounts<'a> {
    pub owner: &'a AccountInfo,
    pub vault: &'a AccountInfo,
    pub bump: [u8; 1],
}

impl<'a> TryFrom<(&'a [u8], &'a [AccountInfo], &'a Pubkey)> for WithdrawAccounts<'a> {
    type Error = VaultError;

    fn try_from(
        (data, accounts, program_id): (&'a [u8], &'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        let [owner, vault, _] = accounts else {
            return Err(VaultError::NotEnoughAccountKeys.into());
        };
        if !owner.is_signer() {
            return Err(VaultError::MissingRequiredSignature.into());
        }
        if !vault.is_writable() {
            return Err(VaultError::InvalidAccountData.into());
        }
        if vault.lamports() == 0 {
            return Err(VaultError::InsufficientFunds.into());
        }
        let withdraw = WithdrawInstruction::try_from(data)?;

        if vault.lamports().lt(&withdraw.amount) {
            return Err(VaultError::InsufficientFunds.into());
        }
        let (vault_pda, bump) = derive_pda(&owner.key(), program_id);
        if vault_pda.ne(vault.key()) {
            return Err(VaultError::PDADerivationMismatch.into());
        }
        Ok(Self {
            owner,
            vault,
            bump: [bump],
        })
    }
}
//Required Accounts and Instruction Data for Withdraw Instruction
pub struct Withdraw<'a> {
    pub accounts: WithdrawAccounts<'a>,
    pub instruction_data: WithdrawInstruction,
}
impl<'a> TryFrom<(&'a [u8], &'a [AccountInfo], &'a Pubkey)> for Withdraw<'a> {
    type Error = VaultError;
    // Parses and validates the data and accounts required for the Withdraw instruction.
    fn try_from(
        (data, accounts, program_id): (&'a [u8], &'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        let accounts = WithdrawAccounts::try_from((data, accounts, program_id))?;
        let data = WithdrawInstruction::try_from(data)?;
        Ok(Self {
            accounts,
            instruction_data: data,
        })
    }
}
impl<'a> Withdraw<'a> {
    //Discriminator for the Deposit instruction.
    pub const DISCRIMINATOR: &'a u8 = &2;
    //Processes the Withdraw instruction by transferring the specified amount from the vault account to the sender's account.
    pub fn process_withdraw(&self) -> ProgramResult {
        let mut vault_lamports = self.accounts.vault.try_borrow_mut_lamports()?;
        *vault_lamports = vault_lamports
            .checked_sub(self.instruction_data.amount)
            .ok_or(VaultError::InsufficientFunds)?;
        let mut owner_lamports = self.accounts.owner.try_borrow_mut_lamports()?;
        *owner_lamports = owner_lamports
            .checked_add(self.instruction_data.amount)
            .ok_or(VaultError::ArithmeticOverflow)?;
        log!(
            "{} lamports withdrawn from vault",
            self.instruction_data.amount
        );
        Ok(())
    }
}
