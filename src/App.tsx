import React, { useEffect } from "react";
import { Routes, Route } from "react-router-dom";
import Layout from "@/components/Layout/Layout";
import DashboardPage from "@/components/Dashboard/DashboardPage";
import SSHPage from "@/components/SSH/SSHPage";
import TerminalPage from "@/components/SSH/Terminal";
import SftpPage from "@/components/SFTP/SftpPage";
import SkillsPage from "@/components/Skills/SkillsPage";
import McpPage from "@/components/MCP/McpPage";
import DeployPage from "@/components/Deploy/DeployPage";
import SettingsPage from "@/components/Layout/SettingsPage";
import { useMcpStore } from "@/stores/mcpStore";
import { useDeployStore } from "@/stores/deployStore";
import { useSshStore } from "@/stores/sshStore";

const App: React.FC = () => {
  const loadTools = useMcpStore((s) => s.loadTools);
  const loadRememberedPaths = useDeployStore((s) => s.loadRememberedPaths);
  const loadConnections = useSshStore((s) => s.loadConnections);

  useEffect(() => {
    loadTools();
    loadRememberedPaths();
    loadConnections();
  }, []);

  return (
    <Routes>
      <Route path="/" element={<Layout />}>
        <Route index element={<DashboardPage />} />
        <Route path="ssh" element={<SSHPage />}>
          <Route path="terminal/:connectionId" element={<TerminalPage />} />
        </Route>
        <Route path="sftp" element={<SftpPage />} />
        <Route path="skills" element={<SkillsPage />} />
        <Route path="mcp" element={<McpPage />} />
        <Route path="deploy" element={<DeployPage />} />
        <Route path="settings" element={<SettingsPage />} />
      </Route>
    </Routes>
  );
};

export default App;
