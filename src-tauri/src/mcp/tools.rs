use super::protocol::McpTool;
use serde_json::{json, Value};

pub fn get_all_tools() -> Vec<McpTool> {
    vec![
        McpTool {
            name: "ssh_exec".to_string(),
            description: "通过SSH在远程服务器上执行命令".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "要执行的Shell命令"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["command"]
            }),
        },
        McpTool {
            name: "log_analysis".to_string(),
            description: "分析服务器日志文件，识别错误、警告和异常模式".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "log_path": {
                        "type": "string",
                        "description": "日志文件路径"
                    },
                    "pattern": {
                        "type": "string",
                        "description": "可选的过滤模式(正则表达式)"
                    },
                    "tail_lines": {
                        "type": "number",
                        "description": "读取最后N行，默认1000"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["log_path", "connection_id"]
            }),
        },
        McpTool {
            name: "health_check".to_string(),
            description: "执行系统健康度巡检，检查CPU、内存、磁盘、网络等指标".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "check_type": {
                        "type": "string",
                        "enum": ["full", "basic", "custom"],
                        "description": "巡检类型：full(全面)/basic(基础)/custom(自定义)"
                    },
                    "checks": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "当check_type为custom时，指定要执行的检查项"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["connection_id"]
            }),
        },
        McpTool {
            name: "memory_diagnosis".to_string(),
            description: "内存泄漏排查与诊断，分析进程内存使用趋势".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "pid": {
                        "type": "number",
                        "description": "目标进程ID"
                    },
                    "process_name": {
                        "type": "string",
                        "description": "进程名称(与pid二选一)"
                    },
                    "duration_sec": {
                        "type": "number",
                        "description": "监控时长(秒)，默认60"
                    },
                    "sample_interval": {
                        "type": "number",
                        "description": "采样间隔(秒)，默认5"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["connection_id"]
            }),
        },
        McpTool {
            name: "trace_analysis".to_string(),
            description: "复杂项目链路耗时分析，识别性能瓶颈".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "service_name": {
                        "type": "string",
                        "description": "服务名称"
                    },
                    "trace_id": {
                        "type": "string",
                        "description": "链路追踪ID"
                    },
                    "log_dir": {
                        "type": "string",
                        "description": "日志目录路径，默认/var/log"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["service_name", "connection_id"]
            }),
        },
        McpTool {
            name: "stress_test_advice".to_string(),
            description: "项目压测分析与优化建议".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_url": {
                        "type": "string",
                        "description": "目标服务URL"
                    },
                    "scenario": {
                        "type": "string",
                        "description": "压测场景描述"
                    },
                    "concurrent": {
                        "type": "number",
                        "description": "并发数"
                    },
                    "duration_sec": {
                        "type": "number",
                        "description": "压测时长(秒)"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["target_url", "connection_id"]
            }),
        },
        McpTool {
            name: "sftp_list".to_string(),
            description: "列出远程服务器上的文件和目录".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "远程目录路径"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["path", "connection_id"]
            }),
        },
        McpTool {
            name: "sftp_read".to_string(),
            description: "读取远程服务器上的文件内容".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "远程文件路径"
                    },
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["path", "connection_id"]
            }),
        },
        McpTool {
            name: "system_info".to_string(),
            description: "获取远程服务器的系统基本信息".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "connection_id": {
                        "type": "string",
                        "description": "SSH连接ID"
                    }
                },
                "required": ["connection_id"]
            }),
        },
    ]
}

pub fn execute_tool(tool_name: &str, _arguments: &Value) -> Result<String, String> {
    let tool_description = get_all_tools()
        .into_iter()
        .find(|t| t.name == tool_name)
        .map(|t| t.description)
        .unwrap_or_default();

    let args_str = serde_json::to_string_pretty(_arguments).unwrap_or_default();

    Ok(format!(
        "[{}] {}\n\n参数:\n{}\n\n此工具将在Rust后端执行对应的技能脚本。",
        tool_name, tool_description, args_str
    ))
}
