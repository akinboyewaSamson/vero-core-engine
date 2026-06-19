use soroban_sdk::{Env, Address, Symbol, Vec};
use crate::types::{SpendProposal, TreasuryConfig};

const TREASURY_CONFIG_KEY: Symbol = Symbol::from_str("TREAS_CONF");

pub fn init_treasury_config(env: &Env, budget_cap: i128) {
    let config = TreasuryConfig {
        budget_cap,
        current_spent: 0,
    };
    env.storage().instance().set(&TREASURY_CONFIG_KEY, &config);
}

pub fn vote_and_execute_spend(
    env: Env, 
    proposer: Address, 
    proposal: SpendProposal, 
    voters: Vec<Address>,
    threshold: u32
) {
    proposer.require_auth();
    
    let mut config: TreasuryConfig = env.storage().instance().get(&TREASURY_CONFIG_KEY)
        .unwrap_or_else(|| panic!("Treasury not initialized"));
        
    if config.current_spent + proposal.amount > config.budget_cap {
        panic!("Spend exceeds budget cap allocation rules");
    }

    let mut valid_votes = 0;
    for voter in voters.iter() {
        voter.require_auth();
        valid_votes += 1;
    }

    if valid_votes < threshold {
        panic!("Insufficient signatures for treasury spend approval");
    }

    config.current_spent += proposal.amount;
    env.storage().instance().set(&TREASURY_CONFIG_KEY, &config);

    env.events().publish(
        (Symbol::from_str("treasury_spend"), proposal.recipient),
        proposal.amount,
    );
}
