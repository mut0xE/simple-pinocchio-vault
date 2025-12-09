use pinocchio::pubkey::{find_program_address, Pubkey};

pub fn derive_pda(sender: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    find_program_address(&[b"vault", sender.as_ref()], &program_id)
}
