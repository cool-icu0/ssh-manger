import { create } from "zustand";
import type { SshConnectionConfig, ExecResult } from "@/types/ssh";
import { invoke } from "@tauri-apps/api/core";

interface SshStore {
  connections: SshConnectionConfig[];
  activeConnectionId: string | null;
  shellChannels: Map<string, string>;
  loading: boolean;
  addConnection: (config: SshConnectionConfig) => Promise<void>;
  removeConnection: (id: string) => Promise<void>;
  loadConnections: () => Promise<void>;
  deleteConnection: (id: string) => Promise<void>;
  connect: (config: SshConnectionConfig) => Promise<string>;
  disconnect: (connectionId: string) => Promise<void>;
  executeCommand: (connectionId: string, command: string) => Promise<ExecResult>;
  openShell: (connectionId: string) => Promise<string>;
  shellWrite: (channelId: string, data: string) => Promise<void>;
  shellRead: (channelId: string) => Promise<string>;
  setActiveConnection: (id: string | null) => void;
}

export const useSshStore = create<SshStore>((set, get) => ({
  connections: [],
  activeConnectionId: null,
  shellChannels: new Map(),
  loading: false,

  addConnection: async (config) => {
    set((state) => ({
      connections: [...state.connections.filter((c) => c.id !== config.id), config],
    }));
  },

  removeConnection: async (id) => {
    set((state) => ({
      connections: state.connections.filter((c) => c.id !== id),
      activeConnectionId: state.activeConnectionId === id ? null : state.activeConnectionId,
    }));
  },

  loadConnections: async () => {
    try {
      const config: { connections: SshConnectionConfig[] } = await invoke("config_get");
      set({ connections: config.connections || [] });
    } catch (e) {
      console.error("加载连接配置失败:", e);
    }
  },

  deleteConnection: async (id) => {
    try {
      await invoke("delete_connection", { connectionId: id });
      set((state) => ({
        connections: state.connections.filter((c) => c.id !== id),
        activeConnectionId: state.activeConnectionId === id ? null : state.activeConnectionId,
      }));
    } catch (e: any) {
      alert(`删除连接失败: ${e}`);
    }
  },

  connect: async (config) => {
    set({ loading: true });
    try {
      const connId: string = await invoke("ssh_connect", { config });
      set((state) => ({
        connections: [...state.connections.filter((c) => c.id !== config.id), config],
        activeConnectionId: connId,
      }));
      return connId;
    } finally {
      set({ loading: false });
    }
  },

  disconnect: async (connectionId) => {
    await invoke("ssh_disconnect", { connectionId });
    set((state) => ({
      activeConnectionId: state.activeConnectionId === connectionId ? null : state.activeConnectionId,
    }));
  },

  executeCommand: async (connectionId, command) => {
    return invoke<ExecResult>("ssh_exec", { connectionId, command });
  },

  openShell: async (connectionId) => {
    const channelId: string = await invoke("ssh_open_shell", { connectionId });
    set((state) => {
      const newChannels = new Map(state.shellChannels);
      newChannels.set(connectionId, channelId);
      return { shellChannels: newChannels };
    });
    return channelId;
  },

  shellWrite: async (channelId, data) => {
    return invoke("ssh_shell_write", { channelId, data });
  },

  shellRead: async (channelId) => {
    return invoke<string>("ssh_shell_read", { channelId });
  },

  setActiveConnection: (id) => set({ activeConnectionId: id }),
}));
