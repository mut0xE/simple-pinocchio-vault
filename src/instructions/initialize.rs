use crate::{error::VaultError, helper::derive_pda};
use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    pubkey::Pubkey,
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
    // Parses and validates the accounts required for the Initialize instruction.
    fn try_from(
        (accounts, program_id): (&'a [AccountInfo], &'a Pubkey),
    ) -> Result<Self, Self::Error> {
        // 1. Destructure the slice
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
        if system_program.key() != &pinocchio_system::ID {
            return Err(VaultError::InvalidAccountOwner.into());
        }

        // 2. Return the validated struct
        Ok(Self {
            sender,
            vault,
            system_program,
        })
    }
}
//Required Accounts for Initialize Instruction
pub struct Initialize<'a> {
    pub accounts: InitializeAccounts<'a>,
    pub program_id: &'a Pubkey,
}
impl<'a> TryFrom<(&'a [AccountInfo], &'a Pubkey)> for Initialize<'a> {
    type Error = VaultError;
    // Parses and validates the accounts required for the Deposit instruction.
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
    //Discriminator for the Initialize instruction.
    pub const DISCRIMINATOR: &'a u8 = &0;
    //Processes the initialize instruction by creating the vault account.
    pub fn process_initialize(&self) -> ProgramResult {
        log!("Creating Vault");
        let space: usize = 8 + size_of::<u64>();
        let lamports = Rent::get()?.minimum_balance(space);

        if self.accounts.sender.lamports() < lamports {
            return Err(VaultError::InsufficientFunds.into());
        }
        let bump = derive_pda(&self.accounts.sender.key(), &self.program_id).1;

        let signer_seeds = [
            Seed::from(b"vault".as_slice()),
            Seed::from(self.accounts.sender.key().as_ref()),
            Seed::from(core::slice::from_ref(&bump)),
        ];
        let signer = Signer::from(&signer_seeds);
        // Create the vault account using the system program.
        CreateAccount {
            from: self.accounts.sender,
            to: self.accounts.vault,
            lamports,
            space: space as u64,
            owner: self.program_id,
        }
        .invoke_signed(&[signer])?;
        log!("Vault created");
        Ok(())
    }
}
