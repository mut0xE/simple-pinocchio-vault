use mollusk_svm::Mollusk;
use solana_sdk::pubkey::Pubkey;
pub const ID: Pubkey = solana_sdk::pubkey!("Aefts3sGZdnqBDxSD5r2mWkoHhGRjeeQ1NEah1fk9grj");

pub fn load_mollusk() -> Mollusk {
    Mollusk::new(&ID, "target/deploy/simple_pinocchio")
}
