use super::registry::{SkillResult, SkillSeverity};
use crate::ssh::session::SshSessionManager;
use serde_json::json;

pub struct LogAnalyzer;

impl LogAnalyzer {
    pub fn analyze(
        session_manager: &SshSessionManager,
        connection_id: &str,
        log_path: &str,
        pattern: Option<&str>,
        tail_lines: Option<u32>,
    ) -> Result<SkillResult, String> {
        let _lines = tail_lines.unwrap_or(1000);
        let cmd = format!(
            "if [ -f {log} ]; then \
             echo '===FILE_OK===' ; \
             echo '===LINE_COUNT===' ; wc -l < {log} ; \
             echo '===ERROR_COUNT===' ; grep -ciP 'error|ERROR|Error' {log} | tail -1 ; \
             echo '===WARN_COUNT===' ; grep -ciP 'warn|WARN|warning|WARNING' {log} | tail -1 ; \
             echo '===FATAL_COUNT===' ; grep -ciP 'fatal|FATAL|critical|CRITICAL' {log} | tail -1 ; \
             echo '===RECENT_ERRORS===' ; grep -P 'error|ERROR|Error|fatal|FATAL|critical|CRITICAL' {log} | tail -30 ; \
             echo '===LAST_MODIFIED===' ; stat -c %Y {log} 2>/dev/null || date -r {log} +%s 2>/dev/null ; \
             else echo '===FILE_NOT_FOUND===' ; fi",
            log = log_path
        );

        let result = session_manager.exec_command(connection_id, &cmd)?;

        if result.stdout.contains("===FILE_NOT_FOUND===") {
            return Ok(SkillResult {
                success: false,
                skill_id: "log_analyzer".into(),
                summary: format!("日志文件未找到: {}", log_path),
                details: json!({"log_path": log_path, "exists": false}),
                recommendations: vec!["请确认日志文件路径是否正确".into()],
                severity: SkillSeverity::Warning,
            });
        }

        let line_count = Self::extract_section(&result.stdout, "LINE_COUNT")
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let error_count = Self::extract_section(&result.stdout, "ERROR_COUNT")
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let warn_count = Self::extract_section(&result.stdout, "WARN_COUNT")
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let fatal_count = Self::extract_section(&result.stdout, "FATAL_COUNT")
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let recent_errors = Self::extract_section(&result.stdout, "RECENT_ERRORS");

        let mut recommendations: Vec<String> = Vec::new();
        let severity = if fatal_count > 0 {
            recommendations.push(format!("检测到 {} 条致命/严重错误，需要立即处理", fatal_count));
            recommendations.push("建议查看最近的错误日志，定位根因并修复".into());
            recommendations.push("考虑设置告警规则，在致命错误发生时及时通知".into());
            SkillSeverity::Critical
        } else if error_count > 50 {
            recommendations.push(format!("检测到 {} 条错误日志，数量较多需关注", error_count));
            recommendations.push("建议分类分析错误类型，按优先级逐一处理".into());
            SkillSeverity::Warning
        } else if error_count > 0 {
            recommendations.push(format!("检测到 {} 条错误日志", error_count));
            recommendations.push("建议定期审查错误日志，保持系统健康".into());
            SkillSeverity::Info
        } else {
            recommendations.push("未检测到错误日志，系统运行正常".into());
            SkillSeverity::Info
        };

        if warn_count > 100 {
            recommendations.push(format!("警告日志数量({})较高，建议排查告警来源", warn_count));
        }

        let filtered_errors = if let Some(pat) = pattern {
            recent_errors.lines()
                .filter(|l| l.contains(pat))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            recent_errors.clone()
        };

        Ok(SkillResult {
            success: true,
            skill_id: "log_analyzer".into(),
            summary: format!(
                "日志分析完成: 共{}行, 错误{}条, 警告{}条, 致命{}条",
                line_count, error_count, warn_count, fatal_count
            ),
            details: json!({
                "log_path": log_path,
                "line_count": line_count,
                "error_count": error_count,
                "warn_count": warn_count,
                "fatal_count": fatal_count,
                "recent_errors": filtered_errors,
                "error_rate": if line_count > 0 {
                    format!("{:.2}%", (error_count as f64 / line_count as f64) * 100.0)
                } else {
                    "N/A".to_string()
                }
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
