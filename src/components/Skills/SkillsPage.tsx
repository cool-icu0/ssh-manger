import React, { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Zap, Play, Activity, Cpu, HardDrive, AlertTriangle, Clock, TrendingUp } from "lucide-react";
import { useSshStore } from "@/stores/sshStore";
import type { SkillInfo, SkillResult, SkillSeverity } from "@/types/skills";

const categoryIcons: Record<string, React.ReactNode> = {
  Monitoring: <Activity size={16} />,
  Diagnosis: <AlertTriangle size={16} />,
  Performance: <TrendingUp size={16} />,
  Security: <AlertTriangle size={16} />,
  Management: <Cpu size={16} />,
};

const severityColors: Record<SkillSeverity, string> = {
  Info: "severity-info",
  Warning: "severity-warning",
  Critical: "severity-critical",
};

const SkillsPage: React.FC = () => {
  const { activeConnectionId, connections } = useSshStore();
  const [skills, setSkills] = useState<SkillInfo[]>([]);
  const [selectedSkill, setSelectedSkill] = useState<SkillInfo | null>(null);
  const [result, setResult] = useState<SkillResult | null>(null);
  const [running, setRunning] = useState(false);
  const [formParams, setFormParams] = useState<Record<string, string>>({});

  useEffect(() => {
    invoke<SkillInfo[]>("skills_list").then(setSkills);
  }, []);

  const connection = connections.find((c) => c.id === activeConnectionId);

  const handleRun = async () => {
    if (!selectedSkill || !activeConnectionId) return;
    setRunning(true);
    setResult(null);

    try {
      let r: SkillResult;
      switch (selectedSkill.id) {
        case "log_analyzer":
          r = await invoke("skills_run_log_analyzer", {
            connectionId: activeConnectionId,
            logPath: formParams.log_path || "/var/log/syslog",
            pattern: formParams.pattern || null,
            tailLines: parseInt(formParams.tail_lines || "500"),
          });
          break;
        case "health_checker":
          r = await invoke("skills_run_health_check", {
            connectionId: activeConnectionId,
            checkType: formParams.check_type || "full",
          });
          break;
        case "memory_profiler":
          r = await invoke("skills_run_memory_profiler", {
            connectionId: activeConnectionId,
            pid: formParams.pid ? parseInt(formParams.pid) : null,
            processName: formParams.process_name || null,
            durationSec: parseInt(formParams.duration_sec || "30"),
            sampleInterval: parseInt(formParams.sample_interval || "5"),
          });
          break;
        case "trace_analyzer":
          r = await invoke("skills_run_trace_analyzer", {
            connectionId: activeConnectionId,
            serviceName: formParams.service_name || "",
            traceId: formParams.trace_id || null,
          });
          break;
        case "stress_test_advisor":
          r = await invoke("skills_run_stress_test_advisor", {
            connectionId: activeConnectionId,
            targetUrl: formParams.target_url || "http://localhost:8080",
            scenario: formParams.scenario || null,
            concurrent: parseInt(formParams.concurrent || "100"),
          });
          break;
        default:
          throw new Error("未知技能");
      }
      setResult(r);
    } catch (e: any) {
      setResult({
        success: false,
        skill_id: selectedSkill.id,
        summary: `执行失败: ${e}`,
        details: {},
        recommendations: [],
        severity: "Critical",
      });
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="skills-page">
      <div className="skills-sidebar">
        <div className="skills-sidebar-header">
          <h3><Zap size={18} /> 智能技能</h3>
        </div>
        <div className="skills-list">
          {skills.map((skill) => (
            <div
              key={skill.id}
              className={`skill-card ${selectedSkill?.id === skill.id ? "selected" : ""}`}
              onClick={() => {
                setSelectedSkill(skill);
                setResult(null);
                setFormParams({});
              }}
            >
              <div className="skill-card-header">
                <span className="skill-category-icon">{categoryIcons[skill.category]}</span>
                <h4>{skill.name}</h4>
              </div>
              <p>{skill.description}</p>
              <span className="skill-category-tag">{skill.category}</span>
            </div>
          ))}
        </div>
      </div>

      <div className="skills-main">
        {!selectedSkill ? (
          <div className="empty-state-full">
            <Zap size={48} />
            <h3>选择一个技能开始</h3>
            <p>执行智能化运维分析任务</p>
          </div>
        ) : (
          <>
            <div className="skills-detail-header">
              <h3>{selectedSkill.name}</h3>
              <p>{selectedSkill.description}</p>
            </div>

            <div className="skills-params">
              {selectedSkill.parameters.map((param) => (
                <div key={param.name} className="param-field">
                  <label>
                    {param.description}
                    {param.required && <span className="required">*</span>}
                  </label>
                  <input
                    type={param.param_type === "number" ? "number" : "text"}
                    placeholder={param.default || ""}
                    value={formParams[param.name] || ""}
                    onChange={(e) => setFormParams({ ...formParams, [param.name]: e.target.value })}
                  />
                </div>
              ))}
            </div>

            {!activeConnectionId && (
              <div className="warning-banner">
                <AlertTriangle size={16} />
                请先在 SSH 终端页面连接到目标服务器
              </div>
            )}

            <button
              className="btn-run"
              onClick={handleRun}
              disabled={running || !activeConnectionId}
            >
              <Play size={16} />
              {running ? "执行中..." : "运行技能"}
            </button>

            {result && (
              <div className={`skill-result ${severityColors[result.severity]}`}>
                <div className="result-header">
                  <h4>执行结果</h4>
                  <span className={`result-severity ${severityColors[result.severity]}`}>
                    {result.severity}
                  </span>
                </div>
                <p className="result-summary">{result.summary}</p>
                {result.recommendations.length > 0 && (
                  <div className="result-recommendations">
                    <h5>建议与发现:</h5>
                    {result.recommendations.map((rec, i) => (
                      <div key={i} className="recommendation-item">{rec}</div>
                    ))}
                  </div>
                )}
                <details className="result-details">
                  <summary>查看详细数据</summary>
                  <pre>{JSON.stringify(result.details, null, 2)}</pre>
                </details>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
};

export default SkillsPage;
