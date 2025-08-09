#![no_std]
use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype,
    Address, Env, Map,
    token::TokenClient, // Interfaz estándar SEP-41
};

#[derive(Clone)]
#[contracttype]
pub struct Loan {
    pub borrower: Address,
    pub amount: i128,      // Monto solicitado (referencia lógica en USDC)
    pub interest_rate: u32,
    pub status: u32,       // 0:Active, 1:Paid, 2:Default
}

#[derive(Clone)]
#[contracttype]
pub struct Cfg {
    pub usdc_sac: Address, // contrato del token USDC mock (SEP-41)
    pub sol_sac: Address,  // contrato del token SOL mock (SEP-41)
    pub nft: Address,
    pub oracle: Address,
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Admin,
    Cfg,
    Next,   // u32 loan_id incremental
    Loans,  // Map<u32, Loan>
}

#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Error {
    AlreadyInit = 1,
}

#[contractclient(name = "CertClient")]
pub trait CertificateNftIface {
    fn get_discount(e: Env, token_id: u128) -> u32;
}

#[contractclient(name = "OracleClient")]
pub trait OracleIface {
    fn verify_nft(e: Env, nft_contract: Address, nft_id: u128) -> bool;
    fn get_exchange_rate(e: Env) -> i128;
}

#[contract]
pub struct YanapayLending;

#[contractimpl]
impl YanapayLending {
    pub fn init(e: Env, admin: Address, usdc_sac: Address, sol_sac: Address, nft: Address, oracle: Address) {
        let s = e.storage().instance();
        if s.has(&DataKey::Admin) { panic!("already initialized"); }
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Cfg, &Cfg { usdc_sac, sol_sac, nft, oracle });
        s.set(&DataKey::Next, &0u32);
        s.set(&DataKey::Loans, &Map::<u32, Loan>::new(&e));
    }

    /// borrower ahora es parámetro (22.x no tiene Env::invoker()).
    /// El contrato desembolsa SOL mock (SEP-41) desde su propio balance (pre-fondeado).
    pub fn request_loan(e: Env, borrower: Address, amount: i128, _duration_months: u32, nft_id: u128) -> u32 {
        borrower.require_auth();
        if amount <= 0 { panic!("amount must be > 0"); }

        let s = e.storage().instance();
        let cfg: Cfg = s.get(&DataKey::Cfg).unwrap();

        // 1) Verificar NFT por oracle (mock)
        let ok = OracleClient::new(&e, &cfg.oracle).verify_nft(&cfg.nft, &nft_id);
        if !ok { panic!("nft not verified"); }

        // 2) Descuento por NFT
        let discount = CertClient::new(&e, &cfg.nft).get_discount(&nft_id);
        let mut rate = 15i32 - (discount as i32);
        if rate < 0 { rate = 0; }
        let final_rate = rate as u32;

        // 3) (Opcional) tasa de cambio mock (no usada en el desembolso)
        let _ex = OracleClient::new(&e, &cfg.oracle).get_exchange_rate();

        // 4) Transferir SOL mock (SEP-41) desde el contrato hacia el borrower
        let me = e.current_contract_address();
        TokenClient::new(&e, &cfg.sol_sac).transfer(&me, &borrower, &amount);

        // 5) Registrar préstamo
        let mut next: u32 = s.get(&DataKey::Next).unwrap();
        let id = next;
        next += 1;
        s.set(&DataKey::Next, &next);

        let mut loans: Map<u32, Loan> = s.get(&DataKey::Loans).unwrap();
        loans.set(id, Loan { borrower, amount, interest_rate: final_rate, status: 0 });
        s.set(&DataKey::Loans, &loans);

        id
    }

    pub fn get_loan(e: Env, loan_id: u32) -> Loan {
        let s = e.storage().instance();
        let loans: Map<u32, Loan> = s.get(&DataKey::Loans).unwrap();
        loans.get(loan_id).unwrap_or_else(|| panic!("no such loan"))
    }

    pub fn repay_loan(_e: Env, _loan_id: u32, _amount: i128) {
        // TODO: implementar pagos y cierre
        unimplemented!();
    }
}
