use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalAction {
    GenericContractCall,
    TreasurySpend(Address, i128, Address), // Tuple layout: (to, amount, asset)
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Proposal {
    pub id: u64,
    pub action: ProposalAction,
    pub approvals: u32,
    pub creation_ledger: u32,
    pub executed: bool,
}
