#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short,
    Address, Env, Map, String,
};

#[derive(Clone)]
#[contracttype]
pub struct Allowance {
    pub amount: i128,
    pub expiration_ledger: u32,
}

#[derive(Clone, PartialEq, Eq)]
#[contracttype]
pub struct AllowanceKey {
    pub from: Address,
    pub spender: Address,
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Admin,
    Balances,    // Map<Address, i128>
    Allowances,  // Map<AllowanceKey, Allowance>
    Name,        // String
    Symbol,      // String
    Decimals,    // u32
    Total,       // i128
}

#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Error {
    AlreadyInit = 1,
    BadAmount   = 2,
    InsufficientBalance   = 3,
    InsufficientAllowance = 4,
}

#[contract]
pub struct Sep41Token;

#[contractimpl]
impl Sep41Token {
    // -------- Admin / metadata --------
    pub fn init(e: Env, admin: Address, name: String, symbol: String, decimals: u32) {
        let s = e.storage().instance();
        if s.has(&DataKey::Admin) { panic!("already initialized"); }
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Balances, &Map::<Address, i128>::new(&e));
        s.set(&DataKey::Allowances, &Map::<AllowanceKey, Allowance>::new(&e));
        s.set(&DataKey::Name, &name);
        s.set(&DataKey::Symbol, &symbol);
        s.set(&DataKey::Decimals, &decimals);
        s.set(&DataKey::Total, &0i128);
    }

    pub fn set_admin(e: Env, new_admin: Address) {
        let s = e.storage().instance();
        let admin: Address = s.get(&DataKey::Admin).unwrap();
        admin.require_auth();
        s.set(&DataKey::Admin, &new_admin);
    }

    pub fn mint(e: Env, to: Address, amount: i128) {
        if amount <= 0 { panic!("amount must be positive"); }
        let s = e.storage().instance();
        let admin: Address = s.get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut bals: Map<Address, i128> = s.get(&DataKey::Balances).unwrap();
        let prev = bals.get(to.clone()).unwrap_or(0);
        bals.set(to, prev + amount);
        s.set(&DataKey::Balances, &bals);

        let total: i128 = s.get(&DataKey::Total).unwrap();
        s.set(&DataKey::Total, &(total + amount));
    }

    // -------- SEP-41: metadata --------
    pub fn name(e: Env) -> String   { e.storage().instance().get(&DataKey::Name).unwrap() }
    pub fn symbol(e: Env) -> String { e.storage().instance().get(&DataKey::Symbol).unwrap() }
    pub fn decimals(e: Env) -> u32  { e.storage().instance().get(&DataKey::Decimals).unwrap() }

    // -------- SEP-41: lecturas --------
    pub fn balance(e: Env, id: Address) -> i128 {
        let s = e.storage().instance();
        let bals: Map<Address, i128> = s.get(&DataKey::Balances).unwrap();
        bals.get(id).unwrap_or(0)
    }

    pub fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        let s = e.storage().instance();
        let alls: Map<AllowanceKey, Allowance> = s.get(&DataKey::Allowances).unwrap();
        match alls.get(AllowanceKey { from, spender }) {
            None => 0,
            Some(a) => {
                let now = e.ledger().sequence();
                if a.expiration_ledger < now { 0 } else { a.amount }
            }
        }
    }

    // -------- SEP-41: approvals --------
    pub fn approve(e: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth();
        if amount < 0 { panic!("amount must be >= 0"); }
        let now = e.ledger().sequence();
        if amount > 0 && expiration_ledger < now { panic!("expiration in past"); }

        let s = e.storage().instance();
        let mut alls: Map<AllowanceKey, Allowance> = s.get(&DataKey::Allowances).unwrap();
        alls.set(
            AllowanceKey { from: from.clone(), spender: spender.clone() },
            Allowance { amount, expiration_ledger },
        );
        s.set(&DataKey::Allowances, &alls);

        e.events().publish((symbol_short!("approve"), from, spender), (amount, expiration_ledger));
    }

    // -------- SEP-41: transfers --------
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        Self::do_transfer(&e, from, to, amount);
    }

    pub fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        if amount <= 0 { panic!("amount must be positive"); }

        let s = e.storage().instance();
        let mut alls: Map<AllowanceKey, Allowance> = s.get(&DataKey::Allowances).unwrap();
        let key = AllowanceKey { from: from.clone(), spender: spender.clone() };
        let mut a = alls.get(key.clone()).unwrap_or(Allowance { amount: 0, expiration_ledger: 0 });
        let now = e.ledger().sequence();
        if a.expiration_ledger < now || a.amount < amount { panic!("insufficient allowance"); }
        a.amount -= amount;
        alls.set(key, a);
        s.set(&DataKey::Allowances, &alls);

        Self::do_transfer(&e, from, to, amount);
    }

    fn do_transfer(e: &Env, from: Address, to: Address, amount: i128) {
        if amount <= 0 { panic!("amount must be positive"); }
        if from == to { return; }

        let s = e.storage().instance();
        let mut bals: Map<Address, i128> = s.get(&DataKey::Balances).unwrap();
        let fb = bals.get(from.clone()).unwrap_or(0);
        if fb < amount { panic!("insufficient balance"); }
        bals.set(from.clone(), fb - amount);
        let tb = bals.get(to.clone()).unwrap_or(0);
        bals.set(to.clone(), tb + amount);
        s.set(&DataKey::Balances, &bals);

        e.events().publish((symbol_short!("transfer"), from, to), amount);
    }

    // -------- SEP-41: burns --------
    pub fn burn(e: Env, from: Address, amount: i128) {
        from.require_auth();
        Self::do_burn(&e, from, amount);
    }

    pub fn burn_from(e: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        if amount <= 0 { panic!("amount must be positive"); }

        let s = e.storage().instance();
        let mut alls: Map<AllowanceKey, Allowance> = s.get(&DataKey::Allowances).unwrap();
        let key = AllowanceKey { from: from.clone(), spender: spender.clone() };
        let mut a = alls.get(key.clone()).unwrap_or(Allowance { amount: 0, expiration_ledger: 0 });
        let now = e.ledger().sequence();
        if a.expiration_ledger < now || a.amount < amount { panic!("insufficient allowance"); }
        a.amount -= amount;
        alls.set(key, a);
        s.set(&DataKey::Allowances, &alls);

        Self::do_burn(&e, from, amount);
    }

    fn do_burn(e: &Env, from: Address, amount: i128) {
        if amount <= 0 { panic!("amount must be positive"); }
        let s = e.storage().instance();
        let mut bals: Map<Address, i128> = s.get(&DataKey::Balances).unwrap();
        let fb = bals.get(from.clone()).unwrap_or(0);
        if fb < amount { panic!("insufficient balance"); }
        bals.set(from.clone(), fb - amount);
        s.set(&DataKey::Balances, &bals);

        let total: i128 = s.get(&DataKey::Total).unwrap();
        s.set(&DataKey::Total, &(total - amount));

        e.events().publish((symbol_short!("burn"), from), amount);
    }
}
