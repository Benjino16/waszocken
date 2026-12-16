use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Member {
    pub id: i64,
    pub name: String,
    pub created_at: DateTime<Utc>,
}
