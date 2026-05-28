import React, { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderOpen, File, Folder, Upload, Download, Trash2, ArrowLeft, Plus } from "lucide-react";
import { useSshStore } from "@/stores/sshStore";

interface SftpFile {
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
  modified: string | null;
  permissions: string | null;
}

const SftpPage: React.FC = () => {
  const { activeConnectionId, connections } = useSshStore();
  const [currentPath, setCurrentPath] = useState("/");
  const [files, setFiles] = useState<SftpFile[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const connection = connections.find((c) => c.id === activeConnectionId);

  const loadFiles = async (path: string) => {
    if (!activeConnectionId) return;
    setLoading(true);
    setError("");
    try {
      const result: SftpFile[] = await invoke("sftp_list", {
        connectionId: activeConnectionId,
        path,
      });
      const dirs = result.filter((f) => f.is_dir);
      const fileItems = result.filter((f) => !f.is_dir);
      setFiles([...dirs, ...fileItems]);
      setCurrentPath(path);
    } catch (e: any) {
      setError(e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (activeConnectionId) {
      loadFiles(currentPath);
    }
  }, [activeConnectionId]);

  const handleNavigate = (file: SftpFile) => {
    if (file.is_dir) {
      loadFiles(file.path);
    }
  };

  const handleGoUp = () => {
    if (currentPath === "/") return;
    const parent = currentPath.split("/").slice(0, -1).join("/") || "/";
    loadFiles(parent);
  };

  const formatSize = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  };

  if (!activeConnectionId || !connection) {
    return (
      <div className="sftp-page">
        <div className="empty-state-full">
          <FolderOpen size={48} />
          <h3>未连接到服务器</h3>
          <p>请先在 SSH 终端页面连接服务器</p>
        </div>
      </div>
    );
  }

  return (
    <div className="sftp-page">
      <div className="sftp-header">
        <div className="sftp-path-bar">
          <button className="btn-icon" onClick={handleGoUp} title="上级目录">
            <ArrowLeft size={16} />
          </button>
          <span className="sftp-host">{connection.host}</span>
          <span className="sftp-path">{currentPath}</span>
          <button className="btn-icon" onClick={() => loadFiles(currentPath)} title="刷新">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M21.5 2v6h-6M2.5 22v-6h6M2 11.5a10 10 0 0 1 18.8-4.3M22 12.5a10 10 0 0 1-18.8 4.2" />
            </svg>
          </button>
        </div>
      </div>
      {error && <div className="sftp-error">{error}</div>}
      <div className="sftp-file-list">
        <div className="sftp-list-header">
          <span className="col-name">名称</span>
          <span className="col-size">大小</span>
          <span className="col-modified">修改时间</span>
          <span className="col-perm">权限</span>
        </div>
        {loading ? (
          <div className="sftp-loading">加载中...</div>
        ) : files.length === 0 ? (
          <div className="sftp-empty">目录为空</div>
        ) : (
          files.map((file, idx) => (
            <div
              key={idx}
              className={`sftp-item ${file.is_dir ? "is-dir" : ""}`}
              onDoubleClick={() => handleNavigate(file)}
            >
              <span className="col-name">
                {file.is_dir ? <Folder size={16} /> : <File size={16} />}
                {file.name}
              </span>
              <span className="col-size">{file.is_dir ? "-" : formatSize(file.size)}</span>
              <span className="col-modified">{file.modified || "-"}</span>
              <span className="col-perm">{file.permissions || "-"}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default SftpPage;
