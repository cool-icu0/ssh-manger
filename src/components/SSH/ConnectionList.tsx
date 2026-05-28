import React, { useState, useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { Terminal, Server, Plus, Trash2, Power } from "lucide-react";
import { useSshStore } from "@/stores/sshStore";
import type { SshConnectionConfig } from "@/types/ssh";

const ConnectionList: React.FC = () => {
  const {
    connections, activeConnectionId, loading,
    connect, disconnect, deleteConnection, setActiveConnection,
  } = useSshStore();
  const navigate = useNavigate();
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState({
    id: "",
    name: "",
    host: "",
    port: 22,
    username: "root",
    password: "",
    group: "默认",
    tags: [] as string[],
  });

  const handleConnect = async (config: SshConnectionConfig) => {
    try {
      await connect(config);
      navigate(`/ssh/terminal/${config.id}`);
    } catch (e: any) {
      alert(`连接失败: ${e}`);
    }
  };

  const handleSubmit = async () => {
    const id = `conn_${Date.now()}`;
    const config: SshConnectionConfig = {
      id,
      name: form.name || `${form.host}`,
      host: form.host,
      port: form.port,
      username: form.username,
      auth_type: { type: "password", password: form.password },
      tags: form.tags,
      group: form.group,
    };
    setForm({ id: "", name: "", host: "", port: 22, username: "root", password: "", group: "默认", tags: [] });
    setShowForm(false);
    await handleConnect(config);
  };

  return (
    <div className="connection-list">
      <div className="connection-list-header">
        <h3><Server size={18} /> 服务器连接</h3>
        <button className="btn-icon" onClick={() => setShowForm(!showForm)}>
          <Plus size={18} />
        </button>
      </div>

      {showForm && (
        <div className="connection-form">
          <input
            placeholder="连接名称"
            value={form.name}
            onChange={(e) => setForm({ ...form, name: e.target.value })}
          />
          <input
            placeholder="主机地址 (IP)"
            value={form.host}
            onChange={(e) => setForm({ ...form, host: e.target.value })}
          />
          <div className="form-row">
            <input
              type="number"
              placeholder="端口"
              value={form.port}
              onChange={(e) => setForm({ ...form, port: Number(e.target.value) })}
              style={{ width: 80 }}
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
            <button className="btn-primary" onClick={handleSubmit} disabled={!form.host}>
              {loading ? "连接中..." : "保存并连接"}
            </button>
          </div>
        </div>
      )}

      <div className="connection-items">
        {connections.length === 0 ? (
          <div className="empty-state">
            <Terminal size={32} />
            <p>暂无服务器连接</p>
            <span>点击 + 添加你的第一台服务器</span>
          </div>
        ) : (
          connections.map((conn) => (
            <div
              key={conn.id}
              className={`connection-item ${activeConnectionId === conn.id ? "active" : ""}`}
              onClick={() => handleConnect(conn)}
            >
              <div className="conn-info">
                <div className="conn-name">
                  <span className={`status-dot ${activeConnectionId === conn.id ? "online" : ""}`} />
                  {conn.name}
                </div>
                <div className="conn-detail">{conn.username}@{conn.host}:{conn.port}</div>
              </div>
              <div className="conn-actions">
                <button
                  className="btn-icon-sm"
                  onClick={(e) => {
                    e.stopPropagation();
                    navigate(`/ssh/terminal/${conn.id}`);
                  }}
                >
                  <Terminal size={14} />
                </button>
                {activeConnectionId === conn.id && (
                  <button
                    className="btn-icon-sm danger"
                    onClick={(e) => {
                      e.stopPropagation();
                      disconnect(conn.id);
                    }}
                  >
                    <Power size={14} />
                  </button>
                )}
                <button
                  className="btn-icon-sm danger"
                  onClick={(e) => {
                    e.stopPropagation();
                    if (confirm(`确定删除连接 "${conn.name}" 吗？`)) {
                      deleteConnection(conn.id);
                    }
                  }}
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default ConnectionList;
