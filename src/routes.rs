use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
    http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use serde_json::json;
use std::env;

use crate::models::{
    BalanceResp, HoldersResp, MetadataResp, MintReq, OkResp, TransferReq,
};
use crate::state::AppState;

pub fn app_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    Router::new()
        .route("/token/metadata", get(get_metadata))
        .route("/token/total-supply", get(get_total_supply))
        .route("/balance/{user_id}", get(get_balance))
        .route("/transfer", post(post_transfer))
        .route("/mint", post(post_mint))
        .route("/holders", get(get_holders))
        .with_state(state)
        .layer(cors)
}

async fn get_metadata(State(state): State<AppState>) -> Json<MetadataResp> {
    let md = state.get_metadata().await;
    Json(MetadataResp {
        name: md.name,
        symbol: md.symbol,
        total_supply: md.total_supply,
        admin_id_masked: format!("{}***", &md.admin_id.chars().take(3).collect::<String>()),
    })
}

async fn get_total_supply(State(state): State<AppState>) -> Json<serde_json::Value> {
    let ts = state.get_total_supply().await;
    Json(json!({ "total_supply": ts }))
}

async fn get_balance(State(state): State<AppState>, Path(user_id): Path<String>) -> Json<BalanceResp> {
    let bal = state.get_balance(&user_id).await;
    Json(BalanceResp { user_id, balance: bal })
}

async fn post_transfer(State(state): State<AppState>, Json(req): Json<TransferReq>) -> (axum::http::StatusCode, Json<OkResp>) {
    match state.transfer(&req.from_id, &req.to_id, req.amount).await {
        Ok(_) => (axum::http::StatusCode::OK, Json(OkResp { ok: true, message: "Transfer successful".into() })),
        Err(e) => (axum::http::StatusCode::BAD_REQUEST, Json(OkResp { ok: false, message: e })),
    }
}

async fn post_mint(State(state): State<AppState>, Json(req): Json<MintReq>) -> (axum::http::StatusCode, Json<OkResp>) {
    let admin_secret = env::var("ADMIN_SECRET").unwrap_or_default();
    if req.admin_secret != admin_secret {
        return (axum::http::StatusCode::UNAUTHORIZED, Json(OkResp { ok: false, message: "Invalid admin secret".into() }));
    }
    match state.mint(&req.admin_id, &req.to_id, req.amount).await {
        Ok(_) => (axum::http::StatusCode::OK, Json(OkResp { ok: true, message: format!("Minted {} tokens to {}", req.amount, req.to_id) })),
        Err(e) => (axum::http::StatusCode::BAD_REQUEST, Json(OkResp { ok: false, message: e })),
    }
}

async fn get_holders(State(state): State<AppState>) -> Json<HoldersResp> {
    let list = state.list_holders().await;
    Json(HoldersResp { holders: list })
}

