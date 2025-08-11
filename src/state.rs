use crate::models::{Ledger, Snapshot, TokenMetadata};
use dotenvy::dotenv;
use std::{env, fs};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub snapshot_file: String,
    inner: Arc<RwLock<Snapshot>>,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        dotenv().ok();

        let name = env::var("TOKEN_NAME").unwrap_or_else(|_| "MyToken".into());
        let symbol = env::var("TOKEN_SYMBOL").unwrap_or_else(|_| "MTK".into());
        let admin_id = env::var("ADMIN_ID").unwrap_or_else(|_| "admin".into());
        let initial_supply: u128 = env::var("INITIAL_SUPPLY")
            .unwrap_or_else(|_| "1000000".into())
            .parse()
            .unwrap_or(1_000_000);
        let snapshot_file = env::var("SNAPSHOT_FILE").unwrap_or_else(|_| "state.json".into());

        let snapshot = if Path::new(&snapshot_file).exists() {
            let data = fs::read_to_string(&snapshot_file)?;
            serde_json::from_str::<Snapshot>(&data)?
        } else {
            let mut ledger = Ledger::default();
            ledger.balances.insert(admin_id.clone(), initial_supply);
            let metadata = TokenMetadata {
                name,
                symbol,
                total_supply: initial_supply,
                admin_id,
            };
            Snapshot { metadata, ledger }
        };

        Ok(Self {
            snapshot_file,
            inner: Arc::new(RwLock::new(snapshot)),
        })
    }

    pub async fn save(&self) -> anyhow::Result<()> {
        let snap = self.inner.read().await;
        let data = serde_json::to_string_pretty(&*snap)?;
        fs::write(&self.snapshot_file, data)?;
        Ok(())
    }

    pub async fn get_metadata(&self) -> TokenMetadata {
        self.inner.read().await.metadata.clone()
    }

    pub async fn get_total_supply(&self) -> u128 {
        self.inner.read().await.metadata.total_supply
    }

    pub async fn get_balance(&self, user_id: &str) -> u128 {
        let inner = self.inner.read().await;
        *inner.ledger.balances.get(user_id).unwrap_or(&0)
    }

    pub async fn list_holders(&self) -> Vec<(String, u128)> {
        let inner = self.inner.read().await;
        inner.ledger.balances
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }

    pub async fn transfer(&self, from_id: &str, to_id: &str, amount: u128) -> Result<(), String> {
        if amount == 0 {
            return Err("Amount must be > 0".into());
        }
        let mut guard = self.inner.write().await;

        let from_balance = guard.ledger.balances.get(from_id).copied().unwrap_or(0);
        if from_balance < amount {
            return Err("Not enough tokens".into());
        }

        guard.ledger.balances.insert(from_id.into(), from_balance - amount);
        let to_balance = guard.ledger.balances.get(to_id).copied().unwrap_or(0);
        guard.ledger.balances.insert(to_id.into(), to_balance + amount);

        drop(guard);
        self.save().await.map_err(|e| e.to_string())?;
        Ok(())
    }

    pub async fn mint(&self, admin_id: &str, to_id: &str, amount: u128) -> Result<(), String> {
        if amount == 0 {
            return Err("Amount must be > 0".into());
        }
        let mut guard = self.inner.write().await;

        if guard.metadata.admin_id != admin_id {
            return Err("Only the creator can mint tokens".into());
        }

        let to_balance = guard.ledger.balances.get(to_id).copied().unwrap_or(0);
        guard.ledger.balances.insert(to_id.into(), to_balance + amount);
        guard.metadata.total_supply = guard.metadata.total_supply.saturating_add(amount);

        drop(guard);
        self.save().await.map_err(|e| e.to_string())?;
        Ok(())
    }
}
