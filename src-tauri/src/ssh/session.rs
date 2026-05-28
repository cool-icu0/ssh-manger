use ssh2::Session;
use std::io::Read;
use std::net::TcpStream;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;
use serde::{Deserialize, Serialize};
use super::connection::{AuthType, SshConnectionConfig};

pub struct SshSession {
    pub session: Session,
    _tcp: TcpStream,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

pub struct SshSessionManager {
    pub sessions: std::collections::HashMap<String, Arc<TokioMutex<SshSession>>>,
    pub shell_channels: std::collections::HashMap<String, ssh2::Channel>,
}

impl SshSessionManager {
    pub fn new() -> Self {
        Self {
            sessions: std::collections::HashMap::new(),
            shell_channels: std::collections::HashMap::new(),
        }
    }

    pub fn connect(&mut self, config: SshConnectionConfig) -> Result<String, String> {
        let addr = format!("{}:{}", config.host, config.port);
        let tcp = TcpStream::connect(&addr)
            .map_err(|e| format!("TCP连接失败: {}", e))?;
        tcp.set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .map_err(|e| format!("设置超时失败: {}", e))?;
        tcp.set_write_timeout(Some(std::time::Duration::from_secs(10)))
            .ok();

        let mut session = Session::new()
            .map_err(|e| format!("创建SSH会话失败: {}", e))?;
        session.set_tcp_stream(tcp.try_clone()
            .map_err(|e| format!("克隆流失败: {}", e))?);
        session.handshake()
            .map_err(|e| format!("SSH握手失败: {}", e))?;

        match &config.auth_type {
            AuthType::Password { password } => {
                session.userauth_password(&config.username, password)
                    .map_err(|e| format!("密码认证失败: {}", e))?;
            }
            AuthType::KeyFile { path, passphrase } => {
                session.userauth_pubkey_file(
                    &config.username,
                    None,
                    std::path::Path::new(path),
                    passphrase.as_deref(),
                ).map_err(|e| format!("密钥认证失败: {}", e))?;
            }
            AuthType::Agent => {
                let mut agent = session.agent()
                    .map_err(|e| format!("Agent初始化失败: {}", e))?;
                agent.connect()
                    .map_err(|e| format!("Agent连接失败: {}", e))?;
                agent.list_identities()
                    .map_err(|e| format!("Agent列出身份失败: {}", e))?;
                let identities = agent.identities()
                    .map_err(|e| format!("Agent获取身份失败: {}", e))?;
                let mut authed = false;
                for identity in identities {
                    if agent.userauth(&config.username, &identity).is_ok() {
                        authed = true;
                        break;
                    }
                }
                if !authed {
                    return Err("Agent认证失败".to_string());
                }
            }
        }

        if !session.authenticated() {
            return Err("认证失败: 用户名或密码错误".to_string());
        }

        let ssh_session = SshSession {
            session,
            _tcp: tcp,
        };

        let conn_id = config.id.clone();
        self.sessions.insert(conn_id.clone(), Arc::new(TokioMutex::new(ssh_session)));
        Ok(conn_id)
    }

    pub fn disconnect(&mut self, connection_id: &str) -> Result<(), String> {
        self.sessions.remove(connection_id);
        self.shell_channels.retain(|_, ch| {
            let _ = ch.close();
            false
        });
        Ok(())
    }

    pub fn exec_command(&self, connection_id: &str, command: &str) -> Result<ExecResult, String> {
        let session_arc = self.sessions.get(connection_id)
            .ok_or("会话未找到")?;
        let session = session_arc.blocking_lock();

        session.session.set_blocking(true);

        let mut channel = session.session.channel_session()
            .map_err(|e| format!("打开通道失败: {}", e))?;
        channel.exec(command)
            .map_err(|e| format!("执行命令失败: {}", e))?;

        let mut stdout = String::new();
        channel.read_to_string(&mut stdout)
            .map_err(|e| format!("读取stdout失败: {}", e))?;

        let mut stderr = String::new();
        channel.stderr().read_to_string(&mut stderr).unwrap_or_default();

        channel.wait_close()
            .map_err(|e| format!("等待关闭失败: {}", e))?;
        let exit_code = channel.exit_status()
            .map_err(|e| format!("获取退出码失败: {}", e))?;

        Ok(ExecResult {
            stdout: stdout.trim_end().to_string(),
            stderr,
            exit_code,
        })
    }

    pub fn open_shell(&mut self, connection_id: &str) -> Result<String, String> {
        let session_arc = self.sessions.get(connection_id)
            .ok_or("会话未找到")?;
        let session = session_arc.blocking_lock();

        let mut channel = session.session.channel_session()
            .map_err(|e| format!("打开通道失败: {}", e))?;
        channel.request_pty("xterm-256color", None, Some((120, 40, 0, 0)))
            .map_err(|e| format!("请求PTY失败: {}", e))?;
        channel.shell()
            .map_err(|e| format!("启动Shell失败: {}", e))?;

        session.session.set_blocking(false);

        let channel_id = uuid::Uuid::new_v4().to_string();
        self.shell_channels.insert(channel_id.clone(), channel);
        Ok(channel_id)
    }

    pub fn shell_write(&mut self, channel_id: &str, data: &str) -> Result<(), String> {
        let channel = self.shell_channels.get_mut(channel_id)
            .ok_or("Shell通道未找到")?;
        use std::io::Write;
        channel.write_all(data.as_bytes())
            .map_err(|e| format!("写入错误: {}", e))?;
        Ok(())
    }

    pub fn shell_read(&mut self, channel_id: &str) -> Result<String, String> {
        let channel = self.shell_channels.get_mut(channel_id)
            .ok_or("Shell通道未找到")?;
        let mut buf = [0u8; 8192];
        match channel.read(&mut buf) {
            Ok(0) => Ok(String::new()),
            Ok(n) => Ok(String::from_utf8_lossy(&buf[..n]).to_string()),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(String::new()),
            Err(e) => Err(format!("读取错误: {}", e)),
        }
    }

    pub fn shell_resize(&mut self, channel_id: &str, cols: u32, rows: u32) -> Result<(), String> {
        let channel = self.shell_channels.get_mut(channel_id)
            .ok_or("Shell通道未找到")?;
        channel.request_pty_size(cols, rows, None, None)
            .map_err(|e| format!("调整大小错误: {}", e))?;
        Ok(())
    }
}
