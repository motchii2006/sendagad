#![cfg(test)]

extern crate std;

use soroban_sdk::{
    testutils::{Address as _, Ledger, LedgerInfo},
    token, Address, Env,
};

use crate::{SendAgadEscrow, SendAgadEscrowClient};

struct TestEnv {
    env:       Env,
    contract:  Address,
    token:     Address,
    sender:    Address,
    recipient: Address,
}

fn setup() -> TestEnv {
    let env = Env::default();
    env.mock_all_auths();

    let contract = env.register_contract(None, SendAgadEscrow);

    let token_admin = Address::generate(&env);
    let token = env.register_stellar_asset_contract(token_admin.clone());

    let sender    = Address::generate(&env);
    let recipient = Address::generate(&env);

    let token_admin_client = token::StellarAssetClient::new(&env, &token);
    token_admin_client.mint(&sender, &10_000_000_000);

    TestEnv { env, contract, token, sender, recipient }
}

fn amount_usdc(usdc: i128) -> i128 {
    usdc * 10_000_000
}

#[test]
fn test_lock_and_release() {
    let t = setup();
    let client = SendAgadEscrowClient::new(&t.env, &t.contract);
    let token_client = token::Client::new(&t.env, &t.token);

    let amount = amount_usdc(15);

    client.lock(&t.sender, &t.recipient, &t.token, &amount, &60);

    assert_eq!(token_client.balance(&t.contract), amount);

    client.release(&t.sender);

    assert_eq!(token_client.balance(&t.recipient), amount);
    assert_eq!(token_client.balance(&t.contract), 0);
}

#[test]
fn test_refund_after_timeout() {
    let t = setup();
    let client = SendAgadEscrowClient::new(&t.env, &t.contract);
    let token_client = token::Client::new(&t.env, &t.token);

    let amount = amount_usdc(15);
    let initial_balance = token_client.balance(&t.sender);

    client.lock(&t.sender, &t.recipient, &t.token, &amount, &60);

    t.env.ledger().set(LedgerInfo {
        timestamp: t.env.ledger().timestamp() + 61,
        ..t.env.ledger().get()
    });

    client.refund();

    assert_eq!(token_client.balance(&t.sender), initial_balance);
}

#[test]
#[should_panic(expected = "timeout has not elapsed yet")]
fn test_refund_before_timeout_panics() {
    let t = setup();
    let client = SendAgadEscrowClient::new(&t.env, &t.contract);
    client.lock(&t.sender, &t.recipient, &t.token, &amount_usdc(15), &60);
    client.refund();
}

#[test]
#[should_panic(expected = "escrow is not pending")]
fn test_double_release_panics() {
    let t = setup();
    let client = SendAgadEscrowClient::new(&t.env, &t.contract);
    client.lock(&t.sender, &t.recipient, &t.token, &amount_usdc(15), &60);
    client.release(&t.sender);
    client.release(&t.sender);
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_zero_amount_rejected() {
    let t = setup();
    let client = SendAgadEscrowClient::new(&t.env, &t.contract);
    client.lock(&t.sender, &t.recipient, &t.token, &0, &60);
}