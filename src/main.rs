mod models;
mod routes;
mod state;

use axum::serve;
use routes::app_router;
use state::AppState;
use std::net::SocketAddr;
use dotenvy::dotenv;
use std::env;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    let state = AppState::new().await?;
    let app = app_router(state);

    let port: u16 = env::var("PORT").unwrap_or_else(|_| "3000".into()).parse().unwrap_or(3000);
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    println!("Backend listening on http://{}", addr);

    let listener = TcpListener::bind(addr).await?;
    serve(listener, app).await?;
    Ok(())
}
