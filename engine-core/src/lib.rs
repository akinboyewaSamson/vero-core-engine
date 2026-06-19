#![no_std]
pub mod types;
pub mod audit;
pub mod governance;
pub mod circuit_breaker;

#[cfg(test)] 
mod governance_test;

use soroban_sdk::{contract, contractimpl, Env, Address, Bytes, BytesN};
use types::{StateCommitment, Proposal};

#[contract]
pub struct VeroCoreEngine;

#[contractimpl]
impl VeroCoreEngine {
    pub fn validate_transition(env: Env, commitment: StateCommitment, payload: Bytes) {
        audit::validate_transition(env, commitment, payload);
    }

    pub fn propose(env: Env, proposal: Proposal) -> u32 {
        governance::propose(env, proposal)
    }

    pub fn approve(env: Env, signer: Address, proposal_id: u32) {
        governance::approve(env, signer, proposal_id);
    }

    pub fn execute(env: Env, proposal_id: u32) -> Proposal {
        governance::execute(env, proposal_id)
    }

    pub fn trip(env: Env, guardian: Address) {
        circuit_breaker::trip(env, guardian);
    }

    pub fn reset(env: Env, guardian: Address) {
        circuit_breaker::reset(env, guardian);
    }
}
