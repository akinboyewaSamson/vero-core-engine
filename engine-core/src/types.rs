use soroban_sdk::{contracttype, Address, BytesN, Vec, Bytes};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateCommitment {
    pub prior_hash: BytesN<32>,
    pub current_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub id: u32,
    pub proposer: Address,
    pub description: Bytes,
    pub approvals: Vec<Address>,
    pub execution_ledger: u32,
    pub executed: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BreakerState {
    Normal,
    Tripped,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VoteConfiguration {
    pub total_voting_power: u128,
    pub quorum_threshold_bps: u32, // Stored in Basis Points (e.g., 6667 for 66.67%)
}
