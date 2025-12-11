mod helper;
use helper::*;
use mollusk_svm::{program, result::Check};
use pinocchio_log::log;
use simple_pinocchio::instructions::{
    deposit::Deposit, initialize::Initialize, withdraw::Withdraw,
};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
};
#[test]
fn withdraw_test() {
    let mollusk = load_mollusk();
    let payer = Pubkey::new_unique();
    let (system_program, system_account) = program::keyed_account_for_system_program();
    let initial_balance = 100_000_000_0;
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

    let result = mollusk.process_and_validate_instruction(&initialize_ix, &accounts, &checks);

    //Deposit
    let updated_vault_pda = result
        .get_account(&vault_pda)
        .expect("failed to get the updated vault pda");
    let updated_payer_account = result
        .get_account(&payer)
        .expect("failed to get the updated payer account");
    let deposit_amount = LAMPORTS_PER_SOL / 2;
    log!("deposit_amount:{}", deposit_amount);
    let mut dp_data = vec![*Deposit::DISCRIMINATOR];
    dp_data.extend_from_slice(&deposit_amount.to_le_bytes());

    let deposit_accounts = vec![
        AccountMeta::new(payer, true),
        AccountMeta::new(vault_pda, false),
        AccountMeta::new_readonly(system_program, false),
    ];
    let deposit_ix = Instruction::new_with_bytes(ID, &dp_data, deposit_accounts);

    let deposit_accounts_state = vec![
        (payer, updated_payer_account.clone()),
        (vault_pda, updated_vault_pda.clone()),
        (system_program, system_account.clone()),
    ];
    let expected_payer_balance = updated_payer_account.lamports - deposit_amount;
    let expected_vault_balance = updated_vault_pda.lamports + deposit_amount;

    let deposit_checks = vec![
        Check::success(),
        Check::account(&payer)
            .lamports(expected_payer_balance)
            .build(),
        Check::account(&vault_pda)
            .lamports(expected_vault_balance)
            .owner(&ID)
            .build(),
    ];

    let withdraw_result = mollusk.process_and_validate_instruction(
        &deposit_ix,
        &deposit_accounts_state,
        &deposit_checks,
    );

    //withdraw
    let updated_vault_pda = withdraw_result
        .get_account(&vault_pda)
        .expect("failed to get the updated vault pda");
    let updated_payer_account = withdraw_result
        .get_account(&payer)
        .expect("failed to get the updated payer account");
    log!("vault balance:{}", updated_vault_pda.lamports);
    log!("payer balance:{}", updated_payer_account.lamports);
    let withdraw_amount = LAMPORTS_PER_SOL / 2;
    let mut withdraw_data = vec![*Withdraw::DISCRIMINATOR];
    withdraw_data.extend_from_slice(&withdraw_amount.to_le_bytes());

    let withdraw_accounts = vec![
        AccountMeta::new(payer, true),
        AccountMeta::new(vault_pda, false),
        AccountMeta::new(system_program, false),
    ];
    let withdraw_ix = Instruction::new_with_bytes(ID, &withdraw_data, withdraw_accounts);
    let withdraw_accounts_state = vec![
        (payer, updated_payer_account.clone()),
        (vault_pda, updated_vault_pda.clone()),
        (system_program, system_account.clone()),
    ];
    let expected_payer_balance = updated_payer_account.lamports + withdraw_amount;
    let expected_vault_balance = updated_vault_pda.lamports - withdraw_amount;
    let withdraw_checks = vec![
        Check::success(),
        Check::account(&payer)
            .lamports(expected_payer_balance)
            .build(),
        Check::account(&vault_pda)
            .lamports(expected_vault_balance)
            .owner(&ID)
            .build(),
    ];
    let result = mollusk.process_and_validate_instruction(
        &withdraw_ix,
        &withdraw_accounts_state,
        &withdraw_checks,
    );
    let updated_vault_pda = result
        .get_account(&vault_pda)
        .expect("failed to get the updated vault pda");
    let updated_payer_account = result
        .get_account(&payer)
        .expect("failed to get the updated payer account");
    log!("vault balance:{}", updated_vault_pda.lamports);
    log!("payer balance:{}", updated_payer_account.lamports);
}
