use pinocchio::program_error::{ProgramError, ToStr};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum VaultError {
    #[error("Account not owned by program")]
    InvalidAccountOwner,
    #[error("PDA Derivation Mismatched")]
    PDADerivationMismatch,
    #[error("creator must be a signer")]
    MissingRequiredSignature,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("IncorrectProgramId")]
    IncorrectProgramId,
    #[error("Invalid amount: must be greater than zero")]
    InvalidAmount,
    #[error("InvalidAccountData")]
    InvalidAccountData,
    #[error("InvalidAuthority")]
    InvalidAuthority,
    #[error("InvalidMint")]
    InvalidMint,
    #[error("Not Enough Account Keys")]
    NotEnoughAccountKeys,
    #[error("Arithmetic Overflow")]
    ArithmeticOverflow,
    #[error("Vault already initialized")]
    VaultAlreadyInitialized,
}
impl From<VaultError> for ProgramError {
    fn from(error: VaultError) -> Self {
        ProgramError::Custom(error as u32)
    }
}
impl ToStr for VaultError {
    fn to_str<E>(&self) -> &'static str
    where
        E: 'static + ToStr + TryFrom<u32>,
    {
        match self {
            VaultError::InvalidAccountOwner => "Vault account not owned by program",
            VaultError::Unauthorized => "Unauthorized access",
            VaultError::InvalidAmount => "Amount must be greater than zero",
            _ => "Vault error",
        }
    }
}
