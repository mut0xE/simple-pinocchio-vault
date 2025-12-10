use mollusk_svm::{program, result::Check};
use simple_pinocchio::instructions::initialize::Initialize;
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};

mod helper;
use helper::*;
#[test]
fn initialize_test() {
    let mollusk = load_mollusk();
    let payer = Pubkey::new_unique();
    let (system_program, system_account) = program::keyed_account_for_system_program();
    let initial_balance = 100_000_000;

    let payer_account = Account::new(initial_balance, 0, &system_program);

    let vault_pda = Pubkey::find_program_address(&[b"vault", payer.as_ref()], &ID).0;
    let vault_account = Account::default();
    let accounts = vec![
        AccountMeta::new(payer, true),
        AccountMeta::new(vault_pda, false),
        AccountMeta::new_readonly(system_program, false),
    ];
    let ix_data = vec![*Initialize::DISCRIMINATOR];
    let initialize_ix = Instruction::new_with_bytes(ID, &ix_data, accounts);
    let space = 8 + std::mem::size_of::<u64>();
    let rent = mollusk.sysvars.rent.minimum_balance(space);

    let payer_start_balance = initial_balance;
    let payer_expected_balance = payer_start_balance - rent;

    let accounts = vec![
        (payer, payer_account.clone()),
        (vault_pda, vault_account.clone()),
        (system_program, system_account.clone()),
    ];
    let checks = vec![
        Check::success(),
        Check::account(&vault_pda)
            .owner(&ID)
            .space(8 + size_of::<u64>())
            .rent_exempt()
            .build(),
        Check::account(&payer)
            .lamports(payer_expected_balance)
            .build(),
    ];

    mollusk.process_and_validate_instruction(&initialize_ix, &accounts, &checks);
}
