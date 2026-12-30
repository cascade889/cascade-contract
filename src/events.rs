//! Versioned settlement events. See `docs/events.md` for the wire layout.

use soroban_sdk::{contractevent, Address, BytesN};

/// Event schema version carried in every payload.
pub const EVENT_VERSION: u32 = 1;

/// Topics: `"cascade_funded"`, `plan_id`.
#[contractevent(topics = ["cascade_funded"])]
pub struct Funded {
    #[topic]
    pub plan_id: BytesN<32>,
    pub version: u32,
    pub payer: Address,
    pub total: i128,
    pub recipients: u32,
}

/// Topics: `"cascade_claimed"`, `plan_id`, `recipient`.
#[contractevent(topics = ["cascade_claimed"])]
pub struct Claimed {
    #[topic]
    pub plan_id: BytesN<32>,
    #[topic]
    pub recipient: Address,
    pub version: u32,
    pub amount: i128,
}
