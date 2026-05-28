use super::registry::{SkillResult, SkillSeverity};
use crate::ssh::session::SshSessionManager;
use serde_json::json;

pub struct StressTestAdvisor;

impl StressTestAdvisor {
    pub fn advise(
        session_manager: &SshSessionManager,
        connection_id: &str,
        target_url: &str,
        scenario: Option<&str>,
        concurrent: Option<u32>,
    ) -> Result<SkillResult, String> {
        let concurrency = concurrent.unwrap_or(100);
        let cmd = format!(
            "echo '===SYSTEM_LIMITS==='; \
             echo 'open_files:'; ulimit -n ; \
             echo 'max_procs:'; ulimit -u ; \
             echo '===SYSCTL==='; \
             sysctl net.core.somaxconn 2>/dev/null || echo 'N/A'; \
             sysctl net.ipv4.tcp_tw_reuse 2>/dev/null || echo 'N/A'; \
             sysctl net.ipv4.ip_local_port_range 2>/dev/null || echo 'N/A'; \
             echo '===PROCESS_LIMITS==='; \
             pid=$(pgrep -f '{url}' | head -1 2>/dev/null || echo ''); \
             if [ -n \"$pid\" ]; then cat /proc/$pid/limits 2>/dev/null | grep -E 'open files|processes' || echo 'no_proc_info'; fi ; \
             echo '===DB_CONN==='; \
             ss -tnp 2>/dev/null | grep -E ':(3306|5432|6379|27017)' | wc -l || echo '0'",
            url = target_url.trim_start_matches("http://").trim_start_matches("https://").split('/').next().unwrap_or("")
        );

        let result = session_manager.exec_command(connection_id, &cmd)?;

        let system_limits = Self::extract_section(&result.stdout, "SYSTEM_LIMITS");
        let sysctl = Self::extract_section(&result.stdout, "SYSCTL");
        let _process_limits = Self::extract_section(&result.stdout, "PROCESS_LIMITS");
        let db_conns = Self::extract_section(&result.stdout, "DB_CONN")
            .trim().parse::<u32>().unwrap_or(0);

        let mut recommendations: Vec<String> = Vec::new();

        // Analyze system limits
        let open_files: u32 = system_limits
            .lines()
            .find(|l| l.starts_with("open_files:"))
            .and_then(|l| l.split(':').nth(1))
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(1024);

        if (concurrency * 2) as u64 > open_files as u64 {
            recommendations.push(format!(
                "⚠ 文件描述符限制({})可能不足以支撑{}并发，建议设置 ulimit -n {}",
                open_files, concurrency, concurrency * 4
            ));
        }

        if !sysctl.contains("N/A") {
            if sysctl.contains("somaxconn") {
                let somaxconn = sysctl.lines()
                    .find(|l| l.contains("somaxconn"))
                    .and_then(|l| l.split('=').nth(1))
                    .and_then(|s| s.trim().parse::<u32>().ok())
                    .unwrap_or(128);
                if somaxconn < concurrency {
                    recommendations.push(format!(
                        "net.core.somaxconn({}) < 并发数({})，建议增大: sysctl -w net.core.somaxconn=1024",
                        somaxconn, concurrency
                    ));
                }
            }
        }

        if db_conns > (concurrency as f64 * 0.5) as u32 {
            recommendations.push(format!(
                "检测到大量数据库连接({})，建议启用连接池，合理配置连接数",
                db_conns
            ));
        }

        // Scenario recommendations
        recommendations.push("压测优化通用建议:".into());
        recommendations.push("  1. 确保应用使用异步非阻塞IO处理请求".into());
        recommendations.push("  2. 配置合理的连接池大小(数据库/Redis/HTTP客户端)".into());
        recommendations.push("  3. 启用HTTP Keep-Alive减少连接开销".into());
        recommendations.push("  4. 使用缓存策略(本地缓存/分布式缓存)降低后端压力".into());
        recommendations.push("  5. 检查慢SQL并添加索引，考虑读写分离".into());
        recommendations.push("  6. 静态资源使用CDN加速".into());
        recommendations.push("  7. 配置合理的GC策略，避免Full GC导致的卡顿".into());
        recommendations.push("  8. 使用消息队列削峰填谷".into());

        let severity = if !recommendations.iter().any(|r| r.starts_with("⚠")) {
            SkillSeverity::Info
        } else {
            SkillSeverity::Warning
        };

        Ok(SkillResult {
            success: true,
            skill_id: "stress_test_advisor".into(),
            summary: format!(
                "压测建议分析完成: 目标{}, 建议并发{}, 系统限制open_files={}",
                target_url, concurrency, open_files
            ),
            details: json!({
                "target_url": target_url,
                "scenario": scenario.unwrap_or("http_load"),
                "concurrent": concurrency,
                "system_limits": {
                    "open_files": open_files,
                    "details": system_limits
                },
                "kernel_params": sysctl,
                "db_connections": db_conns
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
}
