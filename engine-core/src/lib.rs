#![no_std]
#![allow(unexpected_cfgs)]

use core::clone::Clone;

pub mod types;
use crate::types::{Proposal, ProposalAction};

use soroban_sdk::{contract, contractimpl, Env, Address, Vec, Symbol, token};

const BUDGET_CAP: i128 = 10_000_000_000; 
const TIME_LOCK_LEDGERS: u32 = 720;       
const VOTING_WINDOW_LEDGERS: u32 = 14400; // Enforced constraint: ~24-hour block height window

#[contract]
pub struct Governance;

#[contractimpl]
impl Governance {
    pub fn propose(env: Env, proposer: Address, action: ProposalAction) -> u64 {
        proposer.require_auth();

        if let ProposalAction::TreasurySpend(_, amount, _) = &action {
            if *amount <= 0 {
                panic!("Spend amount must be positive");
            }
            if *amount > BUDGET_CAP {
                panic!("Exceeds protocol budget cap ceiling");
            }
        }

        let current_ledger = env.ledger().sequence();
        let mut proposal_id: u64 = env.storage().instance().get(&Symbol::new(&env, "prop_id")).unwrap_or(0);
        proposal_id += 1;
        env.storage().instance().set(&Symbol::new(&env, "prop_id"), &proposal_id);

        let proposal = Proposal {
            id: proposal_id,
            action,
            approvals: 0,
            creation_ledger: current_ledger,
            voting_deadline: current_ledger + VOTING_WINDOW_LEDGERS, // Calculated voting deadline
            executed: false,
        };

        env.storage().persistent().set(&proposal_id, &proposal);
        env.events().publish((Symbol::new(&env, "proposal_created"), proposal_id), ());

        proposal_id
    }

    pub fn approve(env: Env, signer: Address, proposal_id: u64) {
        signer.require_auth();
        
        let signers: Vec<Address> = env.storage().instance().get(&Symbol::new(&env, "signers")).unwrap_or_else(|| panic!("Signer set not initialized"));
        if !signers.contains(&signer) {
            panic!("Unauthorized signer");
        }

        let mut proposal: Proposal = env.storage().persistent().get(&proposal_id).unwrap_or_else(|| panic!("Proposal not found"));
        if proposal.executed {
            panic!("Proposal already executed");
        }

        // Technical Requirement: Block height time bound check
        let current_ledger = env.ledger().sequence();
        if current_ledger > proposal.voting_deadline {
            panic!("Voting window has closed for this proposal");
        }

        let vote_key = (Symbol::new(&env, "voted"), proposal_id, signer.clone());
        if env.storage().temporary().has(&vote_key) {
            panic!("Signer has already approved this proposal");
        }
        env.storage().temporary().set(&vote_key, &true);

        proposal.approvals += 1;
        env.storage().persistent().set(&proposal_id, &proposal);
    }

    pub fn execute(env: Env, proposal_id: u64) {
        let mut proposal: Proposal = env.storage().persistent().get(&proposal_id).unwrap_or_else(|| panic!("Proposal not found"));
        
        if proposal.executed {
            panic!("Proposal already executed");
        }

        let threshold: u32 = env.storage().instance().get(&Symbol::new(&env, "threshold")).unwrap_or(3);
        if proposal.approvals < threshold {
            panic!("Insufficient threshold approvals reached");
        }

        let current_ledger = env.ledger().sequence();
        if current_ledger < proposal.creation_ledger + TIME_LOCK_LEDGERS {
            panic!("Proposal is still inside the time-lock window");
        }

        match &proposal.action {
            ProposalAction::TreasurySpend(to, amount, asset) => {
                let token_client = token::Client::new(&env, asset);
                token_client.transfer(&env.current_contract_address(), to, amount);
                env.events().publish((Symbol::new(&env, "treasury_spent"), to.clone()), *amount);
            },
            ProposalAction::GenericContractCall => {}
        }

        proposal.executed = true;
        env.storage().persistent().set(&proposal_id, &proposal);
    }
}
