import { create } from "zustand";
import type { JsonRpcRequest, JsonRpcResponse, McpTool, McpPrompt } from "@/types/mcp";
import { invoke } from "@tauri-apps/api/core";

interface McpStore {
  tools: McpTool[];
  prompts: McpPrompt[];
  initialized: boolean;
  responses: JsonRpcResponse[];
  loadTools: () => Promise<void>;
  loadPrompts: () => Promise<void>;
  sendRequest: (request: JsonRpcRequest) => Promise<JsonRpcResponse>;
}

export const useMcpStore = create<McpStore>((set, get) => ({
  tools: [],
  prompts: [],
  initialized: false,
  responses: [],

  loadTools: async () => {
    const tools: McpTool[] = await invoke("mcp_get_tools");
    set({ tools, initialized: true });
  },

  loadPrompts: async () => {
    const prompts: McpPrompt[] = await invoke("mcp_get_prompts");
    set({ prompts });
  },

  sendRequest: async (request) => {
    const response: JsonRpcResponse = await invoke("mcp_request", { request });
    set((state) => ({
      responses: [...state.responses.slice(-50), response],
    }));
    return response;
  },
}));
