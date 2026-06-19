use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalAction {
    GenericContractCall,
    TreasurySpend(Address, i128, Address),
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Proposal {
    pub id: u64,
    pub action: ProposalAction,
    pub approvals: u32,
    pub creation_ledger: u32,
    pub voting_deadline: u32, // Added: The ledger sequence when voting strictly closes
    pub executed: bool,
}
