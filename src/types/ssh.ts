export interface SshConnectionConfig {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  auth_type: AuthType;
  tags: string[];
  group: string;
}

export type AuthType =
  | { type: "password"; password: string }
  | { type: "keyfile"; path: string; passphrase?: string }
  | { type: "agent" };

export interface SshConnectionStatus {
  connected: boolean;
  host: string;
  latency_ms: number | null;
  connected_at: string | null;
}

export interface ExecResult {
  stdout: string;
  stderr: string;
  exit_code: number;
}
