import { create } from "zustand";
import type { DeployConfig, DeployLogRecord } from "@/types/deploy";
import { invoke } from "@tauri-apps/api/core";

interface DeployStore {
  configs: DeployConfig[];
  rememberedPaths: string[];
  deployLogs: DeployLogRecord[];
  loading: boolean;
  loadConfigs: () => Promise<void>;
  saveConfig: (config: DeployConfig) => Promise<void>;
  deleteConfig: (id: string) => Promise<void>;
  rememberPath: (path: string) => Promise<void>;
  loadRememberedPaths: () => Promise<void>;
  loadDeployLogs: () => Promise<void>;
  clearDeployLogs: () => Promise<void>;
}

export const useDeployStore = create<DeployStore>((set) => ({
  configs: [],
  rememberedPaths: [],
  deployLogs: [],
  loading: false,

  loadConfigs: async () => {
    const configs: DeployConfig[] = await invoke("deploy_list_configs");
    set({ configs });
  },

  saveConfig: async (config) => {
    await invoke("deploy_save_config", { config });
    set((state) => ({
      configs: state.configs.some((c) => c.id === config.id)
        ? state.configs.map((c) => (c.id === config.id ? config : c))
        : [...state.configs, config],
    }));
  },

  deleteConfig: async (id) => {
    await invoke("deploy_delete_config", { configId: id });
    set((state) => ({ configs: state.configs.filter((c) => c.id !== id) }));
  },

  rememberPath: async (path) => {
    const paths: string[] = await invoke("remember_path", { path });
    set({ rememberedPaths: paths });
  },

  loadRememberedPaths: async () => {
    const paths: string[] = await invoke("get_remembered_paths");
    set({ rememberedPaths: paths });
  },

  loadDeployLogs: async () => {
    const logs: DeployLogRecord[] = await invoke("get_deploy_logs");
    set({ deployLogs: logs });
  },

  clearDeployLogs: async () => {
    await invoke("clear_deploy_logs");
    set({ deployLogs: [] });
  },
}));
