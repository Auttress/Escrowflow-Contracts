#![no_std]

use soroban_sdk::{contractimpl, contracttype, symbol, Env, Address, Symbol};

#[derive(Clone)]
#[contracttype]
pub enum EscrowStatus {
    Open,
    Disputed,
    Completed,
    Refunded,
}

#[derive(Clone)]
#[contracttype]
pub struct Escrow {
    client: Address,
    freelancer: Address,
    arbiter: Address,
    stablecoin: Address,
    amount: i128,
    status: EscrowStatus,
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Escrow(Symbol),
}

pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    pub fn create_escrow(
        env: Env,
        escrow_id: Symbol,
        client: Address,
        freelancer: Address,
        arbiter: Address,
        stablecoin: Address,
        amount: i128,
    ) {
        let escrow = Escrow {
            client: client.clone(),
            freelancer: freelancer.clone(),
            arbiter: arbiter.clone(),
            stablecoin: stablecoin.clone(),
            amount,
            status: EscrowStatus::Open,
        };

        let key = DataKey::Escrow(escrow_id.clone());
        assert!(!env.storage().has(&key), "Escrow already exists");
        env.storage().set(&key, &escrow);
    }

    pub fn release_milestone(env: Env, escrow_id: Symbol, caller: Address) {
        let key = DataKey::Escrow(escrow_id.clone());
        let mut escrow: Escrow = env.storage().get(&key).expect("Escrow not found");

        assert!(escrow.status == EscrowStatus::Open, "Escrow is not open");
        assert!(caller == escrow.client || caller == escrow.arbiter, "Unauthorized release");

        // TODO: Add token transfer logic for stablecoin release.
        escrow.status = EscrowStatus::Completed;
        env.storage().set(&key, &escrow);
    }

    pub fn refund(env: Env, escrow_id: Symbol, caller: Address) {
        let key = DataKey::Escrow(escrow_id.clone());
        let mut escrow: Escrow = env.storage().get(&key).expect("Escrow not found");

        assert!(escrow.status == EscrowStatus::Open || escrow.status == EscrowStatus::Disputed, "Refund not allowed");
        assert!(caller == escrow.client || caller == escrow.arbiter, "Unauthorized refund");

        // TODO: Add token transfer logic for stablecoin refund.
        escrow.status = EscrowStatus::Refunded;
        env.storage().set(&key, &escrow);
    }

    pub fn open_dispute(env: Env, escrow_id: Symbol, caller: Address, reason: Symbol) {
        let key = DataKey::Escrow(escrow_id.clone());
        let mut escrow: Escrow = env.storage().get(&key).expect("Escrow not found");

        assert!(escrow.status == EscrowStatus::Open, "Dispute can only be opened on open escrows");
        assert!(caller == escrow.client || caller == escrow.freelancer, "Unauthorized dispute");

        env.storage().set(&DataKey::Escrow(escrow_id.clone()), &escrow);
        env.storage().set(&symbol!("dispute_reason"), &reason);
        escrow.status = EscrowStatus::Disputed;
        env.storage().set(&key, &escrow);
    }

    pub fn resolve_dispute(env: Env, escrow_id: Symbol, approved: bool, caller: Address) {
        let key = DataKey::Escrow(escrow_id.clone());
        let mut escrow: Escrow = env.storage().get(&key).expect("Escrow not found");

        assert!(escrow.status == EscrowStatus::Disputed, "No active dispute");
        assert!(caller == escrow.arbiter, "Only arbiter can resolve dispute");

        escrow.status = if approved {
            EscrowStatus::Completed
        } else {
            EscrowStatus::Refunded
        };

        env.storage().set(&key, &escrow);
    }
}
