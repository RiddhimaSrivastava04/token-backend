use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct TokenMetadata {
    pub name: String,
    pub symbol: String,
    pub total_supply: u128,
    pub admin_id: String,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Ledger {
    pub balances: HashMap<String, u128>, // user_id -> balance
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub metadata: TokenMetadata,
    pub ledger: Ledger,
}

// Requests from the UI
#[derive(Deserialize)]
pub struct TransferReq {
    pub from_id: String,
    pub to_id: String,
    pub amount: u128,
}

#[derive(Deserialize)]
pub struct MintReq {
    pub admin_id: String,
    pub admin_secret: String,
    pub to_id: String,
    pub amount: u128,
}

// Responses to the UI
#[derive(Serialize)]
pub struct MetadataResp {
    pub name: String,
    pub symbol: String,
    pub total_supply: u128,
    pub admin_id_masked: String,
}

#[derive(Serialize)]
pub struct BalanceResp {
    pub user_id: String,
    pub balance: u128,
}

#[derive(Serialize)]
pub struct HoldersResp {
    pub holders: Vec<(String, u128)>,
}

#[derive(Serialize)]
pub struct OkResp {
    pub ok: bool,
    pub message: String,
}
