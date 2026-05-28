use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployLogRecord {
    pub id: String,
    pub config_id: String,
    pub config_name: String,
    pub deploy_mode: String,
    pub time: String,
    pub success: bool,
    pub files_count: u32,
    pub total_bytes: u64,
    pub duration_sec: f64,
    pub log_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub connections: Vec<crate::ssh::connection::SshConnectionConfig>,
    pub deploy_configs: Vec<crate::deploy::auto_deploy::DeployConfig>,
    pub remembered_paths: Vec<String>,
    #[serde(default)]
    pub deploy_logs: Vec<DeployLogRecord>,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub terminal_font_size: u32,
    pub terminal_font_family: String,
    pub max_history_lines: u32,
    pub auto_reconnect: bool,
    pub keep_alive_interval: u32,
    pub default_port: u16,
    pub default_username: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "zh-CN".to_string(),
            terminal_font_size: 14,
            terminal_font_family: "Consolas, monospace".to_string(),
            max_history_lines: 10000,
            auto_reconnect: false,
            keep_alive_interval: 30,
            default_port: 22,
            default_username: "root".to_string(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("cc_tools");
        std::fs::create_dir_all(&config_dir).ok();
        config_dir.join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|content| serde_json::from_str(&content).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("序列化配置失败: {}", e))?;
        std::fs::write(&path, content)
            .map_err(|e| format!("保存配置失败: {}", e))?;
        Ok(())
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            connections: Vec::new(),
            deploy_configs: Vec::new(),
            remembered_paths: Vec::new(),
            deploy_logs: Vec::new(),
            settings: AppSettings::default(),
        }
    }
}
