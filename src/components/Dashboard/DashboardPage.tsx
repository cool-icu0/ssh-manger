import React, { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Server, Terminal, Activity, Zap, Rocket, TrendingUp, Clock } from "lucide-react";
import { useSshStore } from "@/stores/sshStore";
import { useMcpStore } from "@/stores/mcpStore";
import { invoke } from "@tauri-apps/api/core";
import type { SkillInfo, SkillResult } from "@/types/skills";
import type { DeployConfig } from "@/types/deploy";

const DashboardPage: React.FC = () => {
  const { connections, activeConnectionId } = useSshStore();
  const { tools } = useMcpStore();
  const navigate = useNavigate();
  const [skills, setSkills] = useState<SkillInfo[]>([]);
  const [stats, setStats] = useState({
    connections: 0,
    tools: 0,
    skills: 0,
    deployConfigs: 0,
  });

  useEffect(() => {
    invoke<SkillInfo[]>("skills_list").then((s) => {
      setSkills(s);
      invoke<DeployConfig[]>("deploy_list_configs").then((configs) => {
        setStats({
          connections: connections.length,
          tools: tools.length,
          skills: s.length,
          deployConfigs: configs.length,
        });
      });
    });
  }, []);

  const quickActions = [
    { icon: <Terminal size={20} />, label: "SSH 终端", path: "/ssh", color: "#7aa2f7" },
    { icon: <Zap size={20} />, label: "健康巡检", path: "/skills", color: "#9ece6a" },
    { icon: <Activity size={20} />, label: "MCP 服务", path: "/mcp", color: "#ad8ee6" },
    { icon: <Rocket size={20} />, label: "自动部署", path: "/deploy", color: "#e0af68" },
  ];

  return (
    <div className="dashboard-page">
      <div className="dashboard-header">
        <h2><Server size={24} /> 控制台</h2>
        <p>CC_tools 智能运维管理平台 — 您的云服务器智能机器人</p>
      </div>

      <div className="stats-grid">
        <div className="stat-card" onClick={() => navigate("/ssh")}>
          <div className="stat-icon" style={{ background: "rgba(122,162,247,0.15)" }}>
            <Server size={24} color="#7aa2f7" />
          </div>
          <div className="stat-info">
            <span className="stat-value">{connections.length}</span>
            <span className="stat-label">服务器连接</span>
          </div>
        </div>
        <div className="stat-card" onClick={() => navigate("/mcp")}>
          <div className="stat-icon" style={{ background: "rgba(173,142,230,0.15)" }}>
            <Activity size={24} color="#ad8ee6" />
          </div>
          <div className="stat-info">
            <span className="stat-value">{tools.length}</span>
            <span className="stat-label">MCP 工具</span>
          </div>
        </div>
        <div className="stat-card" onClick={() => navigate("/skills")}>
          <div className="stat-icon" style={{ background: "rgba(158,206,106,0.15)" }}>
            <Zap size={24} color="#9ece6a" />
          </div>
          <div className="stat-info">
            <span className="stat-value">{skills.length}</span>
            <span className="stat-label">运维技能</span>
          </div>
        </div>
        <div className="stat-card" onClick={() => navigate("/deploy")}>
          <div className="stat-icon" style={{ background: "rgba(224,175,104,0.15)" }}>
            <Rocket size={24} color="#e0af68" />
          </div>
          <div className="stat-info">
            <span className="stat-value">{stats.deployConfigs}</span>
            <span className="stat-label">部署配置</span>
          </div>
        </div>
      </div>

      <div className="dashboard-grid">
        <div className="dashboard-section">
          <h3>快捷操作</h3>
          <div className="quick-actions">
            {quickActions.map((action, i) => (
              <button key={i} className="quick-action-btn" onClick={() => navigate(action.path)}>
                <span className="qa-icon" style={{ color: action.color }}>{action.icon}</span>
                <span className="qa-label">{action.label}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="dashboard-section">
          <h3>活跃连接</h3>
          {connections.length === 0 ? (
            <div className="empty-inline">
              <Server size={24} />
              <p>暂无连接，前往 SSH 页面添加</p>
            </div>
          ) : (
            <div className="active-list">
              {connections.slice(0, 5).map((conn) => (
                <div
                  key={conn.id}
                  className={`active-item ${conn.id === activeConnectionId ? "active" : ""}`}
                  onClick={() => navigate(`/ssh/terminal/${conn.id}`)}
                >
                  <span className={`status-dot ${conn.id === activeConnectionId ? "online" : ""}`} />
                  <span className="active-name">{conn.name}</span>
                  <span className="active-host">{conn.host}:{conn.port}</span>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="dashboard-section">
          <h3>可用技能</h3>
          <div className="skills-mini">
            {skills.slice(0, 6).map((skill) => (
              <div key={skill.id} className="skill-mini-item" onClick={() => navigate("/skills")}>
                <Zap size={14} color="#9ece6a" />
                <div>
                  <span className="skill-mini-name">{skill.name}</span>
                  <span className="skill-mini-desc">{skill.description.slice(0, 30)}...</span>
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="dashboard-section">
          <h3>关于 CC_tools</h3>
          <div className="about-info">
            <div className="about-item">
              <Server size={16} />
              <span>基于 Tauri + React + TypeScript 构建</span>
            </div>
            <div className="about-item">
              <Activity size={16} />
              <span>内置 MCP 协议支持，可扩展 AI 运维能力</span>
            </div>
            <div className="about-item">
              <Zap size={16} />
              <span>日志分析 · 健康巡检 · 内存诊断 · 链路追踪 · 压测建议</span>
            </div>
            <div className="about-item">
              <Rocket size={16} />
              <span>Node.js 自动传包 · 地址默认记忆 · 一键部署</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default DashboardPage;
