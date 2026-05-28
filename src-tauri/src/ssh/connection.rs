use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConnectionConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: AuthType,
    pub tags: Vec<String>,
    pub group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthType {
    #[serde(rename = "password")]
    Password { password: String },
    #[serde(rename = "keyfile")]
    KeyFile { path: String, passphrase: Option<String> },
    #[serde(rename = "agent")]
    Agent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConnectionStatus {
    pub connected: bool,
    pub host: String,
    pub latency_ms: Option<u64>,
    pub connected_at: Option<String>,
}
