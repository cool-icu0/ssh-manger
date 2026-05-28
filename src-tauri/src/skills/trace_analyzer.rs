use super::registry::{SkillResult, SkillSeverity};
use crate::ssh::session::SshSessionManager;
use serde_json::json;

pub struct TraceAnalyzer;

impl TraceAnalyzer {
    pub fn analyze(
        session_manager: &SshSessionManager,
        connection_id: &str,
        service_name: &str,
        trace_id: Option<&str>,
    ) -> Result<SkillResult, String> {
        let log_dir = "/var/log";
        let cmd = format!(
            "echo '===SERVICE_CHECK==='; \
             ps aux | grep '{svc}' | grep -v grep | head -5 ; \
             echo '===PORT_CHECK==='; \
             ss -tlnp | grep -i '{svc}' 2>/dev/null || netstat -tlnp 2>/dev/null | grep -i '{svc}' || echo 'no_port' ; \
             echo '===LOG_SIZE==='; \
             find {log_dir} -name '*{svc}*' -type f 2>/dev/null | head -10 | xargs ls -lh 2>/dev/null ; \
             echo '===LATEST_LOGS==='; \
             find {log_dir} -name '*{svc}*' -type f 2>/dev/null | head -1 | xargs tail -50 2>/dev/null ; \
             echo '===RESPONSE_TIMES==='; \
             find {log_dir} -name '*{svc}*' -type f 2>/dev/null | head -1 | xargs grep -oP 'time=\\K[0-9.]+|duration=\\K[0-9.]+|latency=\\K[0-9.]+|cost=\\K[0-9.]+|took \\K[0-9.]+' 2>/dev/null || echo 'no_data'",
            svc = service_name,
            log_dir = log_dir
        );

        let result = session_manager.exec_command(connection_id, &cmd)?;

        let service_check = Self::extract_section(&result.stdout, "SERVICE_CHECK");
        let port_check = Self::extract_section(&result.stdout, "PORT_CHECK");
        let log_size = Self::extract_section(&result.stdout, "LOG_SIZE");
        let latest_logs = Self::extract_section(&result.stdout, "LATEST_LOGS");
        let response_times_raw = Self::extract_section(&result.stdout, "RESPONSE_TIMES");

        let service_alive = !service_check.is_empty() && !port_check.contains("no_port");
        let response_stats = Self::compute_response_stats(&response_times_raw);

        let mut recommendations: Vec<String> = Vec::new();
        let severity;

        if !service_alive {
            severity = SkillSeverity::Critical;
            recommendations.push(format!("服务 {} 未检测到运行进程或监听端口", service_name));
            recommendations.push("请检查服务是否已启动，查看启动日志排查问题".into());
        } else {
            let avg_time = response_stats.get("avg").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let max_time = response_stats.get("max").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let count = response_stats.get("count").and_then(|v| v.as_u64()).unwrap_or(0);

            if avg_time > 1000.0 {
                severity = SkillSeverity::Critical;
                recommendations.push(format!("严重性能问题: 平均响应时间 {:.0}ms，最大 {:.0}ms", avg_time, max_time));
                recommendations.push("链路耗时优化建议:".into());
                recommendations.push("  1. 检查数据库慢查询，添加必要索引".into());
                recommendations.push("  2. 检查外部API调用是否超时，增加超时控制和熔断".into());
                recommendations.push("  3. 检查是否有N+1查询问题".into());
                recommendations.push("  4. 考虑添加缓存层(Redis等)减少重复计算".into());
            } else if avg_time > 500.0 {
                severity = SkillSeverity::Warning;
                recommendations.push(format!("性能需要关注: 平均响应时间 {:.0}ms", avg_time));
                recommendations.push("建议分析慢请求日志，定位高耗时操作".into());
            } else {
                severity = SkillSeverity::Info;
                if count > 0 {
                    recommendations.push(format!("服务响应正常: 平均 {:.0}ms，共分析 {} 条请求记录", avg_time, count));
                } else {
                    recommendations.push("未发现响应时间日志，建议检查日志配置".into());
                }
            }

            if !latest_logs.is_empty() {
                if latest_logs.contains("OutOfMemory") || latest_logs.contains("OOM") {
                    recommendations.push("检测到OOM相关日志，建议执行内存泄漏排查".into());
                }
                if latest_logs.contains("connection pool") && latest_logs.contains("exhausted") {
                    recommendations.push("检测到连接池耗尽，建议增大连接池配置".into());
                }
            }
        }

        Ok(SkillResult {
            success: true,
            skill_id: "trace_analyzer".into(),
            summary: format!(
                "链路分析完成: 服务{}运行中, 分析{}条请求",
                if service_alive { "" } else { "未" },
                response_stats.get("count").and_then(|v| v.as_u64()).unwrap_or(0)
            ),
            details: json!({
                "service_name": service_name,
                "trace_id": trace_id,
                "is_alive": service_alive,
                "service_processes": service_check,
                "listening_ports": port_check,
                "log_files": log_size,
                "response_stats": response_stats,
                "latest_logs": latest_logs,
            }),
            recommendations,
            severity,
        })
    }

    fn extract_section(output: &str, marker: &str) -> String {
        let start_marker = format!("==={}===", marker);
        let end_marker = "===";
        let start = output.find(&start_marker);
        if start.is_none() {
            return String::new();
        }
        let content_start = start.unwrap() + start_marker.len() + 1;
        let remaining = &output[content_start..];
        let end = remaining.find(end_marker).unwrap_or(remaining.len());
        remaining[..end].trim().to_string()
    }

    fn compute_response_stats(data: &str) -> serde_json::Value {
        if data.is_empty() || data == "no_data" {
            return json!({"count": 0, "avg": 0, "min": 0, "max": 0});
        }
        let values: Vec<f64> = data
            .lines()
            .filter_map(|line| line.trim().parse::<f64>().ok())
            .collect();
        if values.is_empty() {
            return json!({"count": 0, "avg": 0, "min": 0, "max": 0});
        }
        let count = values.len() as u64;
        let sum: f64 = values.iter().sum();
        let avg = sum / count as f64;
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        json!({"count": count, "avg": (avg * 100.0).round() / 100.0, "min": min, "max": max})
    }
}
