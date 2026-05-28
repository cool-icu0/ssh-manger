use serde::{Deserialize, Serialize};
use ssh2::Session;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployConfig {
    pub id: String,
    pub name: String,
    #[serde(default = "default_deploy_mode")]
    pub deploy_mode: String,
    pub local_path: String,
    pub remote_path: String,
    pub connection_id: String,
    #[serde(default)]
    pub push_files: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub pre_commands: Vec<String>,
    pub post_commands: Vec<String>,
    pub auto_backup: bool,
    pub created_at: String,
    pub last_deploy_at: Option<String>,
}

fn default_deploy_mode() -> String {
    "directory".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployResult {
    pub success: bool,
    pub config_id: String,
    pub files_count: u32,
    pub total_bytes: u64,
    pub duration_sec: f64,
    pub errors: Vec<String>,
    pub outputs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployLogEntry {
    pub run_id: String,
    pub message: String,
    pub level: String,
}

fn log(tx: &mpsc::Sender<DeployLogEntry>, run_id: &str, message: &str, level: &str) {
    let _ = tx.send(DeployLogEntry {
        run_id: run_id.to_string(),
        message: message.to_string(),
        level: level.to_string(),
    });
}

fn match_exclude(path: &Path, base_path: &Path, patterns: &[String]) -> bool {
    let rel = path.strip_prefix(base_path).unwrap_or(path);
    let rel_str = rel.to_string_lossy().replace('\\', "/");
    let name = path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    for pattern in patterns {
        let p = pattern.trim();
        if p.is_empty() { continue; }
        if rel_str.contains(p) { return true; }
        if name == p { return true; }
        if p.starts_with('*') {
            let suffix = &p[1..];
            if name.ends_with(suffix) { return true; }
        }
    }
    false
}

fn walk_files(
    dir: &Path, base_path: &Path, patterns: &[String],
) -> Vec<(PathBuf, u64)> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.starts_with('.') && name != ".env" { continue; }
            if match_exclude(&path, base_path, patterns) { continue; }
            if path.is_dir() {
                files.extend(walk_files(&path, base_path, patterns));
            } else if path.is_file() {
                if let Ok(meta) = path.metadata() {
                    files.push((path, meta.len()));
                }
            }
        }
    }
    files
}

fn run_ssh_command(session: &Session, command: &str) -> Result<(String, String, i32), String> {
    let mut channel = session.channel_session()
        .map_err(|e| format!("打开SSH通道失败: {}", e))?;
    channel.exec(command)
        .map_err(|e| format!("执行命令失败: {}", e))?;

    let mut stdout = String::new();
    channel.read_to_string(&mut stdout).unwrap_or_default();

    let mut stderr = String::new();
    channel.stderr().read_to_string(&mut stderr).unwrap_or_default();

    channel.wait_close().ok();
    let exit_code = channel.exit_status().unwrap_or(-1);

    Ok((stdout.trim().to_string(), stderr.trim().to_string(), exit_code))
}

fn ensure_remote_dir(session: &Session, remote_path: &str) -> Result<(), String> {
    let sftp = session.sftp()
        .map_err(|e| format!("SFTP初始化失败: {}", e))?;

    let path = PathBuf::from(remote_path);
    let mut current = PathBuf::new();

    for component in path.components() {
        current.push(component);
        let c_str = current.to_string_lossy().replace('\\', "/");
        if c_str.is_empty() || c_str == "/" { continue; }
        match sftp.mkdir(Path::new(&c_str), 0o755) {
            Ok(_) => {}
            Err(e) => {
                if !e.to_string().contains("already exists") {
                    if sftp.stat(Path::new(&c_str)).is_err() {
                        return Err(format!("创建目录失败 {}: {}", c_str, e));
                    }
                }
            }
        }
    }
    Ok(())
}

fn upload_file_sftp(
    session: &Session,
    local_path: &Path,
    remote_path: &str,
    tx: &mpsc::Sender<DeployLogEntry>,
    run_id: &str,
    offset: usize,
    total: usize,
) -> Result<u64, String> {
    let sftp = session.sftp()
        .map_err(|e| format!("SFTP初始化失败: {}", e))?;

    let total_size = fs::metadata(local_path)
        .map_err(|e| format!("读取文件信息失败: {}", e))?
        .len();

    let remote_path = remote_path.replace('\\', "/");
    let mut remote_file = sftp.create(Path::new(&remote_path))
        .map_err(|e| format!("创建远程文件失败 {}: {}", remote_path, e))?;

    let file_name = local_path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let size_kb = total_size as f64 / 1024.0;
    let size_str = if size_kb >= 1024.0 {
        format!("{:.1} MB", size_kb / 1024.0)
    } else {
        format!("{:.1} KB", size_kb)
    };

    let mut local_file = fs::File::open(local_path)
        .map_err(|e| format!("打开本地文件失败: {}", e))?;

    let mut buf = vec![0u8; 1024 * 1024];
    let mut sent: u64 = 0;
    let mut last_report_pct: u32 = 0;

    loop {
        let n = local_file.read(&mut buf)
            .map_err(|e| format!("读取本地文件失败: {}", e))?;
        if n == 0 { break; }

        remote_file.write_all(&buf[..n])
            .map_err(|e| format!("写入远程文件失败: {}", e))?;
        sent += n as u64;

        let pct = if total_size > 0 {
            ((sent as f64 / total_size as f64) * 100.0) as u32
        } else { 100 };

        if pct >= last_report_pct + 5 || pct == 100 {
            last_report_pct = pct;
            let sent_str = if sent >= 1024 * 1024 {
                format!("{:.1} MB", sent as f64 / 1048576.0)
            } else {
                format!("{:.0} KB", sent as f64 / 1024.0)
            };
            log(
                tx, run_id,
                &format!("  [{}/{}] {} {}% ({}/{})",
                    offset, total, file_name, pct, sent_str, size_str),
                "info",
            );
        }
    }

    remote_file.fsync()
        .map_err(|e| format!("同步远程文件失败: {}", e))?;

    Ok(sent)
}

pub fn execute_deploy(
    session: &Session,
    config: &DeployConfig,
    tx: &mpsc::Sender<DeployLogEntry>,
    run_id: &str,
) -> Result<DeployResult, String> {
    session.set_blocking(true);

    let start = Instant::now();
    let mut errors: Vec<String> = Vec::new();
    let mut outputs: Vec<String> = Vec::new();
    let mut files_count: u32 = 0;
    let mut total_bytes: u64 = 0;

    let mode_label = if config.deploy_mode == "artifact" { "工件推送" } else { "目录部署" };
    log(tx, run_id, &format!("=== 开始部署: {} ({}模式) ===", config.name, mode_label), "info");

    // 1. Pre-commands
    if !config.pre_commands.is_empty() {
        log(tx, run_id, "--- 执行部署前命令 ---", "info");
        for cmd in &config.pre_commands {
            let trimmed = cmd.trim();
            if trimmed.is_empty() { continue; }
            log(tx, run_id, &format!("[pre] 执行: {}", trimmed), "info");
            match run_ssh_command(session, trimmed) {
                Ok((stdout, stderr, code)) => {
                    let msg = format!("[pre:exit={}] {}", code, stdout);
                    outputs.push(msg.clone());
                    log(tx, run_id, &msg, if code == 0 { "info" } else { "warn" });
                    if !stderr.is_empty() {
                        outputs.push(format!("[pre stderr] {}", stderr));
                        log(tx, run_id, &format!("[pre stderr] {}", stderr), "warn");
                    }
                }
                Err(e) => {
                    let msg = format!("pre cmd failed: {}", e);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                }
            }
        }
    }

    // 2. Auto-backup
    let is_artifact = config.deploy_mode == "artifact";
    if config.auto_backup && !config.remote_path.is_empty() {
        let ts = chrono::Local::now().format("%Y%m%d_%H%M");
        if is_artifact {
            for file_path_str in &config.push_files {
                let file_name = Path::new(file_path_str)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let remote_full = format!("{}/{}", config.remote_path.trim_end_matches('/'), file_name);
                let backup_path = format!("{}.bak.{}", remote_full, ts);
                match run_ssh_command(
                    session,
                    &format!("if [ -f \"{}\" ]; then cp \"{}\" \"{}\" && echo 'backup ok'; else echo 'no file to backup'; fi",
                        remote_full, remote_full, backup_path),
                ) {
                    Ok((stdout, _, _)) => {
                        if stdout.contains("backup ok") {
                            log(tx, run_id, &format!("备份: {} → {}", file_name, Path::new(&backup_path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), "info");
                        } else {
                            log(tx, run_id, &format!("跳过备份: 远程无文件 {}", file_name), "info");
                        }
                    }
                    Err(e) => {
                        let msg = format!("备份失败 {}: {}", file_name, e);
                        errors.push(msg.clone());
                        log(tx, run_id, &msg, "error");
                    }
                }
            }
        } else {
            log(tx, run_id, "--- 自动备份 ---", "info");
            let backup_cmd = format!(
                "if [ -d \"{}\" ]; then cp -r \"{}\" \"{}.bak.{}\" && echo 'backup ok'; else echo 'no remote dir to backup'; fi",
                config.remote_path, config.remote_path, config.remote_path, ts
            );
            match run_ssh_command(session, &backup_cmd) {
                Ok((stdout, _, _)) => {
                    outputs.push(format!("[backup] {}", stdout));
                    log(tx, run_id, &format!("备份: {}", stdout), "info");
                }
                Err(e) => {
                    let msg = format!("backup failed: {}", e);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                }
            }
        }
    }

    // 3. Upload files
    let mut files_to_upload: Vec<(PathBuf, u64)> = Vec::new();

    if is_artifact {
        log(tx, run_id, "--- 准备推送文件 ---", "info");
        if config.push_files.is_empty() {
            let msg = "工件推送模式需要至少添加一个文件".to_string();
            errors.push(msg.clone());
            log(tx, run_id, &msg, "error");
        } else {
            for file_path_str in &config.push_files {
                let path = Path::new(file_path_str);
                let name = path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if !path.exists() {
                    let msg = format!("文件不存在: {}", file_path_str);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                    continue;
                }
                if !path.is_file() {
                    let msg = format!("路径不是文件: {}", file_path_str);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                    continue;
                }
                if let Ok(meta) = path.metadata() {
                    let kb = meta.len() as f64 / 1024.0;
                    log(tx, run_id, &format!("  {} ({:.1} KB)", name, kb), "info");
                    files_to_upload.push((path.to_path_buf(), meta.len()));
                }
            }
        }
    } else {
        let local_path = Path::new(&config.local_path);
        log(tx, run_id, "--- 扫描文件 ---", "info");
        if !local_path.exists() {
            let msg = format!("本地路径不存在: {}", config.local_path);
            errors.push(msg.clone());
            log(tx, run_id, &msg, "error");
        } else if !local_path.is_dir() {
            let msg = format!("本地路径不是目录: {}", config.local_path);
            errors.push(msg.clone());
            log(tx, run_id, &msg, "error");
        } else {
            log(tx, run_id, &format!("扫描: {}", config.local_path), "info");
            files_to_upload = walk_files(local_path, local_path, &config.exclude_patterns);
            log(tx, run_id, &format!("找到 {} 个文件", files_to_upload.len()), "info");
        }
    }

    if !files_to_upload.is_empty() {
        let total = files_to_upload.len();
        let total_expected: u64 = files_to_upload.iter().map(|(_, s)| s).sum();
        let total_str = if total_expected >= 1024 * 1024 {
            format!("{:.1} MB", total_expected as f64 / 1048576.0)
        } else {
            format!("{:.0} KB", total_expected as f64 / 1024.0)
        };

        log(tx, run_id, &format!("--- 上传文件: {} 个, 总计 {} ---", total, total_str), "info");
        let remote_base = config.remote_path.trim_end_matches('/');

        for (i, (file_path, _file_size)) in files_to_upload.iter().enumerate() {
            let remote_file = if is_artifact {
                let file_name = file_path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                format!("{}/{}", remote_base, file_name)
            } else {
                let rel = file_path.strip_prefix(Path::new(&config.local_path)).unwrap_or(file_path);
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                format!("{}/{}", remote_base, rel_str)
            };

            let remote_dir = Path::new(&remote_file)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();

            if !remote_dir.is_empty() {
                ensure_remote_dir(session, &remote_dir)?;
            }

            match upload_file_sftp(session, file_path, &remote_file, tx, run_id, i + 1, total) {
                Ok(size) => {
                    files_count += 1;
                    total_bytes += size;
                }
                Err(e) => {
                    let display_name = file_path.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let msg = format!("上传失败 {}: {}", display_name, e);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                }
            }
        }

        if files_count > 0 {
            let total_kb = total_bytes / 1024;
            let size_str = if total_kb >= 1024 {
                format!("{:.1} MB", total_kb as f64 / 1024.0)
            } else {
                format!("{} KB", total_kb)
            };
            let summary = format!("上传完成: {} 个文件, 总大小 {}", files_count, size_str);
            outputs.push(summary.clone());
            log(tx, run_id, &summary, "info");
        }
    }

    // 4. Post-commands
    if !config.post_commands.is_empty() {
        log(tx, run_id, "--- 执行部署后命令 ---", "info");
        for cmd in &config.post_commands {
            let trimmed = cmd.trim();
            if trimmed.is_empty() { continue; }
            log(tx, run_id, &format!("[post] 执行: {}", trimmed), "info");
            match run_ssh_command(session, trimmed) {
                Ok((stdout, stderr, code)) => {
                    let msg = format!("[post:exit={}] {}", code, stdout);
                    outputs.push(msg.clone());
                    log(tx, run_id, &msg, if code == 0 { "info" } else { "warn" });
                    if !stderr.is_empty() {
                        outputs.push(format!("[post stderr] {}", stderr));
                        log(tx, run_id, &format!("[post stderr] {}", stderr), "warn");
                    }
                }
                Err(e) => {
                    let msg = format!("post cmd failed: {}", e);
                    errors.push(msg.clone());
                    log(tx, run_id, &msg, "error");
                }
            }
        }
    }

    let duration = start.elapsed().as_secs_f64();
    session.set_blocking(false);

    let success = errors.is_empty();
    let final_msg = format!(
        "=== 部署{} | 耗时 {:.1}s | 上传 {} 文件 {} KB ===",
        if success { "成功" } else { "失败（有错误）" },
        duration, files_count, total_bytes / 1024
    );
    log(tx, run_id, &final_msg, if success { "info" } else { "error" });

    Ok(DeployResult {
        success,
        config_id: config.id.clone(),
        files_count,
        total_bytes,
        duration_sec: duration,
        errors,
        outputs,
    })
}
