import React from "react";
import { useNavigate } from "react-router-dom";
import { Server, ArrowLeft, Globe, Monitor, Moon } from "lucide-react";

const SettingsPage: React.FC = () => {
  const navigate = useNavigate();

  return (
    <div className="settings-page">
      <div className="settings-header">
        <button className="btn-icon" onClick={() => navigate("/")}>
          <ArrowLeft size={18} />
        </button>
        <h2>设置</h2>
      </div>

      <div className="settings-content">
        <div className="settings-group">
          <h3>外观</h3>
          <div className="setting-item">
            <div className="setting-label">
              <Moon size={16} />
              <span>主题</span>
            </div>
            <select defaultValue="dark">
              <option value="dark">暗色主题</option>
              <option value="light">亮色主题</option>
              <option value="system">跟随系统</option>
            </select>
          </div>
          <div className="setting-item">
            <div className="setting-label">
              <Globe size={16} />
              <span>语言</span>
            </div>
            <select defaultValue="zh-CN">
              <option value="zh-CN">简体中文</option>
              <option value="en">English</option>
            </select>
          </div>
        </div>

        <div className="settings-group">
          <h3>终端</h3>
          <div className="setting-item">
            <div className="setting-label">
              <Monitor size={16} />
              <span>字体大小</span>
            </div>
            <input type="number" defaultValue={14} min={10} max={24} style={{ width: 80 }} />
          </div>
          <div className="setting-item">
            <div className="setting-label">
              <Monitor size={16} />
              <span>字体</span>
            </div>
            <input type="text" defaultValue="Consolas, monospace" style={{ width: 200 }} />
          </div>
        </div>

        <div className="settings-group">
          <h3>连接</h3>
          <div className="setting-item">
            <div className="setting-label">
              <Server size={16} />
              <span>默认端口</span>
            </div>
            <input type="number" defaultValue={22} style={{ width: 80 }} />
          </div>
          <div className="setting-item">
            <div className="setting-label">
              <Server size={16} />
              <span>默认用户名</span>
            </div>
            <input type="text" defaultValue="root" style={{ width: 150 }} />
          </div>
          <div className="setting-item checkbox">
            <label>
              <input type="checkbox" defaultChecked={false} />
              断线自动重连
            </label>
          </div>
        </div>

        <div className="settings-group">
          <h3>关于</h3>
          <div className="about-items">
            <div className="about-item">CC_tools v1.0.0</div>
            <div className="about-item">基于 Tauri 2.x + React 18 + TypeScript</div>
            <div className="about-item">Rust 后端: ssh2, russh, serde, tokio</div>
            <div className="about-item">智能运维 · MCP 协议 · 技能系统</div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default SettingsPage;
