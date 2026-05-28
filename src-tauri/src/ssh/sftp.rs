use ssh2::Session;
use std::io::Read;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpFile {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<String>,
    pub permissions: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpTransferProgress {
    pub file_name: String,
    pub bytes_transferred: u64,
    pub total_bytes: u64,
    pub percent: f64,
    pub direction: String,
}

pub struct SftpClient;

impl SftpClient {
    fn with_blocking<T, F: FnOnce(&Session) -> Result<T, String>>(
        session: &Session,
        f: F,
    ) -> Result<T, String> {
        session.set_blocking(true);
        let result = f(session);
        session.set_blocking(false);
        result
    }

    pub fn list_files(
        session: &Session,
        remote_path: &str,
    ) -> Result<Vec<SftpFile>, String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            let entries = sftp.readdir(PathBuf::from(remote_path).as_path())
                .map_err(|e| format!("Read dir failed: {}", e))?;

            let mut files = Vec::new();
            for (path, stat) in entries {
                let name = path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                let is_dir = stat.is_dir();
                let size = stat.size.unwrap_or(0);
                let permissions = format!("{:o}", stat.perm.unwrap_or(0));

                let modified = stat.mtime.map(|mtime| {
                    let secs = mtime as i64;
                    chrono::DateTime::from_timestamp(secs, 0)
                        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                        .unwrap_or_default()
                });

                let full_path = if remote_path.ends_with('/') {
                    format!("{}{}", remote_path, name)
                } else {
                    format!("{}/{}", remote_path, name)
                };

                files.push(SftpFile {
                    name,
                    path: full_path,
                    is_dir,
                    size,
                    modified,
                    permissions: Some(permissions),
                });
            }

            Ok(files)
        })
    }

    pub fn read_file(
        session: &Session,
        remote_path: &str,
    ) -> Result<Vec<u8>, String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            let mut file = sftp.open(PathBuf::from(remote_path).as_path())
                .map_err(|e| format!("Open file failed: {}", e))?;

            let mut contents = Vec::new();
            file.read_to_end(&mut contents)
                .map_err(|e| format!("Read file failed: {}", e))?;

            Ok(contents)
        })
    }

    pub fn write_file(
        session: &Session,
        remote_path: &str,
        contents: &[u8],
    ) -> Result<(), String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            use std::io::Write;
            let mut file = sftp.create(PathBuf::from(remote_path).as_path())
                .map_err(|e| format!("Create file failed: {}", e))?;

            file.write_all(contents)
                .map_err(|e| format!("Write file failed: {}", e))?;

            Ok(())
        })
    }

    pub fn upload_file(
        session: &Session,
        local_path: &str,
        remote_path: &str,
    ) -> Result<SftpTransferProgress, String> {
        let contents = std::fs::read(local_path)
            .map_err(|e| format!("Read local file failed: {}", e))?;
        let total = contents.len() as u64;
        let name = std::path::Path::new(local_path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Self::write_file(session, remote_path, &contents)?;

        Ok(SftpTransferProgress {
            file_name: name,
            bytes_transferred: total,
            total_bytes: total,
            percent: 100.0,
            direction: "upload".to_string(),
        })
    }

    pub fn download_file(
        session: &Session,
        remote_path: &str,
        local_path: &str,
    ) -> Result<SftpTransferProgress, String> {
        let contents = Self::read_file(session, remote_path)?;
        let total = contents.len() as u64;
        let name = std::path::Path::new(remote_path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        std::fs::write(local_path, &contents)
            .map_err(|e| format!("Write local file failed: {}", e))?;

        Ok(SftpTransferProgress {
            file_name: name,
            bytes_transferred: total,
            total_bytes: total,
            percent: 100.0,
            direction: "download".to_string(),
        })
    }

    pub fn delete_file(
        session: &Session,
        remote_path: &str,
    ) -> Result<(), String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            sftp.unlink(PathBuf::from(remote_path).as_path())
                .map_err(|e| format!("Delete file failed: {}", e))?;

            Ok(())
        })
    }

    pub fn create_dir(
        session: &Session,
        remote_path: &str,
    ) -> Result<(), String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            sftp.mkdir(PathBuf::from(remote_path).as_path(), 0o755)
                .map_err(|e| format!("Create dir failed: {}", e))?;

            Ok(())
        })
    }

    pub fn rename(
        session: &Session,
        old_path: &str,
        new_path: &str,
    ) -> Result<(), String> {
        Self::with_blocking(session, |_session| {
            let sftp = _session.sftp()
                .map_err(|e| format!("SFTP init failed: {}", e))?;

            sftp.rename(
                PathBuf::from(old_path).as_path(),
                PathBuf::from(new_path).as_path(),
                None,
            ).map_err(|e| format!("Rename failed: {}", e))?;

            Ok(())
        })
    }
}
