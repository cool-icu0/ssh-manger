import React, { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Activity, Server, Wrench, FileText, Send, Shield } from "lucide-react";
import { useMcpStore } from "@/stores/mcpStore";
import { useSshStore } from "@/stores/sshStore";

const McpPage: React.FC = () => {
  const { tools, prompts, loadTools, loadPrompts } = useMcpStore();
  const { activeConnectionId, connections, executeCommand } = useSshStore();
  const [log, setLog] = useState<string[]>([
    "CC_tools MCP Server v1.0.0 已就绪",
    `已注册 ${tools.length} 个工具, ${prompts.length} 个提示模板`,
    "输入 JSON-RPC 请求或选择工具执行",
    "",
  ]);
  const [requestInput, setRequestInput] = useState("");
  const [result, setResult] = useState<any>(null);
  const [selectedTool, setSelectedTool] = useState<string>("");
  const [toolArgs, setToolArgs] = useState("{}");
  const [selectedConnection, setSelectedConnection] = useState("");

  useEffect(() => {
    loadTools();
    loadPrompts();
  }, []);

  const connection = connections.find((c) => c.id === (selectedConnection || activeConnectionId));

  const addLog = (msg: string) => {
    setLog((prev) => [...prev.slice(-200), msg]);
  };

  const handleSendRequest = async () => {
    try {
      const request = JSON.parse(requestInput);
      // Auto-inject connection_id into params
      if (request.params && (selectedConnection || activeConnectionId)) {
        request.params.connection_id = selectedConnection || activeConnectionId;
      }
      const response = await invoke<any>("mcp_request", { request });
      setResult(response);
      addLog(`>> ${JSON.stringify(request)}`);
      addLog(`<< ${JSON.stringify(response, null, 2)}`);
    } catch (e: any) {
      addLog(`ERR: ${e}`);
    }
  };

  const handleQuickTool = async (toolName: string) => {
    const connId = selectedConnection || activeConnectionId;
    const params: any = { ...JSON.parse(toolArgs), connection_id: connId };

    const request = {
      jsonrpc: "2.0",
      id: Date.now(),
      method: "tools/call",
      params: {
        name: toolName,
        arguments: params,
      },
    };

    try {
      const response = await invoke<any>("mcp_request", { request });
      setResult(response);
      addLog(`>> 调用工具: ${toolName}`);
      addLog(`<< ${JSON.stringify(response, null, 2)}`);
    } catch (e: any) {
      addLog(`ERR: ${e}`);
    }
  };

  const handleInitServer = async () => {
    const request = {
      jsonrpc: "2.0",
      id: 1,
      method: "initialize",
      params: {
        protocol_version: "2024-11-05",
        capabilities: {},
        client_info: { name: "CC_tools", version: "1.0.0" },
      },
    };
    try {
      const response = await invoke<any>("mcp_request", { request });
      setResult(response);
      addLog("MCP Server Initialized:");
      addLog(JSON.stringify(response, null, 2));
    } catch (e: any) {
      addLog(`ERR: ${e}`);
    }
  };

  return (
    <div className="mcp-page">
      <div className="mcp-sidebar">
        <div className="mcp-sidebar-header">
          <h3><Activity size={18} /> MCP 工具列表</h3>
          <span className="tool-count">{tools.length}</span>
        </div>

        <div className="mcp-tool-list">
          {tools.map((tool) => (
            <div
              key={tool.name}
              className={`mcp-tool-item ${selectedTool === tool.name ? "selected" : ""}`}
              onClick={() => {
                setSelectedTool(tool.name);
                setToolArgs("{}");
              }}
            >
              <div className="tool-name">
                <Wrench size={14} />
                {tool.name}
              </div>
              <div className="tool-desc">{tool.description}</div>
            </div>
          ))}
        </div>

        <div className="mcp-connection-selector">
          <label>目标服务器:</label>
          <select
            value={selectedConnection || activeConnectionId || ""}
            onChange={(e) => setSelectedConnection(e.target.value)}
          >
            <option value="">选择连接...</option>
            {connections.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name} ({c.host})
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="mcp-main">
        <div className="mcp-toolbar">
          <button className="btn-primary" onClick={handleInitServer}>
            <Server size={14} /> 初始化 MCP
          </button>
          <button
            className="btn-primary"
            onClick={() => {
              const request = JSON.parse(`{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}`);
              invoke<any>("mcp_request", { request }).then((r) => {
                setResult(r);
                addLog(JSON.stringify(r, null, 2));
              });
            }}
          >
            <FileText size={14} /> 列出工具
          </button>
        </div>

        {selectedTool && (
          <div className="mcp-quick-exec">
            <h4>执行工具: {selectedTool}</h4>
            <textarea
              value={toolArgs}
              onChange={(e) => setToolArgs(e.target.value)}
              rows={5}
              placeholder='{"key": "value"}'
            />
            <button className="btn-run" onClick={() => handleQuickTool(selectedTool)}>
              <Send size={14} /> 执行
            </button>
          </div>
        )}

        <div className="mcp-raw">
          <h4>JSON-RPC 请求</h4>
          <textarea
            value={requestInput}
            onChange={(e) => setRequestInput(e.target.value)}
            rows={6}
            placeholder='{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"health_check","arguments":{"check_type":"full"}}}'
          />
          <button className="btn-run" onClick={handleSendRequest}>
            <Send size={14} /> 发送
          </button>
        </div>

        <div className="mcp-log">
          <div className="mcp-log-header">
            <h4>通信日志</h4>
            <button className="btn-text" onClick={() => setLog([])}>清空</button>
          </div>
          <div className="mcp-log-content">
            {log.map((line, i) => (
              <div
                key={i}
                className={`log-line ${line.startsWith(">>") ? "request" : line.startsWith("<<") ? "response" : line.startsWith("ERR") ? "error" : ""}`}
              >
                {line}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};

export default McpPage;
