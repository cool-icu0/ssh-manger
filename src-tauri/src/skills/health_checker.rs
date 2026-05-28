use super::registry::{SkillResult, SkillSeverity};
use crate::ssh::session::SshSessionManager;
use serde_json::json;

pub struct HealthChecker;

impl HealthChecker {
    pub fn check(
        session_manager: &SshSessionManager,
        connection_id: &str,
        check_type: &str,
    ) -> Result<SkillResult, String> {
        let cmds = match check_type {
            "full" => Self::full_check_commands(),
            "basic" => Self::basic_check_commands(),
            _ => Self::full_check_commands(),
        };

        let combined_cmd = cmds.join(" ; echo '===NEXT===' ; ");
        let result = session_manager.exec_command(connection_id, &combined_cmd)?;
        let sections: Vec<&str> = result.stdout.split("===NEXT===").collect();

        let cpu_info = sections.first().unwrap_or(&"N/A").trim();
        let mem_info = sections.get(1).unwrap_or(&"N/A").trim();
        let disk_info = sections.get(2).unwrap_or(&"N/A").trim();
        let load_info = sections.get(3).unwrap_or(&"N/A").trim();
        let net_info = sections.get(4).unwrap_or(&"N/A").trim();
        let proc_info = sections.get(5).unwrap_or(&"N/A").trim();

        let cpu_usage = Self::parse_cpu_usage(cpu_info);
        let mem_usage = Self::parse_mem_usage(mem_info);
        let disk_usage = Self::parse_disk_usage(disk_info);
        let top_processes = Self::parse_top_processes(proc_info);

        let mut recommendations: Vec<String> = Vec::new();
        let mut max_severity = SkillSeverity::Info;

        if cpu_usage > 90.0 {
            recommendations.push(format!("CPU使用率 {}% 过高，建议排查CPU密集型进程", cpu_usage));
            recommendations.push("考虑扩容或优化CPU密集型计算逻辑".into());
            max_severity = SkillSeverity::Critical;
        } else if cpu_usage > 70.0 {
            recommendations.push(format!("CPU使用率 {}% 偏高，建议关注负载趋势", cpu_usage));
            max_severity = SkillSeverity::Warning;
        }

        if mem_usage > 90.0 {
            recommendations.push(format!("内存使用率 {}% 过高，可能存在内存泄漏", mem_usage));
            recommendations.push("建议执行内存泄漏排查技能，分析进程内存使用".into());
            max_severity = SkillSeverity::Critical;
        } else if mem_usage > 75.0 {
            recommendations.push(format!("内存使用率 {}% 偏高", mem_usage));
            max_severity = if max_severity == SkillSeverity::Critical { SkillSeverity::Critical } else { SkillSeverity::Warning };
        }

        if disk_usage > 90.0 {
            recommendations.push(format!("磁盘使用率 {}% 过高，请及时清理或扩容", disk_usage));
            max_severity = SkillSeverity::Critical;
        } else if disk_usage > 80.0 {
            recommendations.push(format!("磁盘使用率 {}% 偏高，建议检查日志轮转和大文件", disk_usage));
            if max_severity != SkillSeverity::Critical {
                max_severity = SkillSeverity::Warning;
            }
        }

        if recommendations.is_empty() {
            recommendations.push("系统各项指标正常，运行状态良好".into());
        }

        Ok(SkillResult {
            success: true,
            skill_id: "health_checker".into(),
            summary: format!(
                "健康巡检完成: CPU {}%, 内存 {}%, 磁盘 {}%",
                cpu_usage, mem_usage, disk_usage
            ),
            details: json!({
                "check_type": check_type,
                "cpu": {
                    "usage_percent": cpu_usage,
                    "info": cpu_info
                },
                "memory": {
                    "usage_percent": mem_usage,
                    "info": mem_info
                },
                "disk": {
                    "usage_percent": disk_usage,
                    "info": disk_info
                },
                "load": {
                    "info": load_info
                },
                "network": {
                    "info": net_info
                },
                "top_processes": top_processes
            }),
            recommendations,
            severity: max_severity,
        })
    }

    fn full_check_commands() -> Vec<String> {
        vec![
            "echo 'CPU_INFO:'; top -bn1 | grep 'Cpu(s)' | awk '{print $2+$4}' 2>/dev/null || mpstat 1 1 | grep 'Average' | awk '{print 100-$NF}' 2>/dev/null || echo 'N/A'".into(),
            "echo 'MEM_INFO:'; free -m | grep Mem | awk '{printf \"Total: %sM Used: %sM Free: %sM Usage: %.1f%%\", $2, $3, $4, ($3/$2)*100}'".into(),
            "echo 'DISK_INFO:'; df -h / | tail -1 | awk '{printf \"Total: %s Used: %s Available: %s Usage: %s\", $2, $3, $4, $5}'".into(),
            "echo 'LOAD_INFO:'; uptime".into(),
            "echo 'NET_INFO:'; ss -tuln 2>/dev/null | head -20 || netstat -tuln 2>/dev/null | head -20".into(),
            "echo 'PROC_INFO:'; ps aux --sort=-%mem | head -6".into(),
        ]
    }

    fn basic_check_commands() -> Vec<String> {
        vec![
            "echo 'CPU_INFO:'; top -bn1 | grep 'Cpu(s)' | awk '{print $2+$4}' || echo 'N/A'".into(),
            "echo 'MEM_INFO:'; free -m | grep Mem | awk '{printf \"Total: %sM Used: %sM Usage: %.1f%%\", $2, $3, ($3/$2)*100}'".into(),
            "echo 'DISK_INFO:'; df -h / | tail -1 | awk '{print $5}'".into(),
            "echo 'LOAD_INFO:'; uptime".into(),
            "echo 'NET_INFO:'; ip addr show | grep 'inet ' | head -3".into(),
            "echo 'PROC_INFO:'; ps aux --sort=-%cpu | head -4".into(),
        ]
    }

    fn parse_cpu_usage(info: &str) -> f64 {
        info.lines()
            .filter_map(|line| line.trim().parse::<f64>().ok())
            .next()
            .unwrap_or(0.0)
    }

    fn parse_mem_usage(info: &str) -> f64 {
        info.split("Usage:")
            .nth(1)
            .and_then(|s| s.split('%').next())
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(0.0)
    }

    fn parse_disk_usage(info: &str) -> f64 {
        info.split("Usage:")
            .nth(1)
            .and_then(|s| s.split('%').next())
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(0.0)
    }

    fn parse_top_processes(info: &str) -> Vec<serde_json::Value> {
        info.lines()
            .skip(1)
            .filter_map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 11 {
                    Some(json!({
                        "user": parts[0],
                        "pid": parts[1],
                        "cpu": parts[2],
                        "mem": parts[3],
                        "command": parts[10..].join(" ")
                    }))
                } else {
                    None
                }
            })
            .collect()
    }
}
