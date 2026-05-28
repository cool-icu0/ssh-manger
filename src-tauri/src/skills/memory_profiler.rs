use super::registry::{SkillResult, SkillSeverity};
use crate::ssh::session::SshSessionManager;
use serde_json::json;
use std::thread;
use std::time::Duration;

pub struct MemoryProfiler;

impl MemoryProfiler {
    pub fn diagnose(
        session_manager: &SshSessionManager,
        connection_id: &str,
        pid: Option<u32>,
        process_name: Option<&str>,
        duration_sec: Option<u64>,
        sample_interval: Option<u64>,
    ) -> Result<SkillResult, String> {
        let duration = duration_sec.unwrap_or(60);
        let interval = sample_interval.unwrap_or(5);
        let max_samples = (duration / interval).min(30) as usize;

        let target_pid = if let Some(p) = pid {
            p
        } else if let Some(name) = process_name {
            let cmd = format!("pgrep -f {} | head -1", name);
            let result = session_manager.exec_command(connection_id, &cmd)?;
            result.stdout.trim().parse::<u32>().map_err(|_| {
                format!("未找到进程: {}", name)
            })?
        } else {
            return Err("请指定PID或进程名称".into());
        };

        let mut samples: Vec<serde_json::Value> = Vec::new();
        let mut prev_mem = 0u64;
        let mut _growing_count = 0u32;
        let mut max_growth_streak = 0u32;
        let mut current_streak = 0u32;

        for i in 0..max_samples {
            let cmd = format!(
                "ps -p {} -o rss=,vsz=,%mem=,%cpu= --no-headers 2>/dev/null; \
                 cat /proc/{}/status 2>/dev/null | grep -E 'VmRSS|VmSize|Threads' | sed 's/[[:space:]]*//g'",
                target_pid, target_pid
            );
            let result = session_manager.exec_command(connection_id, &cmd)?;
            let lines: Vec<&str> = result.stdout.lines().collect();

            let (rss, vsz, pmem, pcpu) = if !lines.is_empty() {
                let parts: Vec<&str> = lines[0].split_whitespace().collect();
                (
                    parts.first().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0),
                    parts.get(1).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0),
                    parts.get(2).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
                    parts.get(3).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
                )
            } else {
                (0, 0, 0.0, 0.0)
            };

            let threads = lines.iter()
                .find(|l| l.starts_with("Threads:"))
                .and_then(|l| l.split(':').nth(1))
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(0);

            if prev_mem > 0 && rss > prev_mem {
                current_streak += 1;
                _growing_count += 1;
                if current_streak > max_growth_streak {
                    max_growth_streak = current_streak;
                }
            } else {
                current_streak = 0;
            }
            prev_mem = rss;

            samples.push(json!({
                "sample": i + 1,
                "rss_kb": rss,
                "rss_mb": format!("{:.2}", rss as f64 / 1024.0),
                "vsz_kb": vsz,
                "vsz_mb": format!("{:.2}", vsz as f64 / 1024.0),
                "mem_percent": pmem,
                "cpu_percent": pcpu,
                "threads": threads
            }));

            thread::sleep(Duration::from_secs(interval));
        }

        let first_rss = samples.first()
            .and_then(|s| s["rss_kb"].as_u64())
            .unwrap_or(0);
        let last_rss = samples.last()
            .and_then(|s| s["rss_kb"].as_u64())
            .unwrap_or(0);
        let growth = if first_rss > 0 {
            ((last_rss as f64 - first_rss as f64) / first_rss as f64) * 100.0
        } else {
            0.0
        };

        let mut recommendations: Vec<String> = Vec::new();
        let severity;

        let is_leaking = growth > 10.0 || max_growth_streak > 3;

        if is_leaking {
            severity = SkillSeverity::Critical;
            recommendations.push(format!(
                "⚠ 检测到可能的内存泄漏: 内存增长 {:.1}% ({}KB → {}KB)，连续增长 {} 次",
                growth, first_rss, last_rss, max_growth_streak
            ));
            recommendations.push("建议措施:".into());
            recommendations.push("  1. 使用 valgrind 或 heaptrack 进行详细内存分析".into());
            recommendations.push("  2. 检查是否存在未关闭的连接池、缓存未释放等问题".into());
            recommendations.push("  3. 审查代码中的循环引用和静态集合类使用".into());
        } else if growth > 5.0 {
            severity = SkillSeverity::Warning;
            recommendations.push(format!("内存使用有轻微增长趋势({:.1}%)，建议关注", growth));
        } else {
            severity = SkillSeverity::Info;
            recommendations.push("内存使用稳定，未检测到明显的泄漏风险".into());
        }

        Ok(SkillResult {
            success: true,
            skill_id: "memory_profiler".into(),
            summary: format!(
                "内存诊断完成: PID={}, RSS={:.1}MB, 增长{:.1}%, 持续增长{}次",
                target_pid,
                last_rss as f64 / 1024.0,
                growth,
                max_growth_streak
            ),
            details: json!({
                "pid": target_pid,
                "samples": samples,
                "duration_sec": duration,
                "first_rss": first_rss,
                "last_rss": last_rss,
                "growth_percent": format!("{:.1}", growth),
                "consecutive_growth": max_growth_streak,
                "is_leaking": is_leaking
            }),
            recommendations,
            severity,
        })
    }
}
