use crate::{error::VaultError, helper::derive_pda};
use pinocchio::{
    account_info::AccountInfo,
    pubkey::{find_program_address, Pubkey},
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_log::log;
use pinocchio_system::instructions::CreateAccount;

pub struct InitializeInstruction;

pub struct InitializeAccounts<'a> {
    pub sender: &'a AccountInfo,
    pub vault: &'a AccountInfo,
    pub system_program: &'a AccountInfo,
}

impl<'a> TryFrom<(&'a [AccountInfo], &'a Pubkey)> for InitializeAccounts<'a> {
    type Error = VaultError;

    fn try_from(
        (accounts, program_id): (&'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        let [sender, vault, system_program] = accounts else {
            return Err(VaultError::InvalidAccountData.into());
        };
        if !sender.is_signer() {
            return Err(VaultError::MissingRequiredSignature.into());
        };
        if sender.lamports().eq(&0) {
            return Err(VaultError::InsufficientFunds.into());
        }
        if !vault.is_writable() {
            return Err(VaultError::InvalidAccountData.into());
        };

        let (vault_pda, _bump) = derive_pda(&sender.key(), program_id);

        if vault_pda.ne(vault.key()) {
            return Err(VaultError::PDADerivationMismatch.into());
        }
        if vault.lamports() > 0 || !vault.data_is_empty() {
            return Err(VaultError::VaultAlreadyInitialized.into());
        }
        if system_program.key().ne(&pinocchio_system::ID) {
            return Err(VaultError::InvalidAccountOwner.into());
        }
        Ok(Self {
            sender,
            vault,
            system_program,
        })
    }
}
pub struct Initialize<'a> {
    pub accounts: InitializeAccounts<'a>,
    pub program_id: &'a Pubkey,
}
impl<'a> TryFrom<(&'a [AccountInfo], &'a Pubkey)> for Initialize<'a> {
    type Error = VaultError;

    fn try_from(
        (accounts, program_id): (&'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        let accounts = InitializeAccounts::try_from((accounts, program_id))?;
        Ok(Self {
            accounts,
            program_id,
        })
    }
}
impl<'a> Initialize<'a> {
    pub const DISCRIMINATOR: &'a u8 = &0;
    pub fn process_initialize(&self) -> ProgramResult {
        log!("Creating Vault");

        let space: usize = 8 + size_of::<u64>();
        let lamports = Rent::get()?.minimum_balance(space);
        if self.accounts.sender.lamports() < lamports {
            return Err(VaultError::InsufficientFunds.into());
        }
        CreateAccount {
            from: self.accounts.sender,
            to: self.accounts.vault,
            lamports,
            space: space as u64,
            owner: self.program_id,
        }
        .invoke()?;
        log!("Vault created");
        Ok(())
    }
}
