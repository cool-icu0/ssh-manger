use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: SkillCategory,
    pub required_tools: Vec<String>,
    pub parameters: Vec<SkillParameter>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SkillCategory {
    Monitoring,
    Diagnosis,
    Performance,
    Security,
    Management,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillParameter {
    pub name: String,
    pub param_type: String,
    pub description: String,
    pub required: bool,
    pub default: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillResult {
    pub success: bool,
    pub skill_id: String,
    pub summary: String,
    pub details: serde_json::Value,
    pub recommendations: Vec<String>,
    pub severity: SkillSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SkillSeverity {
    Info,
    Warning,
    Critical,
}

impl SkillInfo {
    pub fn all_skills() -> Vec<SkillInfo> {
        vec![
            SkillInfo {
                id: "log_analyzer".into(),
                name: "日志分析".into(),
                description: "智能分析服务器日志，识别错误模式、异常行为，生成分析报告".into(),
                category: SkillCategory::Diagnosis,
                required_tools: vec!["ssh_exec".into(), "sftp_read".into()],
                parameters: vec![
                    SkillParameter {
                        name: "log_path".into(),
                        param_type: "string".into(),
                        description: "日志文件路径".into(),
                        required: true,
                        default: None,
                    },
                    SkillParameter {
                        name: "pattern".into(),
                        param_type: "string".into(),
                        description: "可选的过滤正则表达式".into(),
                        required: false,
                        default: None,
                    },
                    SkillParameter {
                        name: "tail_lines".into(),
                        param_type: "number".into(),
                        description: "读取最后N行".into(),
                        required: false,
                        default: Some("1000".into()),
                    },
                ],
            },
            SkillInfo {
                id: "health_checker".into(),
                name: "系统健康度巡检".into(),
                description: "全面检查服务器健康状态，包括CPU、内存、磁盘、网络、进程等".into(),
                category: SkillCategory::Monitoring,
                required_tools: vec!["ssh_exec".into()],
                parameters: vec![
                    SkillParameter {
                        name: "check_type".into(),
                        param_type: "string".into(),
                        description: "巡检类型: full/basic/custom".into(),
                        required: false,
                        default: Some("full".into()),
                    },
                ],
            },
            SkillInfo {
                id: "memory_profiler".into(),
                name: "内存泄漏排查".into(),
                description: "诊断进程内存使用，检测内存泄漏风险，提供优化建议".into(),
                category: SkillCategory::Diagnosis,
                required_tools: vec!["ssh_exec".into()],
                parameters: vec![
                    SkillParameter {
                        name: "pid".into(),
                        param_type: "number".into(),
                        description: "目标进程ID".into(),
                        required: false,
                        default: None,
                    },
                    SkillParameter {
                        name: "process_name".into(),
                        param_type: "string".into(),
                        description: "进程名称".into(),
                        required: false,
                        default: None,
                    },
                    SkillParameter {
                        name: "duration_sec".into(),
                        param_type: "number".into(),
                        description: "监控时长(秒)".into(),
                        required: false,
                        default: Some("60".into()),
                    },
                ],
            },
            SkillInfo {
                id: "trace_analyzer".into(),
                name: "链路耗时分析".into(),
                description: "分析复杂项目的请求链路，定位耗时最长的环节".into(),
                category: SkillCategory::Performance,
                required_tools: vec!["ssh_exec".into(), "sftp_read".into()],
                parameters: vec![
                    SkillParameter {
                        name: "service_name".into(),
                        param_type: "string".into(),
                        description: "服务名称".into(),
                        required: true,
                        default: None,
                    },
                    SkillParameter {
                        name: "trace_id".into(),
                        param_type: "string".into(),
                        description: "链路追踪ID".into(),
                        required: false,
                        default: None,
                    },
                ],
            },
            SkillInfo {
                id: "stress_test_advisor".into(),
                name: "压测优化建议".into(),
                description: "分析压测结果，提供数据库、缓存、代码层面的优化建议".into(),
                category: SkillCategory::Performance,
                required_tools: vec!["ssh_exec".into()],
                parameters: vec![
                    SkillParameter {
                        name: "target_url".into(),
                        param_type: "string".into(),
                        description: "目标服务URL".into(),
                        required: true,
                        default: None,
                    },
                    SkillParameter {
                        name: "scenario".into(),
                        param_type: "string".into(),
                        description: "压测场景描述".into(),
                        required: false,
                        default: Some("http_load".into()),
                    },
                    SkillParameter {
                        name: "concurrent".into(),
                        param_type: "number".into(),
                        description: "并发数".into(),
                        required: false,
                        default: Some("100".into()),
                    },
                ],
            },
        ]
    }
}
