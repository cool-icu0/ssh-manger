mod ssh;
mod mcp;
mod skills;
mod deploy;
mod storage;

use ssh::connection::SshConnectionConfig;
use ssh::session::{SshSessionManager, ExecResult};
use ssh::sftp::{SftpClient, SftpFile, SftpTransferProgress};
use mcp::server::McpServer;
use mcp::protocol::{JsonRpcRequest, JsonRpcResponse};
use skills::registry::{SkillInfo, SkillResult};
use skills::{log_analyzer::LogAnalyzer, health_checker::HealthChecker, memory_profiler::MemoryProfiler, trace_analyzer::TraceAnalyzer, stress_test_advisor::StressTestAdvisor};
use deploy::auto_deploy::{DeployConfig, DeployResult};
use storage::config::AppConfig;
use std::sync::Arc;
use std::sync::mpsc;
use tokio::sync::Mutex as TokioMutex;
use tauri::{Emitter, State};

pub struct AppState {
    pub session_manager: Arc<TokioMutex<SshSessionManager>>,
    pub mcp_server: TokioMutex<McpServer>,
    pub config: TokioMutex<AppConfig>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            session_manager: Arc::new(TokioMutex::new(SshSessionManager::new())),
            mcp_server: TokioMutex::new(McpServer::new()),
            config: TokioMutex::new(AppConfig::load()),
        }
    }
}

#[tauri::command]
async fn ssh_connect(state: State<'_, AppState>, config: SshConnectionConfig) -> Result<String, String> {
    let mgr = state.session_manager.clone();
    let config_clone = config.clone();

    let conn_id = tauri::async_runtime::spawn_blocking(move || {
        let mut m = mgr.blocking_lock();
        m.connect(config_clone)
    }).await.map_err(|e| format!("后台任务错误: {}", e))??;

    let mut app_config = state.config.lock().await;
    if !app_config.connections.iter().any(|c| c.id == config.id) {
        app_config.connections.push(config);
        app_config.save()?;
    }

    Ok(conn_id)
}

#[tauri::command]
async fn ssh_disconnect(state: State<'_, AppState>, connection_id: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = mgr.blocking_lock();
        manager.disconnect(&connection_id)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn delete_connection(state: State<'_, AppState>, connection_id: String) -> Result<(), String> {
    let mut manager = state.session_manager.lock().await;
    manager.disconnect(&connection_id).ok();

    let mut app_config = state.config.lock().await;
    app_config.connections.retain(|c| c.id != connection_id);
    app_config.save()
}

#[tauri::command]
async fn ssh_exec(state: State<'_, AppState>, connection_id: String, command: String) -> Result<ExecResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let m = mgr.blocking_lock();
        m.exec_command(&connection_id, &command)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn ssh_open_shell(state: State<'_, AppState>, connection_id: String) -> Result<String, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut m = mgr.blocking_lock();
        m.open_shell(&connection_id)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn ssh_shell_write(state: State<'_, AppState>, channel_id: String, data: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut m = mgr.blocking_lock();
        m.shell_write(&channel_id, &data)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn ssh_shell_read(state: State<'_, AppState>, channel_id: String) -> Result<String, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut m = mgr.blocking_lock();
        m.shell_read(&channel_id)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn ssh_shell_resize(state: State<'_, AppState>, channel_id: String, cols: u32, rows: u32) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut m = mgr.blocking_lock();
        m.shell_resize(&channel_id, cols, rows)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_list(state: State<'_, AppState>, connection_id: String, path: String) -> Result<Vec<SftpFile>, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::list_files(&session.session, &path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_read_file(state: State<'_, AppState>, connection_id: String, path: String) -> Result<String, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        let contents = SftpClient::read_file(&session.session, &path)?;
        String::from_utf8(contents).map_err(|e| format!("UTF-8编码错误: {}", e))
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_write_file(state: State<'_, AppState>, connection_id: String, path: String, content: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::write_file(&session.session, &path, content.as_bytes())
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_upload(state: State<'_, AppState>, connection_id: String, local_path: String, remote_path: String) -> Result<SftpTransferProgress, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::upload_file(&session.session, &local_path, &remote_path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_download(state: State<'_, AppState>, connection_id: String, remote_path: String, local_path: String) -> Result<SftpTransferProgress, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::download_file(&session.session, &remote_path, &local_path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_delete(state: State<'_, AppState>, connection_id: String, path: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::delete_file(&session.session, &path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_create_dir(state: State<'_, AppState>, connection_id: String, path: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::create_dir(&session.session, &path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn sftp_rename(state: State<'_, AppState>, connection_id: String, old_path: String, new_path: String) -> Result<(), String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        let session = manager.sessions.get(&connection_id)
            .ok_or("会话未找到")?;
        let session = session.blocking_lock();
        SftpClient::rename(&session.session, &old_path, &new_path)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn mcp_request(state: State<'_, AppState>, request: JsonRpcRequest) -> Result<JsonRpcResponse, String> {
    let server = state.mcp_server.lock().await;
    Ok(server.handle_request(&request))
}

#[tauri::command]
async fn mcp_get_tools(_state: State<'_, AppState>) -> Result<Vec<mcp::protocol::McpTool>, String> {
    Ok(mcp::tools::get_all_tools())
}

#[tauri::command]
async fn mcp_get_prompts(state: State<'_, AppState>) -> Result<Vec<mcp::protocol::McpPrompt>, String> {
    let server = state.mcp_server.lock().await;
    Ok(server.prompts.clone())
}

#[tauri::command]
fn skills_list() -> Vec<SkillInfo> {
    SkillInfo::all_skills()
}

#[tauri::command]
async fn skills_run_log_analyzer(state: State<'_, AppState>, connection_id: String, log_path: String, pattern: Option<String>, tail_lines: Option<u32>) -> Result<SkillResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        LogAnalyzer::analyze(&manager, &connection_id, &log_path, pattern.as_deref(), tail_lines)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn skills_run_health_check(state: State<'_, AppState>, connection_id: String, check_type: Option<String>) -> Result<SkillResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        HealthChecker::check(&manager, &connection_id, check_type.as_deref().unwrap_or("full"))
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn skills_run_memory_profiler(state: State<'_, AppState>, connection_id: String, pid: Option<u32>, process_name: Option<String>, duration_sec: Option<u64>, sample_interval: Option<u64>) -> Result<SkillResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        MemoryProfiler::diagnose(&manager, &connection_id, pid, process_name.as_deref(), duration_sec, sample_interval)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn skills_run_trace_analyzer(state: State<'_, AppState>, connection_id: String, service_name: String, trace_id: Option<String>) -> Result<SkillResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        TraceAnalyzer::analyze(&manager, &connection_id, &service_name, trace_id.as_deref())
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn skills_run_stress_test_advisor(state: State<'_, AppState>, connection_id: String, target_url: String, scenario: Option<String>, concurrent: Option<u32>) -> Result<SkillResult, String> {
    let mgr = state.session_manager.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = mgr.blocking_lock();
        StressTestAdvisor::advise(&manager, &connection_id, &target_url, scenario.as_deref(), concurrent)
    }).await.map_err(|e| format!("后台任务错误: {}", e))?
}

#[tauri::command]
async fn deploy_save_config(state: State<'_, AppState>, config: DeployConfig) -> Result<(), String> {
    let mut app_config = state.config.lock().await;
    if let Some(existing) = app_config.deploy_configs.iter_mut().find(|c| c.id == config.id) {
        *existing = config;
    } else {
        app_config.deploy_configs.push(config);
    }
    app_config.save()
}

#[tauri::command]
async fn deploy_list_configs(state: State<'_, AppState>) -> Result<Vec<DeployConfig>, String> {
    let config = state.config.lock().await;
    Ok(config.deploy_configs.clone())
}

#[tauri::command]
async fn deploy_delete_config(state: State<'_, AppState>, config_id: String) -> Result<(), String> {
    let mut app_config = state.config.lock().await;
    app_config.deploy_configs.retain(|c| c.id != config_id);
    app_config.save()
}

#[tauri::command]
async fn deploy_execute(app_handle: tauri::AppHandle, state: State<'_, AppState>, config: DeployConfig) -> Result<DeployResult, String> {
    let mgr = state.session_manager.clone();
    let config_clone = config.clone();
    let run_id = format!("{}_{}", config.id, chrono::Local::now().format("%H%M%S"));

    let (tx, rx) = mpsc::channel::<deploy::auto_deploy::DeployLogEntry>();
    let app_clone = app_handle.clone();
    let config_for_log = config.clone();
    let log_entries = Arc::new(TokioMutex::new(Vec::<String>::new()));
    let log_entries_clone = log_entries.clone();

    let (result, _) = tokio::join!(
        tauri::async_runtime::spawn_blocking(move || {
            let m = mgr.blocking_lock();
            let session = m.sessions.get(&config_clone.connection_id)
                .ok_or_else(|| "未找到SSH连接，请先连接服务器".to_string())?;
            let s = session.blocking_lock();
            let result = deploy::auto_deploy::execute_deploy(&s.session, &config_clone, &tx, &run_id);
            drop(tx);
            result
        }),
        async move {
            loop {
                match rx.recv() {
                    Ok(entry) => {
                        log_entries_clone.lock().await.push(entry.message.clone());
                        let _ = app_clone.emit("deploy-log", &entry);
                    }
                    Err(_) => break,
                }
            }
        }
    );

    let result = result.map_err(|e| format!("后台任务错误: {}", e))??;
    let now_str = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    let log_text = log_entries.lock().await.join("\n");

    let mut app_config = state.config.lock().await;
    if let Some(c) = app_config.deploy_configs.iter_mut().find(|c| c.id == config.id) {
        c.last_deploy_at = Some(now_str.clone());
    }

    let log_record = storage::config::DeployLogRecord {
        id: format!("log_{}", chrono::Local::now().format("%Y%m%d%H%M%S")),
        config_id: config_for_log.id.clone(),
        config_name: config_for_log.name.clone(),
        deploy_mode: config_for_log.deploy_mode.clone(),
        time: now_str,
        success: result.success,
        files_count: result.files_count,
        total_bytes: result.total_bytes,
        duration_sec: result.duration_sec,
        log_text,
    };
    app_config.deploy_logs.insert(0, log_record);
    if app_config.deploy_logs.len() > 50 {
        app_config.deploy_logs.truncate(50);
    }
    let _ = app_config.save();

    Ok(result)
}

#[tauri::command]
async fn get_deploy_logs(state: State<'_, AppState>) -> Result<Vec<storage::config::DeployLogRecord>, String> {
    let config = state.config.lock().await;
    Ok(config.deploy_logs.clone())
}

#[tauri::command]
async fn clear_deploy_logs(state: State<'_, AppState>) -> Result<(), String> {
    let mut config = state.config.lock().await;
    config.deploy_logs.clear();
    config.save()
}

#[tauri::command]
fn config_get() -> AppConfig {
    AppConfig::load()
}

#[tauri::command]
async fn config_save(state: State<'_, AppState>, config: AppConfig) -> Result<(), String> {
    let mut app_config = state.config.lock().await;
    *app_config = config;
    app_config.save()
}

#[tauri::command]
async fn remember_path(state: State<'_, AppState>, path: String) -> Result<Vec<String>, String> {
    let mut config = state.config.lock().await;
    if !config.remembered_paths.contains(&path) {
        config.remembered_paths.insert(0, path);
        config.remembered_paths.truncate(20);
        config.save()?;
    }
    Ok(config.remembered_paths.clone())
}

#[tauri::command]
async fn get_remembered_paths(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let config = state.config.lock().await;
    Ok(config.remembered_paths.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|_app| {
            let log_path = std::env::temp_dir().join("cc_tools_startup.log");
            let _ = std::fs::write(
                &log_path,
                format!(
                    "CC_tools started at {}\n",
                    chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                ),
            );
            Ok(())
        })
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            ssh_connect, ssh_disconnect, delete_connection, ssh_exec,
            ssh_open_shell, ssh_shell_write, ssh_shell_read, ssh_shell_resize,
            sftp_list, sftp_read_file, sftp_write_file,
            sftp_upload, sftp_download, sftp_delete, sftp_create_dir, sftp_rename,
            mcp_request, mcp_get_tools, mcp_get_prompts,
            skills_list,
            skills_run_log_analyzer, skills_run_health_check, skills_run_memory_profiler,
            skills_run_trace_analyzer, skills_run_stress_test_advisor,
            deploy_save_config, deploy_list_configs, deploy_delete_config, deploy_execute,
            get_deploy_logs, clear_deploy_logs,
            config_get, config_save,
            remember_path, get_remembered_paths,
        ])
        .run(tauri::generate_context!())
        .expect("启动 CC_tools 时出错");
}
