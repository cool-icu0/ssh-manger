use serde::Serialize;
use super::protocol::*;
use super::tools::get_all_tools;

pub struct McpServer {
    pub info: McpServerInfo,
    pub prompts: Vec<McpPrompt>,
    pub resources: Vec<McpResource>,
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            info: McpServerInfo {
                name: "CC_tools MCP Server".to_string(),
                version: "1.0.0".to_string(),
                description: "CC_tools 智能运维 MCP 服务 — 提供服务器日志分析、健康巡检、内存诊断、链路追踪、压测建议等运维能力".to_string(),
            },
            prompts: Self::build_prompts(),
            resources: Self::build_resources(),
        }
    }

    fn build_prompts() -> Vec<McpPrompt> {
        vec![
            McpPrompt {
                name: "log_analysis".to_string(),
                description: "分析服务器日志，识别错误模式和异常".to_string(),
                arguments: Some(vec![
                    McpPromptArgument {
                        name: "log_path".to_string(),
                        description: "日志文件路径".to_string(),
                        required: true,
                    },
                    McpPromptArgument {
                        name: "pattern".to_string(),
                        description: "可选：日志匹配模式".to_string(),
                        required: false,
                    },
                ]),
            },
            McpPrompt {
                name: "health_check".to_string(),
                description: "执行系统健康度巡检".to_string(),
                arguments: Some(vec![
                    McpPromptArgument {
                        name: "check_type".to_string(),
                        description: "巡检类型：full/basic/custom".to_string(),
                        required: false,
                    },
                ]),
            },
            McpPrompt {
                name: "memory_diagnosis".to_string(),
                description: "内存泄漏排查与诊断".to_string(),
                arguments: Some(vec![
                    McpPromptArgument {
                        name: "pid".to_string(),
                        description: "目标进程ID".to_string(),
                        required: true,
                    },
                    McpPromptArgument {
                        name: "duration_sec".to_string(),
                        description: "监控时长(秒)".to_string(),
                        required: false,
                    },
                ]),
            },
            McpPrompt {
                name: "trace_analysis".to_string(),
                description: "复杂项目链路耗时分析".to_string(),
                arguments: Some(vec![
                    McpPromptArgument {
                        name: "trace_id".to_string(),
                        description: "链路追踪ID".to_string(),
                        required: false,
                    },
                    McpPromptArgument {
                        name: "service_name".to_string(),
                        description: "服务名称".to_string(),
                        required: true,
                    },
                ]),
            },
            McpPrompt {
                name: "stress_test_advice".to_string(),
                description: "项目压测优化建议".to_string(),
                arguments: Some(vec![
                    McpPromptArgument {
                        name: "target_url".to_string(),
                        description: "目标服务URL".to_string(),
                        required: true,
                    },
                    McpPromptArgument {
                        name: "scenario".to_string(),
                        description: "压测场景描述".to_string(),
                        required: false,
                    },
                ]),
            },
        ]
    }

    fn build_resources() -> Vec<McpResource> {
        vec![
            McpResource {
                uri: "cc-tools://dashboard/system-overview".to_string(),
                name: "System Overview".to_string(),
                description: "服务器系统概览信息".to_string(),
                mime_type: Some("application/json".to_string()),
            },
            McpResource {
                uri: "cc-tools://logs/recent-errors".to_string(),
                name: "Recent Errors".to_string(),
                description: "最近的错误日志摘要".to_string(),
                mime_type: Some("application/json".to_string()),
            },
        ]
    }

    pub fn handle_request(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request),
            "tools/list" => self.handle_list_tools(request),
            "tools/call" => self.handle_tool_call(request),
            "prompts/list" => self.handle_list_prompts(request),
            "resources/list" => self.handle_list_resources(request),
            _ => JsonRpcResponse::error(
                request.id.clone(),
                -32601,
                format!("Method not found: {}", request.method),
            ),
        }
    }

    fn handle_initialize(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        let result = McpInitializeResult {
            protocol_version: "2024-11-05".to_string(),
            capabilities: McpCapabilities {
                tools: Some(McpToolsCapability {
                    list_changed: true,
                }),
                resources: Some(McpResourcesCapability {
                    subscribe: false,
                    list_changed: false,
                }),
                prompts: Some(McpPromptsCapability {
                    list_changed: false,
                }),
            },
            server_info: self.info.clone(),
        };
        JsonRpcResponse::success(
            request.id.clone(),
            serde_json::to_value(result).unwrap_or_default(),
        )
    }

    fn handle_list_tools(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        let result = McpListToolsResult {
            tools: get_all_tools(),
        };
        JsonRpcResponse::success(
            request.id.clone(),
            serde_json::to_value(result).unwrap_or_default(),
        )
    }

    fn handle_tool_call(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        let params = request.params.as_ref().and_then(|p| {
            serde_json::from_value::<McpToolCall>(p.clone()).ok()
        });

        match params {
            Some(call) => {
                let result = super::tools::execute_tool(&call.name, &call.arguments);
                match result {
                    Ok(output) => JsonRpcResponse::success(
                        request.id.clone(),
                        serde_json::to_value(McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: output,
                            }],
                            is_error: false,
                        }).unwrap_or_default(),
                    ),
                    Err(e) => JsonRpcResponse::success(
                        request.id.clone(),
                        serde_json::to_value(McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: e,
                            }],
                            is_error: true,
                        }).unwrap_or_default(),
                    ),
                }
            }
            None => JsonRpcResponse::error(
                request.id.clone(),
                -32602,
                "Invalid params".to_string(),
            ),
        }
    }

    fn handle_list_prompts(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        #[derive(Serialize)]
        struct PromptsResult {
            prompts: Vec<McpPrompt>,
        }
        JsonRpcResponse::success(
            request.id.clone(),
            serde_json::to_value(PromptsResult {
                prompts: self.prompts.clone(),
            }).unwrap_or_default(),
        )
    }

    fn handle_list_resources(&self, request: &JsonRpcRequest) -> JsonRpcResponse {
        #[derive(Serialize)]
        struct ResourcesResult {
            resources: Vec<McpResource>,
        }
        JsonRpcResponse::success(
            request.id.clone(),
            serde_json::to_value(ResourcesResult {
                resources: self.resources.clone(),
            }).unwrap_or_default(),
        )
    }
}
