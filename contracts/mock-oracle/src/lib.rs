#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct MockOracle;

#[contractimpl]
impl MockOracle {
    pub fn init(_e: Env) {}

    pub fn verify_nft(_e: Env, _nft_contract: Address, _nft_id: u128) -> bool {
        true
    }

    // Escala 1 = 1:1; ajusta como quieras (evitamos floats).
    pub fn get_exchange_rate(_e: Env) -> i128 { 1 }
}
