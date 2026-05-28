export type DeployMode = "directory" | "artifact";

export interface DeployConfig {
  id: string;
  name: string;
  deploy_mode: DeployMode;
  local_path: string;
  remote_path: string;
  connection_id: string;
  push_files: string[];
  exclude_patterns: string[];
  pre_commands: string[];
  post_commands: string[];
  auto_backup: boolean;
  created_at: string;
  last_deploy_at: string | null;
}

export interface DeployResult {
  success: boolean;
  config_id: string;
  files_count: number;
  total_bytes: number;
  duration_sec: number;
  errors: string[];
  outputs: string[];
}

export interface DeployLogRecord {
  id: string;
  config_id: string;
  config_name: string;
  deploy_mode: string;
  time: string;
  success: boolean;
  files_count: number;
  total_bytes: number;
  duration_sec: number;
  log_text: string;
}

export interface AppSettings {
  theme: string;
  language: string;
  terminal_font_size: number;
  terminal_font_family: string;
  max_history_lines: number;
  auto_reconnect: boolean;
  keep_alive_interval: number;
  default_port: number;
  default_username: string;
}
