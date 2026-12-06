use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsageMeterEvent {
    pub event_id: Uuid,
    pub license_id: Uuid,
    pub hwid: Option<String>,
    pub metric_key: String,
    pub delta: i64,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsageMeterBatch {
    pub events: Vec<UsageMeterEvent>,
    pub client_timestamp: DateTime<Utc>,
}
