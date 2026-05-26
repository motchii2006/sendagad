#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, Address, Env, Symbol,
};

const ESCROW_KEY: Symbol = symbol_short!("ESCROW");

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum EscrowStatus {
    Pending,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Escrow {
    pub sender:    Address,
    pub recipient: Address,
    pub token:     Address,
    pub amount:    i128,
    pub timeout:   u64,
    pub status:    EscrowStatus,
}

const EVT_LOCKED:   Symbol = symbol_short!("LOCKED");
const EVT_RELEASED: Symbol = symbol_short!("RELEASED");
const EVT_REFUNDED: Symbol = symbol_short!("REFUNDED");

#[contract]
pub struct SendAgadEscrow;

#[contractimpl]
impl SendAgadEscrow {
    pub fn lock(
        env:          Env,
        sender:       Address,
        recipient:    Address,
        token:        Address,
        amount:       i128,
        timeout_secs: u64,
    ) {
        sender.require_auth();
        assert!(amount > 0, "amount must be positive");

        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&sender, &env.current_contract_address(), &amount);

        let timeout = env.ledger().timestamp() + timeout_secs;

        let escrow = Escrow {
            sender:    sender.clone(),
            recipient: recipient.clone(),
            token:     token.clone(),
            amount,
            timeout,
            status:    EscrowStatus::Pending,
        };

        env.storage().instance().set(&ESCROW_KEY, &escrow);
        env.events().publish(
            (EVT_LOCKED,),
            (sender, recipient, token, amount, timeout),
        );
    }

    pub fn release(env: Env, caller: Address) {
        caller.require_auth();

        let mut escrow: Escrow = env
            .storage()
            .instance()
            .get(&ESCROW_KEY)
            .expect("no escrow found");

        assert!(escrow.status == EscrowStatus::Pending, "escrow is not pending");

        escrow.status = EscrowStatus::Released;
        env.storage().instance().set(&ESCROW_KEY, &escrow);

        let token_client = token::Client::new(&env, &escrow.token);
        token_client.transfer(
            &env.current_contract_address(),
            &escrow.recipient,
            &escrow.amount,
        );

        env.events().publish(
            (EVT_RELEASED,),
            (escrow.recipient, escrow.amount),
        );
    }

    pub fn refund(env: Env) {
        let mut escrow: Escrow = env
            .storage()
            .instance()
            .get(&ESCROW_KEY)
            .expect("no escrow found");

        assert!(escrow.status == EscrowStatus::Pending, "escrow is not pending");
        assert!(
            env.ledger().timestamp() >= escrow.timeout,
            "timeout has not elapsed yet"
        );

        escrow.status = EscrowStatus::Refunded;
        env.storage().instance().set(&ESCROW_KEY, &escrow);

        let token_client = token::Client::new(&env, &escrow.token);
        token_client.transfer(
            &env.current_contract_address(),
            &escrow.sender,
            &escrow.amount,
        );

        env.events().publish(
            (EVT_REFUNDED,),
            (escrow.sender, escrow.amount),
        );
    }

    pub fn get_escrow(env: Env) -> Escrow {
        env.storage()
            .instance()
            .get(&ESCROW_KEY)
            .expect("no escrow found")
    }
}

mod test;