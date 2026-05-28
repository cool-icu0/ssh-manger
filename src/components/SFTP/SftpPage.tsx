import React, { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  FolderOpen, File, Folder, ArrowLeft, RefreshCw, AlertTriangle,
  Server, Plus, Power, Terminal, LayoutList, LayoutGrid,
  FileText, FileCode, FileImage, FileArchive, FileJson,
  FileType, FileKey, FileLock, FileSpreadsheet, FileAudio, FileVideo
} from "lucide-react";
import { useSshStore } from "@/stores/sshStore";
import type { SshConnectionConfig } from "@/types/ssh";

interface SftpFile {
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
  modified: string | null;
  permissions: string | null;
}

type ViewMode = "list" | "grid";

const SftpPage: React.FC = () => {
  const {
    connections, activeConnectionId, loading: connecting,
    connect, disconnect, setActiveConnection,
  } = useSshStore();
  const [currentPath, setCurrentPath] = useState("/");
  const [files, setFiles] = useState<SftpFile[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [viewMode, setViewMode] = useState<ViewMode>("list");
  const loadingRef = useRef(false);

  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState({
    name: "",
    host: "",
    port: 22,
    username: "root",
    password: "",
  });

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

  const handleConnect = async (config: SshConnectionConfig) => {
    try {
      await connect(config);
    } catch (e: any) {
      setError(`连接失败: ${e}`);
    }
  };

  const handleQuickConnect = async () => {
    if (!form.host) return;
    const id = `conn_${Date.now()}`;
    const config: SshConnectionConfig = {
      id,
      name: form.name || form.host,
      host: form.host,
      port: form.port,
      username: form.username,
      auth_type: { type: "password", password: form.password },
      tags: [],
      group: "默认",
    };
    setShowForm(false);
    await handleConnect(config);
  };

  const handleDisconnect = async () => {
    if (activeConnectionId) {
      await disconnect(activeConnectionId);
      setFiles([]);
    }
  };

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

  const getFileIcon = (file: SftpFile) => {
    if (file.is_dir) return <Folder size={40} className="sftp-grid-icon-dir" />;
    const ext = file.name.split(".").pop()?.toLowerCase() || "";
    const iconProps = { size: 40, className: "sftp-grid-icon-file" };
    if (["jpg", "jpeg", "png", "gif", "svg", "bmp", "webp", "ico"].includes(ext))
      return <FileImage {...iconProps} />;
    if (["js", "ts", "jsx", "tsx", "py", "rs", "go", "java", "c", "cpp", "h", "rb", "php", "swift", "kt"].includes(ext))
      return <FileCode {...iconProps} />;
    if (["json", "yaml", "yml", "toml", "xml", "ini", "cfg", "conf"].includes(ext))
      return <FileJson {...iconProps} />;
    if (["zip", "tar", "gz", "rar", "7z", "bz2", "xz"].includes(ext))
      return <FileArchive {...iconProps} />;
    if (["pdf", "doc", "docx"].includes(ext))
      return <FileType {...iconProps} />;
    if (["xls", "xlsx", "csv"].includes(ext))
      return <FileSpreadsheet {...iconProps} />;
    if (["mp3", "wav", "flac", "aac", "ogg"].includes(ext))
      return <FileAudio {...iconProps} />;
    if (["mp4", "avi", "mkv", "mov", "webm"].includes(ext))
      return <FileVideo {...iconProps} />;
    if (["pem", "key", "crt", "cert"].includes(ext))
      return <FileKey {...iconProps} />;
    if (["log"].includes(ext))
      return <FileText {...iconProps} />;
    if (["lock"].includes(ext))
      return <FileLock {...iconProps} />;
    return <File {...iconProps} />;
  };

  const getFileIconSmall = (file: SftpFile) => {
    if (file.is_dir) return <Folder size={16} className="sftp-item-dir-icon" />;
    const ext = file.name.split(".").pop()?.toLowerCase() || "";
    if (["jpg", "jpeg", "png", "gif", "svg", "bmp", "webp", "ico"].includes(ext)) return <FileImage size={16} />;
    if (["js", "ts", "jsx", "tsx", "py", "rs", "go", "java", "c", "cpp", "h", "rb", "php", "swift", "kt"].includes(ext)) return <FileCode size={16} />;
    if (["json", "yaml", "yml", "toml", "xml", "ini", "cfg", "conf"].includes(ext)) return <FileJson size={16} />;
    if (["zip", "tar", "gz", "rar", "7z", "bz2", "xz"].includes(ext)) return <FileArchive size={16} />;
    if (["mp3", "wav", "flac", "aac", "ogg"].includes(ext)) return <FileAudio size={16} />;
    if (["mp4", "avi", "mkv", "mov", "webm"].includes(ext)) return <FileVideo size={16} />;
    if (["pem", "key", "crt", "cert"].includes(ext)) return <FileKey size={16} />;
    return <File size={16} />;
  };

  if (!activeConnectionId || !connection) {
    return (
      <div className="sftp-page">
        <div className="sftp-connect-panel">
          <div className="sftp-connect-header">
            <Server size={24} />
            <div>
              <h2>远程文件管理</h2>
              <p>选择服务器或新建连接开始浏览文件</p>
            </div>
          </div>

          <div className="sftp-connect-body">
            <div className="sftp-connect-section">
              <h3>
                <Server size={16} /> 已保存的连接
              </h3>
              {connections.length === 0 ? (
                <div className="sftp-connect-empty">
                  <FolderOpen size={32} />
                  <p>暂无保存的连接</p>
                  <span>在下方添加第一台服务器</span>
                </div>
              ) : (
                <div className="sftp-connection-list">
                  {connections.map((conn) => (
                    <div
                      key={conn.id}
                      className={`sftp-conn-item ${activeConnectionId === conn.id ? "active" : ""}`}
                      onClick={() => handleConnect(conn)}
                    >
                      <div className="sftp-conn-info">
                        <div className="sftp-conn-name">
                          <span className={`status-dot ${activeConnectionId === conn.id ? "online" : ""}`} />
                          {conn.name}
                        </div>
                        <div className="sftp-conn-host">{conn.username}@{conn.host}:{conn.port}</div>
                      </div>
                      <Terminal size={16} className="sftp-conn-arrow" />
                    </div>
                  ))}
                </div>
              )}
            </div>

            <div className="sftp-connect-divider">
              <span>或者新建连接</span>
            </div>

            <div className="sftp-connect-section">
              {!showForm ? (
                <button
                  className="sftp-new-conn-btn"
                  onClick={() => setShowForm(true)}
                >
                  <Plus size={18} />
                  新建服务器连接
                </button>
              ) : (
                <div className="sftp-quick-form">
                  <input
                    placeholder="连接名称（可选）"
                    value={form.name}
                    onChange={(e) => setForm({ ...form, name: e.target.value })}
                  />
                  <input
                    placeholder="主机地址 (IP 或域名)"
                    value={form.host}
                    onChange={(e) => setForm({ ...form, host: e.target.value })}
                  />
                  <div className="form-row">
                    <input
                      type="number"
                      placeholder="端口"
                      value={form.port}
                      onChange={(e) => setForm({ ...form, port: Number(e.target.value) })}
                      style={{ width: 100 }}
                    />
                    <input
                      placeholder="用户名"
                      value={form.username}
                      onChange={(e) => setForm({ ...form, username: e.target.value })}
                      style={{ flex: 1 }}
                    />
                  </div>
                  <input
                    type="password"
                    placeholder="密码"
                    value={form.password}
                    onChange={(e) => setForm({ ...form, password: e.target.value })}
                  />
                  <div className="form-actions">
                    <button className="btn-cancel" onClick={() => setShowForm(false)}>取消</button>
                    <button
                      className="btn-primary"
                      onClick={handleQuickConnect}
                      disabled={!form.host || connecting}
                    >
                      {connecting ? "连接中..." : "连接"}
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="sftp-page">
      <div className="sftp-toolbar">
        <div className="sftp-path-bar">
          <button className="btn-icon" onClick={handleGoUp} title="上级目录">
            <ArrowLeft size={16} />
          </button>
          <button className="btn-icon" onClick={() => loadFiles(currentPath)} title="刷新">
            <RefreshCw size={16} />
          </button>
          <div className="sftp-address-bar">
            <Server size={14} className="sftp-addr-icon" />
            <span className="sftp-addr-host">{connection.username}@{connection.host}</span>
            <span className="sftp-addr-path">{currentPath}</span>
          </div>
        </div>
        <div className="sftp-toolbar-right">
          <div className="sftp-view-toggle">
            <button
              className={`sftp-view-btn ${viewMode === "list" ? "active" : ""}`}
              onClick={() => setViewMode("list")}
              title="列表视图"
            >
              <LayoutList size={16} />
            </button>
            <button
              className={`sftp-view-btn ${viewMode === "grid" ? "active" : ""}`}
              onClick={() => setViewMode("grid")}
              title="图标视图"
            >
              <LayoutGrid size={16} />
            </button>
          </div>
          <button className="btn-icon danger" onClick={handleDisconnect} title="断开连接">
            <Power size={16} />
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

      <div className="sftp-content">
        {loading ? (
          <div className="sftp-loading">
            <div className="sftp-loading-spinner" />
            <span>加载中...</span>
          </div>
        ) : files.length === 0 && !loading ? (
          <div className="sftp-empty">此目录为空</div>
        ) : viewMode === "list" ? (
          <div className="sftp-file-list">
            <div className="sftp-list-header">
              <span className="col-name">名称</span>
              <span className="col-size">大小</span>
              <span className="col-modified">修改时间</span>
              <span className="col-perm">权限</span>
            </div>
            {files.map((file, idx) => (
              <div
                key={idx}
                className={`sftp-item ${file.is_dir ? "is-dir" : ""}`}
                onDoubleClick={() => handleNavigate(file)}
              >
                <span className="col-name">
                  {getFileIconSmall(file)}
                  <span className="col-name-text">{file.name}</span>
                </span>
                <span className="col-size">{file.is_dir ? "-" : formatSize(file.size)}</span>
                <span className="col-modified">{file.modified || "-"}</span>
                <span className="col-perm">{file.permissions || "-"}</span>
              </div>
            ))}
          </div>
        ) : (
          <div className="sftp-grid-view">
            {files.map((file, idx) => (
              <div
                key={idx}
                className={`sftp-grid-item ${file.is_dir ? "is-dir" : ""}`}
                onDoubleClick={() => handleNavigate(file)}
              >
                <div className="sftp-grid-icon">
                  {getFileIcon(file)}
                </div>
                <div className="sftp-grid-name" title={file.name}>
                  {file.name}
                </div>
                <div className="sftp-grid-meta">
                  {file.is_dir ? "文件夹" : formatSize(file.size)}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="sftp-statusbar">
        <span>{files.length} 个项目</span>
        <span className="sftp-statusbar-right">
          {connection.username}@{connection.host}:{connection.port}
        </span>
      </div>
    </div>
  );
};

export default SftpPage;
