import React, { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Rocket, Plus, Trash2, Play, Folder, Clock, History,
  X, Server, Settings, Shield, Terminal, Upload, Package, ChevronDown, File, Box, BookOpen, CheckCircle, XCircle, Minimize2, Maximize2
} from "lucide-react";
import { useDeployStore } from "@/stores/deployStore";
import { useSshStore } from "@/stores/sshStore";
import type { DeployConfig, DeployResult, DeployMode } from "@/types/deploy";

const defaultExcludes = ["node_modules", ".git", "__pycache__", "dist", ".env"];

const MODE_LABELS: Record<DeployMode, string> = { directory: "目录部署", artifact: "工件推送" };
const MODE_ICONS: Record<DeployMode, React.ReactNode> = {
  directory: <Folder size={14} />,
  artifact: <Box size={14} />,
};

const DeployPage: React.FC = () => {
  const { configs, rememberedPaths, deployLogs, loadConfigs, loadRememberedPaths, saveConfig, deleteConfig, rememberPath, loadDeployLogs, clearDeployLogs } =
    useDeployStore();
  const { activeConnectionId, connections } = useSshStore();
  const [editing, setEditing] = useState<DeployConfig | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [expandedCard, setExpandedCard] = useState<string | null>(null);
  const [deploying, setDeploying] = useState<string | null>(null);
  const [deployLog, setDeployLog] = useState<string>("");
  const [showLog, setShowLog] = useState(false);
  const [logLevel, setLogLevel] = useState<"idle" | "running" | "done" | "error">("idle");
  const [logMinimized, setLogMinimized] = useState(false);
  const [newFilePath, setNewFilePath] = useState("");
  const [showLogHistory, setShowLogHistory] = useState(false);
  const [selectedLogId, setSelectedLogId] = useState<string | null>(null);
  const unlistenRef = useRef<UnlistenFn | null>(null);
  const logEndRef = useRef<HTMLPreElement>(null);

  useEffect(() => {
    loadConfigs();
    loadRememberedPaths();
    return () => {
      if (unlistenRef.current) unlistenRef.current();
    };
  }, []);

  useEffect(() => {
    if (logEndRef.current) {
      logEndRef.current.scrollTop = logEndRef.current.scrollHeight;
    }
  }, [deployLog]);

  const makeDefaultConfig = (): DeployConfig => ({
    id: `deploy_${Date.now()}`,
    name: "",
    deploy_mode: "directory",
    local_path: "",
    remote_path: "",
    connection_id: activeConnectionId || "",
    push_files: [],
    exclude_patterns: [...defaultExcludes],
    pre_commands: [],
    post_commands: [],
    auto_backup: true,
    created_at: new Date().toISOString(),
    last_deploy_at: null,
  });

  const handleCreate = () => {
    setEditing(makeDefaultConfig());
    setShowForm(true);
  };

  const handleEdit = (config: DeployConfig) => {
    setEditing({ ...config });
    setShowForm(true);
  };

  const handleSave = async () => {
    if (!editing) return;
    await saveConfig(editing);
    if (editing.local_path) {
      await rememberPath(editing.local_path);
    }
    setShowForm(false);
    setEditing(null);
  };

  const handleDeploy = async (config: DeployConfig) => {
    const connId = config.connection_id || activeConnectionId;
    if (!connId) {
      alert("请先在SSH页面连接目标服务器");
      return;
    }
    if (config.deploy_mode === "artifact" && config.push_files.length === 0) {
      alert("请先添加要推送的构件文件");
      return;
    }
    if (config.deploy_mode === "directory" && !config.local_path) {
      alert("请先设置本地项目路径");
      return;
    }
    if (!config.remote_path) {
      alert("请先设置远程目标路径");
      return;
    }

    const deployConfig = { ...config, connection_id: connId };
    setDeploying(config.id);
    setDeployLog("");
    setLogLevel("running");
    setLogMinimized(false);
    if (!showLog) setShowLog(true);

    const unlisten = await listen<{ run_id: string; message: string; level: string }>("deploy-log", (event) => {
      const { message, level } = event.payload;
      const prefix = level === "error" ? "❌ " : level === "warn" ? "⚠️  " : "  ";
      setDeployLog((prev) => prev + prefix + message + "\n");
    });
    unlistenRef.current = unlisten;

    try {
      const result: DeployResult = await invoke("deploy_execute", { config: deployConfig });
      setLogLevel(result.success ? "done" : "error");
    } catch (e: any) {
      setDeployLog((prev) => prev + `\n❌ 部署异常: ${e}\n`);
      setLogLevel("error");
    } finally {
      unlisten();
      unlistenRef.current = null;
      setDeploying(null);
      await loadConfigs();
    }
  };

  const toggleExclude = (pattern: string) => {
    if (!editing) return;
    const exists = editing.exclude_patterns.includes(pattern);
    setEditing({
      ...editing,
      exclude_patterns: exists
        ? editing.exclude_patterns.filter((p) => p !== pattern)
        : [...editing.exclude_patterns, pattern],
    });
  };

  const browseFile = async () => {
    try {
      const selected = await open({
        multiple: true,
        filters: [
          { name: "所有文件", extensions: ["*"] },
          { name: "JAR 包", extensions: ["jar"] },
          { name: "APK 包", extensions: ["apk"] },
          { name: "归档文件", extensions: ["zip", "tar", "tar.gz", "gz", "war"] },
          { name: "可执行文件", extensions: ["exe", "msi", "sh", "deb", "rpm"] },
        ],
      });
      if (selected) {
        const paths = Array.isArray(selected) ? selected : [selected];
        setEditing((prev) => {
          if (!prev) return null;
          const merged = [...prev.push_files];
          for (const p of paths) {
            if (!merged.includes(p)) {
              merged.push(p);
            }
          }
          return { ...prev, push_files: merged };
        });
      }
    } catch (_) {}
  };

  const addManualPath = () => {
    const val = newFilePath.trim();
    if (!val || !editing) return;
    if (!editing.push_files.includes(val)) {
      setEditing({ ...editing, push_files: [...editing.push_files, val] });
    }
    setNewFilePath("");
  };

  const removePushFile = (path: string) => {
    if (!editing) return;
    setEditing({ ...editing, push_files: editing.push_files.filter((f) => f !== path) });
  };

  const switchMode = (mode: DeployMode) => {
    if (!editing) return;
    setEditing({ ...editing, deploy_mode: mode });
  };

  const lastDeployTime = configs
    .filter((c) => c.last_deploy_at)
    .sort((a, b) => new Date(b.last_deploy_at!).getTime() - new Date(a.last_deploy_at!).getTime())[0];

  return (
    <div className="deploy-page">
      <div className="deploy-header">
        <div>
          <h2><Rocket size={24} /> 自动部署</h2>
          <p>管理部署配置，一键推送代码或构件到远程服务器</p>
        </div>
        <div className="deploy-header-actions">
          <button className="btn-secondary" onClick={() => { loadDeployLogs(); setShowLogHistory(true); setSelectedLogId(null); }}>
            <BookOpen size={16} /> 日志历史
            {deployLogs.length > 0 && <span className="log-count-badge">{deployLogs.length}</span>}
          </button>
          <button className="btn-primary" onClick={handleCreate}>
            <Plus size={16} /> 新建部署配置
          </button>
        </div>
      </div>

      <div className="deploy-stats-row">
        <div className="deploy-stat-card">
          <div className="dstat-icon" style={{ background: "rgba(122,162,247,0.12)", color: "#7aa2f7" }}>
            <Package size={20} />
          </div>
          <div className="dstat-info">
            <span className="dstat-value">{configs.length}</span>
            <span className="dstat-label">部署配置</span>
          </div>
        </div>
        <div className="deploy-stat-card">
          <div className="dstat-icon" style={{ background: "rgba(158,206,106,0.12)", color: "#9ece6a" }}>
            <Server size={20} />
          </div>
          <div className="dstat-info">
            <span className="dstat-value">
              {new Set(configs.map((c) => c.connection_id).filter(Boolean)).size}
            </span>
            <span className="dstat-label">目标服务器</span>
          </div>
        </div>
        <div className="deploy-stat-card">
          <div className="dstat-icon" style={{ background: "rgba(224,175,104,0.12)", color: "#e0af68" }}>
            <History size={20} />
          </div>
          <div className="dstat-info">
            <span className="dstat-value" style={{ fontSize: 14, fontFamily: "monospace" }}>
              {lastDeployTime
                ? lastDeployTime.last_deploy_at || "-"
                : "-"}
            </span>
            <span className="dstat-label">最近部署</span>
          </div>
        </div>
      </div>

      <div className="deploy-list">
        {configs.length === 0 ? (
          <div className="deploy-empty">
            <div className="deploy-empty-icon">
              <Rocket size={56} />
            </div>
            <h3>暂无部署配置</h3>
            <p>创建部署配置以实现一键自动部署到远程服务器</p>
            <button className="btn-primary" onClick={handleCreate}>
              <Plus size={16} /> 创建第一个部署配置
            </button>
          </div>
        ) : (
          configs.map((config) => {
            const conn = connections.find((c) => c.id === config.connection_id);
            const isExpanded = expandedCard === config.id;
            const isArtifact = config.deploy_mode === "artifact";

            return (
              <div key={config.id} className={`deploy-card ${isExpanded ? "expanded" : ""}`}>
                <div className="deploy-card-body">
                  <div className="deploy-card-left">
                    <div className="deploy-card-icon" style={{ color: conn ? "#9ece6a" : "#787c99" }}>
                      {isArtifact ? <Box size={22} /> : <Rocket size={22} />}
                    </div>
                    <div className="deploy-card-main">
                      <div className="deploy-card-title-row">
                        <h4>{config.name || "未命名配置"}</h4>
                        <span className={`deploy-mode-badge ${isArtifact ? "artifact" : ""}`}>
                          {isArtifact ? <Box size={11} /> : <Folder size={11} />}
                          {MODE_LABELS[config.deploy_mode || "directory"]}
                        </span>
                        {conn && (
                          <span className="deploy-server-badge" title={conn.host}>
                            <Server size={11} />
                            {conn.name || conn.host}
                          </span>
                        )}
                      </div>
                      <div className="deploy-card-path-row">
                        {isArtifact ? (
                          <div className="deploy-path-segment">
                            <File size={13} />
                            <span>{config.push_files.length} 个文件</span>
                          </div>
                        ) : (
                          <>
                            <div className="deploy-path-segment">
                              <Folder size={13} />
                              <span>{config.local_path || "未设置本地路径"}</span>
                            </div>
                            <span className="deploy-path-arrow">→</span>
                          </>
                        )}
                        <div className="deploy-path-segment remote">
                          <Upload size={13} />
                          <span>{config.remote_path || "未设置远程路径"}</span>
                        </div>
                      </div>
                    </div>
                  </div>
                  <div className="deploy-card-right">
                    <button
                      className={`btn-deploy-run${deploying === config.id ? " deploying" : ""}`}
                      onClick={() => handleDeploy(config)}
                      title="执行部署"
                      disabled={deploying === config.id}
                    >
                      {deploying === config.id ? (
                        <>部署中...</>
                      ) : (
                        <><Play size={14} fill="currentColor" /> 部署</>
                      )}
                    </button>
                    <button className="btn-icon" onClick={() => handleEdit(config)} title="编辑配置">
                      <Settings size={16} />
                    </button>
                    <button
                      className="btn-icon danger"
                      onClick={() => deleteConfig(config.id)}
                      title="删除配置"
                    >
                      <Trash2 size={16} />
                    </button>
                  </div>
                </div>

                <div className="deploy-card-footer">
                  <div className="deploy-card-meta">
                    <span className="deploy-meta-item">
                      <Clock size={12} />
                      创建于 {new Date(config.created_at).toLocaleDateString("zh-CN")}
                    </span>
                    {config.last_deploy_at && (
                      <span className="deploy-meta-item deploy-meta-deploy">
                        <History size={12} />
                        {config.last_deploy_at}
                      </span>
                    )}
                    {!isArtifact && (
                      <span className="deploy-meta-item">
                        排除 {config.exclude_patterns.length} 项
                      </span>
                    )}
                    {config.auto_backup && (
                      <span className="deploy-meta-item deploy-meta-backup">
                        <Shield size={12} />
                        自动备份
                      </span>
                    )}
                  </div>
                  <button
                    className="deploy-expand-btn"
                    onClick={() => setExpandedCard(isExpanded ? null : config.id)}
                  >
                    <span>详情</span>
                    <ChevronDown
                      size={14}
                      style={{ transform: isExpanded ? "rotate(180deg)" : "rotate(0deg)", transition: "transform 0.2s" }}
                    />
                  </button>
                </div>

                {isExpanded && (
                  <div className="deploy-card-detail">
                    <div className="detail-grid">
                      <div className="detail-section">
                        <div className="detail-section-title">
                          <Folder size={14} /> 路径信息
                        </div>
                        {isArtifact ? (
                          <>
                            <div className="detail-item">
                              <span className="detail-label">推送文件</span>
                              <div className="push-file-list-small">
                                {config.push_files.map((f) => (
                                  <code key={f} title={f}>{f.split(/[/\\]/).pop()}</code>
                                ))}
                              </div>
                            </div>
                          </>
                        ) : (
                          <div className="detail-item">
                            <span className="detail-label">本地路径</span>
                            <code>{config.local_path}</code>
                          </div>
                        )}
                        <div className="detail-item">
                          <span className="detail-label">远程路径</span>
                          <code>{config.remote_path}</code>
                        </div>
                        <div className="detail-item">
                          <span className="detail-label">目标服务器</span>
                          <code>{conn ? `${conn.name} (${conn.host}:${conn.port})` : "未选择"}</code>
                        </div>
                      </div>
                      {!isArtifact && (
                        <div className="detail-section">
                          <div className="detail-section-title">
                            <Shield size={14} /> 排除模式
                          </div>
                          <div className="exclude-tags">
                            {config.exclude_patterns.length > 0 ? (
                              config.exclude_patterns.map((p) => (
                                <span key={p} className="exclude-tag">{p}</span>
                              ))
                            ) : (
                              <span className="detail-empty">无排除项</span>
                            )}
                          </div>
                        </div>
                      )}
                      <div className="detail-section">
                        <div className="detail-section-title">
                          <Terminal size={14} /> 部署命令
                        </div>
                        {config.pre_commands.length > 0 && (
                          <div className="detail-cmd-group">
                            <span className="detail-cmd-label">部署前</span>
                            {config.pre_commands.map((cmd, i) => (
                              <code key={i} className="detail-cmd">{cmd}</code>
                            ))}
                          </div>
                        )}
                        {config.post_commands.length > 0 && (
                          <div className="detail-cmd-group">
                            <span className="detail-cmd-label">部署后</span>
                            {config.post_commands.map((cmd, i) => (
                              <code key={i} className="detail-cmd">{cmd}</code>
                            ))}
                          </div>
                        )}
                        {config.pre_commands.length === 0 && config.post_commands.length === 0 && (
                          <span className="detail-empty">无额外命令</span>
                        )}
                      </div>
                    </div>
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>

      {showForm && editing && (
        <div className="deploy-form-overlay" onClick={() => { setShowForm(false); setEditing(null); }}>
          <div className="deploy-form" onClick={(e) => e.stopPropagation()}>
            <div className="deploy-form-header">
              <h3>
                <Rocket size={20} />
                {editing.deploy_mode || editing.created_at ? "编辑部署配置" : "新建部署配置"}
              </h3>
              <button className="btn-icon" onClick={() => { setShowForm(false); setEditing(null); }}>
                <X size={18} />
              </button>
            </div>

            <div className="deploy-form-body">
              <div className="form-section">
                <div className="form-section-title">部署模式</div>
                <div className="mode-segmented">
                  <button
                    className={`mode-segment ${editing.deploy_mode === "directory" ? "active" : ""}`}
                    onClick={() => switchMode("directory")}
                  >
                    <Folder size={15} />
                    <span>
                      <strong>目录部署</strong>
                      <small>推送整个项目目录</small>
                    </span>
                  </button>
                  <button
                    className={`mode-segment ${editing.deploy_mode === "artifact" ? "active" : ""}`}
                    onClick={() => switchMode("artifact")}
                  >
                    <Box size={15} />
                    <span>
                      <strong>工件推送</strong>
                      <small>推送 JAR / APK 等构建产物</small>
                    </span>
                  </button>
                </div>
              </div>

              <div className="form-section">
                <div className="form-section-title">基本信息</div>
                <div className="form-row-2">
                  <div className="form-field">
                    <label>配置名称 *</label>
                    <input
                      value={editing.name}
                      onChange={(e) => setEditing({ ...editing, name: e.target.value })}
                      placeholder={editing.deploy_mode === "artifact" ? "例如: 生产环境 JAR 推送" : "例如: 生产环境部署"}
                    />
                  </div>
                  <div className="form-field">
                    <label>目标服务器</label>
                    <select
                      value={editing.connection_id}
                      onChange={(e) => setEditing({ ...editing, connection_id: e.target.value })}
                    >
                      <option value="">选择服务器...</option>
                      {connections.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name} ({c.host}:{c.port})
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
              </div>

              {editing.deploy_mode === "directory" ? (
                <>
                  <div className="form-section">
                    <div className="form-section-title">路径配置</div>
                    <div className="form-field">
                      <label>本地项目路径 *</label>
                      <div className="path-input">
                        <input
                          value={editing.local_path}
                          onChange={(e) => setEditing({ ...editing, local_path: e.target.value })}
                          placeholder="D:/projects/my-app"
                        />
                        {rememberedPaths.length > 0 && (
                          <select
                            className="path-history-select"
                            onChange={(e) => {
                              if (e.target.value) setEditing({ ...editing, local_path: e.target.value });
                            }}
                            value=""
                          >
                            <option value="">历史路径</option>
                            {rememberedPaths.map((p) => (
                              <option key={p} value={p}>{p}</option>
                            ))}
                          </select>
                        )}
                      </div>
                    </div>
                  </div>

                  <div className="form-section">
                    <div className="form-section-title">排除文件</div>
                    <div className="exclude-picker">
                      {defaultExcludes.map((pattern) => (
                        <label
                          key={pattern}
                          className={`exclude-chip ${editing.exclude_patterns.includes(pattern) ? "active" : ""}`}
                        >
                          <input
                            type="checkbox"
                            checked={editing.exclude_patterns.includes(pattern)}
                            onChange={() => toggleExclude(pattern)}
                          />
                          {pattern}
                        </label>
                      ))}
                    </div>
                    <div className="form-field" style={{ marginTop: 8 }}>
                      <input
                        placeholder="自定义排除模式 (回车添加)"
                        onKeyDown={(e) => {
                          if (e.key === "Enter" && e.currentTarget.value.trim()) {
                            const val = e.currentTarget.value.trim();
                            if (!editing.exclude_patterns.includes(val)) {
                              setEditing({ ...editing, exclude_patterns: [...editing.exclude_patterns, val] });
                            }
                            e.currentTarget.value = "";
                          }
                        }}
                        onChange={() => {}}
                      />
                    </div>
                    {editing.exclude_patterns.filter((p) => !defaultExcludes.includes(p)).length > 0 && (
                      <div className="custom-excludes">
                        {editing.exclude_patterns
                          .filter((p) => !defaultExcludes.includes(p))
                          .map((p) => (
                            <span key={p} className="custom-exclude-tag">
                              {p}
                              <button className="tag-remove" onClick={() => toggleExclude(p)}>
                                <X size={10} />
                              </button>
                            </span>
                          ))}
                      </div>
                    )}
                  </div>
                </>
              ) : (
                <div className="form-section">
                  <div className="form-section-title">推送文件</div>
                  <div className="push-file-area">
                    <div className="push-file-input-row">
                      <input
                        value={newFilePath}
                        onChange={(e) => setNewFilePath(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") addManualPath();
                        }}
                        placeholder="C:/build/app.jar  或手动输入路径后回车"
                      />
                      <button className="btn-secondary" onClick={browseFile}>
                        <Folder size={14} /> 浏览
                      </button>
                    </div>
                    {editing.push_files.length > 0 && (
                      <div className="push-file-list">
                        {editing.push_files.map((f) => (
                          <div key={f} className="push-file-item">
                            <File size={14} />
                            <span className="push-file-name" title={f}>{f.split(/[/\\]/).pop()}</span>
                            <span className="push-file-path">{f}</span>
                            <button className="tag-remove" onClick={() => removePushFile(f)}>
                              <X size={12} />
                            </button>
                          </div>
                        ))}
                      </div>
                    )}
                    {editing.push_files.length === 0 && (
                      <div className="push-file-hint">
                        <File size={18} />
                        <span>点击"浏览"选择 JAR/APK/ZIP 等构件，或手动输入路径</span>
                      </div>
                    )}
                  </div>
                </div>
              )}

              <div className="form-section">
                <div className="form-section-title">
                  {editing.deploy_mode === "artifact" ? "推送目标" : "远程目标"}
                </div>
                <div className="form-field">
                  <label>远程目标路径 *</label>
                  <input
                    value={editing.remote_path}
                    onChange={(e) => setEditing({ ...editing, remote_path: e.target.value })}
                    placeholder={editing.deploy_mode === "artifact" ? "/opt/app/" : "/opt/app/"}
                  />
                </div>
              </div>

              <div className="form-section">
                <div className="form-section-title">部署命令</div>
                <div className="form-row-2">
                  <div className="form-field">
                    <label>部署前命令</label>
                    <textarea
                      value={editing.pre_commands.join("\n")}
                      onChange={(e) =>
                        setEditing({ ...editing, pre_commands: e.target.value.split("\n").filter(Boolean) })
                      }
                      placeholder="systemctl stop myapp"
                      rows={3}
                    />
                  </div>
                  <div className="form-field">
                    <label>部署后命令</label>
                    <textarea
                      value={editing.post_commands.join("\n")}
                      onChange={(e) =>
                        setEditing({ ...editing, post_commands: e.target.value.split("\n").filter(Boolean) })
                      }
                      placeholder="systemctl start myapp&#10;systemctl status myapp"
                      rows={3}
                    />
                  </div>
                </div>
              </div>

              <div className="form-section">
                <div className="form-field checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={editing.auto_backup}
                      onChange={(e) => setEditing({ ...editing, auto_backup: e.target.checked })}
                    />
                    <div className="checkbox-content">
                      <strong>部署前自动备份</strong>
                      <span>在部署前自动备份远程目标{editing.deploy_mode === "artifact" ? "文件" : "目录"}，部署失败时可快速回滚</span>
                    </div>
                  </label>
                </div>
              </div>
            </div>

            <div className="deploy-form-footer">
              <button className="btn-cancel" onClick={() => { setShowForm(false); setEditing(null); }}>
                取消
              </button>
              <button className="btn-primary" onClick={handleSave} disabled={!editing.name}>
                保存配置
              </button>
            </div>
          </div>
        </div>
      )}

      {showLog && (
        <div className={`deploy-log-panel ${logMinimized ? "minimized" : ""}`}>
          {!logMinimized ? (
            <>
              <div className="deploy-log-panel-header">
                <div className="deploy-log-panel-title">
                  <Terminal size={18} />
                  <span>部署日志</span>
                  <span className={`log-status-badge ${logLevel}`}>
                    {logLevel === "running" ? "运行中" : logLevel === "done" ? "已完成" : logLevel === "error" ? "有错误" : ""}
                  </span>
                </div>
                <div className="deploy-log-panel-actions">
                  <button className="btn-icon" onClick={() => setLogMinimized(true)} title="最小化到后台">
                    <Minimize2 size={16} />
                  </button>
                  <button className="btn-icon" onClick={() => { setShowLog(false); setDeployLog(""); setLogLevel("idle"); setLogMinimized(false); }}>
                    <X size={18} />
                  </button>
                </div>
              </div>
              <div className="deploy-log-body">
                <pre ref={logEndRef}>{deployLog || "等待部署开始..."}</pre>
              </div>
            </>
          ) : (
            <div className="deploy-log-mini-bar">
              <div className="deploy-log-mini-status">
                <div className={`deploy-log-mini-dot ${logLevel}`} />
                <span className="deploy-log-mini-text">
                  {logLevel === "running" ? "部署运行中..."
                   : logLevel === "done" ? "部署已完成"
                   : "部署异常"}
                </span>
              </div>
              <button className="deploy-log-mini-expand" onClick={() => setLogMinimized(false)} title="展开日志面板">
                <Maximize2 size={14} />
                <span>展开日志</span>
              </button>
            </div>
          )}
        </div>
      )}

      {showLog && logLevel !== "running" && !logMinimized && (
        <button className="deploy-log-dismiss-bar" onClick={() => { setShowLog(false); setDeployLog(""); setLogLevel("idle"); setLogMinimized(false); }}>
          <X size={14} /> 关闭日志面板
        </button>
      )}

      {showLogHistory && (
        <div className="deploy-form-overlay" onClick={() => setShowLogHistory(false)}>
          <div className="deploy-log-history" onClick={(e) => e.stopPropagation()}>
            <div className="log-history-header">
              <h3>
                <BookOpen size={20} />
                部署日志历史
                <span className="log-count-badge large">{deployLogs.length}</span>
              </h3>
              <button className="btn-icon" onClick={() => setShowLogHistory(false)}>
                <X size={18} />
              </button>
            </div>
            <div className="log-history-body">
              <div className="log-history-list">
                {deployLogs.length === 0 ? (
                  <div className="log-history-empty">
                    <BookOpen size={36} />
                    <p>暂无部署记录</p>
                    <span>执行部署后，日志将自动保存到这里</span>
                  </div>
                ) : (
                  deployLogs.map((log) => (
                    <div
                      key={log.id}
                      className={`log-history-item ${selectedLogId === log.id ? "selected" : ""}`}
                      onClick={() => setSelectedLogId(log.id)}
                    >
                      <div className="log-history-item-icon">
                        {log.success
                          ? <CheckCircle size={16} color="var(--accent-green)" />
                          : <XCircle size={16} color="var(--accent-red)" />
                        }
                      </div>
                      <div className="log-history-item-info">
                        <div className="log-history-item-name">
                          {log.config_name || "未命名配置"}
                        </div>
                        <div className="log-history-item-meta">
                          <Clock size={11} />
                          <span>{log.time}</span>
                          <span className="lhi-sep">·</span>
                          <span>{log.files_count} 文件</span>
                          <span className="lhi-sep">·</span>
                          <span>{log.duration_sec.toFixed(1)}s</span>
                        </div>
                        <span className={`log-mode-tag ${log.deploy_mode === "artifact" ? "artifact" : ""}`}>
                          {log.deploy_mode === "artifact" ? "工件推送" : "目录部署"}
                        </span>
                      </div>
                    </div>
                  ))
                )}
              </div>
              <div className="log-history-content">
                {selectedLogId ? (
                  <>
                    <div className="log-history-content-header">
                      {(() => {
                        const log = deployLogs.find((l) => l.id === selectedLogId);
                        if (!log) return null;
                        return (
                          <>
                            <div className="log-history-content-title">
                              {log.success
                                ? <CheckCircle size={14} color="var(--accent-green)" />
                                : <XCircle size={14} color="var(--accent-red)" />
                              }
                              <strong>{log.config_name || "未命名配置"}</strong>
                              <span className="log-mode-tag">{log.deploy_mode === "artifact" ? "工件推送" : "目录部署"}</span>
                            </div>
                            <div className="log-history-content-summary">
                              <span>{log.time}</span>
                              <span className="lhi-sep">·</span>
                              <span>{log.files_count} 文件, {(log.total_bytes / 1024).toFixed(1)} KB</span>
                              <span className="lhi-sep">·</span>
                              <span>耗时 {log.duration_sec.toFixed(1)}s</span>
                            </div>
                          </>
                        );
                      })()}
                    </div>
                    <pre className="log-history-pre">
                      {deployLogs.find((l) => l.id === selectedLogId)?.log_text || ""}
                    </pre>
                  </>
                ) : (
                  <div className="log-history-content-empty">
                    <Terminal size={32} />
                    <p>选择左侧的部署记录查看详细日志</p>
                  </div>
                )}
              </div>
            </div>
            <div className="log-history-footer">
              <button
                className="btn-icon danger"
                onClick={async () => {
                  const confirmed = window.confirm("确定要清空所有部署日志吗？此操作不可恢复。");
                  if (confirmed) {
                    await clearDeployLogs();
                    setSelectedLogId(null);
                  }
                }}
                title="清空日志"
                disabled={deployLogs.length === 0}
              >
                <Trash2 size={14} /> 清空日志
              </button>
              <button className="btn-cancel" onClick={() => setShowLogHistory(false)}>
                关闭
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

export default DeployPage;
