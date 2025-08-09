#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    Address, Env, Map, Symbol,
};

#[derive(Clone)]
#[contracttype]
pub struct Metadata {
    pub level: Symbol,   // Basico | Intermedio | Avanzado
    pub score: u32,      // 0..100
    pub issuer: Address, // universidad / emisor
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Admin,
    Next,   // u128 incremental
    Owners, // Map<u128, Address>
    Metas,  // Map<u128, Metadata>
}

#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Error {
    AlreadyInit = 1,
    NotFound = 2,
    NotOwner = 3,
}

#[contract]
pub struct CertificateNft;

#[contractimpl]
impl CertificateNft {
    pub fn init(e: Env, admin: Address) {
        let s = e.storage().instance();
        if s.has(&DataKey::Admin) {
            panic!("already initialized");
        }
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Next, &0u128);
        s.set(&DataKey::Owners, &Map::<u128, Address>::new(&e));
        s.set(&DataKey::Metas, &Map::<u128, Metadata>::new(&e));
    }

    pub fn mint(e: Env, to: Address, meta: Metadata) -> u128 {
        let s = e.storage().instance();

        let admin: Address = s.get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut next: u128 = s.get(&DataKey::Next).unwrap();
        let id = next;
        next += 1;
        s.set(&DataKey::Next, &next);

        let mut owners: Map<u128, Address> = s.get(&DataKey::Owners).unwrap();
        owners.set(id, to);
        s.set(&DataKey::Owners, &owners);

        let mut metas: Map<u128, Metadata> = s.get(&DataKey::Metas).unwrap();
        metas.set(id, meta);
        s.set(&DataKey::Metas, &metas);

        id
    }

    pub fn transfer(e: Env, from: Address, to: Address, token_id: u128) {
        from.require_auth();
        let s = e.storage().instance();

        let mut owners: Map<u128, Address> = s.get(&DataKey::Owners).unwrap();
        let cur = owners.get(token_id).unwrap_or_else(|| panic!("no such nft"));
        if cur != from {
            panic!("not owner");
        }
        owners.set(token_id, to);
        s.set(&DataKey::Owners, &owners);
    }

    pub fn owner_of(e: Env, token_id: u128) -> Address {
        let s = e.storage().instance();
        let owners: Map<u128, Address> = s.get(&DataKey::Owners).unwrap();
        owners.get(token_id).unwrap_or_else(|| panic!("no such nft"))
    }

    pub fn get_metadata(e: Env, token_id: u128) -> Metadata {
        let s = e.storage().instance();
        let metas: Map<u128, Metadata> = s.get(&DataKey::Metas).unwrap();
        metas.get(token_id).unwrap_or_else(|| panic!("no meta"))
    }

    pub fn get_discount(e: Env, token_id: u128) -> u32 {
        let m = Self::get_metadata(e.clone(), token_id);
        let basico     = Symbol::new(&e, "Basico");
        let intermedio = Symbol::new(&e, "Intermedio");
        let avanzado   = Symbol::new(&e, "Avanzado");

        if m.level == basico { 2 }
        else if m.level == intermedio { 4 }
        else if m.level == avanzado { 7 }
        else { 0 }
    }
}
