use std::sync::{Arc, Mutex, MutexGuard};

use sqlx::SqlitePool;

use crate::{ai::Jobs, auth::LoginFailures, config::Config, llm::Provider};

pub type AppState = Arc<Inner>;

/// 鎖中毒時仍保留現有登入失敗紀錄與工作狀態。
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| {
        tracing::warn!("共用狀態的鎖曾在執行中斷時釋放，保留現有資料");
        mutex.clear_poison();
        poisoned.into_inner()
    })
}

pub struct Inner {
    pub db: SqlitePool,
    pub config: Config,
    /// AI 輔助標注；沒有設定時是 None。
    pub llm: Option<Provider>,
    /// 進行中的批次預標（每個專案最多一個）。
    pub jobs: Jobs,
    /// 登入失敗的紀錄（限速用）。
    pub login_failures: LoginFailures,
}
