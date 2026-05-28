import React, { useState } from "react";
import { Outlet, useNavigate, useLocation } from "react-router-dom";
import {
  Terminal, FolderOpen, Activity, Zap,
  Rocket, LayoutDashboard, Server, ChevronLeft,
  ChevronRight, Settings
} from "lucide-react";

interface NavItem {
  path: string;
  label: string;
  icon: React.ReactNode;
  badge?: string;
}

const navItems: NavItem[] = [
  { path: "/", label: "控制台", icon: <LayoutDashboard size={20} /> },
  { path: "/ssh", label: "SSH 终端", icon: <Terminal size={20} /> },
  { path: "/sftp", label: "SFTP 文件", icon: <FolderOpen size={20} /> },
  { path: "/skills", label: "智能技能", icon: <Zap size={20} /> },
  { path: "/mcp", label: "MCP 服务", icon: <Activity size={20} /> },
  { path: "/deploy", label: "自动部署", icon: <Rocket size={20} /> },
];

const Layout: React.FC = () => {
  const [collapsed, setCollapsed] = useState(false);
  const navigate = useNavigate();
  const location = useLocation();

  return (
    <div className="app-layout">
      <aside className={`sidebar ${collapsed ? "collapsed" : ""}`}>
        <div className="sidebar-header">
          <div className="sidebar-logo">
            <Server size={24} />
            {!collapsed && <span className="logo-text">CC_tools</span>}
          </div>
          <button
            className="sidebar-toggle"
            onClick={() => setCollapsed(!collapsed)}
          >
            {collapsed ? <ChevronRight size={16} /> : <ChevronLeft size={16} />}
          </button>
        </div>
        <nav className="sidebar-nav">
          {navItems.map((item) => (
            <button
              key={item.path}
              className={`nav-item ${location.pathname === item.path ? "active" : ""}`}
              onClick={() => navigate(item.path)}
              title={collapsed ? item.label : undefined}
            >
              <span className="nav-icon">{item.icon}</span>
              {!collapsed && (
                <span className="nav-label">{item.label}</span>
              )}
              {item.badge && !collapsed && (
                <span className="nav-badge">{item.badge}</span>
              )}
            </button>
          ))}
        </nav>
        <div className="sidebar-footer">
          <button
            className={`nav-item ${location.pathname === "/settings" ? "active" : ""}`}
            onClick={() => navigate("/settings")}
            title={collapsed ? "设置" : undefined}
          >
            <span className="nav-icon"><Settings size={20} /></span>
            {!collapsed && <span className="nav-label">设置</span>}
          </button>
        </div>
      </aside>
      <main className="main-content">
        <Outlet />
      </main>
    </div>
  );
};

export default Layout;
