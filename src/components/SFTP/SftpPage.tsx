import React, { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderOpen, File, Folder, Upload, Download, Trash2, ArrowLeft, Plus, RefreshCw, AlertTriangle } from "lucide-react";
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
  const loadingRef = useRef(false);

  const connection = connections.find((c) => c.id === activeConnectionId);

  const loadFiles = useCallback(async (path: string) => {
    if (!activeConnectionId) return;
    if (loadingRef.current) return;
    loadingRef.current = true;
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
      setError(typeof e === "string" ? e : e?.message || String(e));
    } finally {
      setLoading(false);
      loadingRef.current = false;
    }
  }, [activeConnectionId]);

  useEffect(() => {
    if (activeConnectionId) {
      setCurrentPath("/");
      setFiles([]);
      setError("");
      loadFiles("/");
    }
  }, [activeConnectionId, loadFiles]);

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
            <RefreshCw size={16} />
          </button>
        </div>
      </div>
      {error && (
        <div className="sftp-error">
          <AlertTriangle size={16} />
          <span>{error}</span>
          <button className="btn-text" onClick={() => loadFiles(currentPath)}>
            重试
          </button>
        </div>
      )}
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
