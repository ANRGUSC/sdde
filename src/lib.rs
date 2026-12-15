#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone)]
struct Escrow {
    buyer: Address,
    seller: Address,
    asset: Address,
    price: i128,
    deposit: i128,
    buyer_funded: bool,
    seller_funded: bool,
    settled: bool,
}

#[contracttype]
enum Key {
    Escrow,
}

fn load(env: &Env) -> Escrow {
    env.storage().instance().get(&Key::Escrow).expect("missing escrow")
}

fn save(env: &Env, data: &Escrow) {
    env.storage().instance().set(&Key::Escrow, data);
}

fn fund(env: Env, buyer_side: bool) {
    let mut d = load(&env);
    assert!(!d.settled, "already settled");
    let actor = if buyer_side {
        assert!(!d.buyer_funded, "already funded");
        d.buyer_funded = true;
        &d.buyer
    } else {
        assert!(!d.seller_funded, "already funded");
        d.seller_funded = true;
        &d.seller
    };
    actor.require_auth();
    save(&env, &d);
    token::Client::new(&env, &d.asset).transfer(actor, &env.current_contract_address(), &d.deposit);
}

#[contract]
pub struct DualDepositEscrow;

#[contractimpl]
impl DualDepositEscrow {
    pub fn __constructor(env: Env, buyer: Address, seller: Address, asset: Address, price: i128, deposit: i128) {
        assert!(buyer != seller, "distinct parties required");
        assert!(price >= 0 && deposit > price && deposit.checked_mul(2).is_some(), "invalid amounts");
        save(&env, &Escrow { buyer, seller, asset, price, deposit, buyer_funded: false, seller_funded: false, settled: false });
    }

    pub fn buyer_deposit(env: Env) {
        fund(env, true);
    }

    pub fn seller_deposit(env: Env) {
        fund(env, false);
    }

    pub fn approve(env: Env) {
        let mut d = load(&env);
        d.buyer.require_auth();
        assert!(d.buyer_funded && d.seller_funded && !d.settled, "not ready to settle");
        d.settled = true;
        save(&env, &d);
        let escrow = env.current_contract_address();
        let token = token::Client::new(&env, &d.asset);
        token.transfer(&escrow, &d.seller, &(d.price + d.deposit));
        token.transfer(&escrow, &d.buyer, &(d.deposit - d.price));
    }

    pub fn status(env: Env) -> (bool, bool, bool) {
        let d = load(&env);
        (d.buyer_funded, d.seller_funded, d.settled)
    }
}

#[cfg(test)]
mod test {
    extern crate std;
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn check_both_orders(wasm: Option<&[u8]>) {
        for seller_first in [false, true] {
            let env = Env::default();
            env.mock_all_auths();
            let buyer = Address::generate(&env);
            let seller = Address::generate(&env);
            let admin = Address::generate(&env);
            let asset = env.register_stellar_asset_contract_v2(admin).address();
            let issuer = token::StellarAssetClient::new(&env, &asset);
            issuer.mint(&buyer, &5);
            issuer.mint(&seller, &5);
            let args = (&buyer, &seller, &asset, 2_i128, 5_i128);
            let addr = match wasm {
                Some(bytes) => env.register(bytes, args),
                None => env.register(DualDepositEscrow, args),
            };
            let escrow = DualDepositEscrowClient::new(&env, &addr);
            let asset = token::Client::new(&env, &asset);
            assert_eq!(escrow.status(), (false, false, false));
            assert!(escrow.try_approve().is_err());
            if seller_first { escrow.seller_deposit(); } else { escrow.buyer_deposit(); }
            assert_eq!(asset.balance(&addr), 5);
            assert!(escrow.try_approve().is_err());
            if seller_first {
                assert!(escrow.try_seller_deposit().is_err());
                escrow.buyer_deposit();
            } else {
                assert!(escrow.try_buyer_deposit().is_err());
                escrow.seller_deposit();
            }
            assert_eq!(asset.balance(&addr), 10);
            escrow.approve();
            assert_eq!(escrow.status(), (true, true, true));
            assert_eq!((asset.balance(&buyer), asset.balance(&seller), asset.balance(&addr)), (3, 7, 0));
            assert!(escrow.try_approve().is_err());
        }
    }
    #[test]
    fn both_funding_orders_preserve_intended_settlement() {
        check_both_orders(None);
    }

    #[test]
    #[ignore = "set DDE_WASM to the built artifact and select this test explicitly"]
    fn both_funding_orders_in_compiled_wasm() {
        let path = std::env::var("DDE_WASM").expect("DDE_WASM must point to compiled Wasm");
        let bytes = std::fs::read(path).expect("read compiled Wasm");
        check_both_orders(Some(bytes.as_slice()));
    }

}
