export interface SkillInfo {
  id: string;
  name: string;
  description: string;
  category: SkillCategory;
  required_tools: string[];
  parameters: SkillParameter[];
}

export type SkillCategory = "Monitoring" | "Diagnosis" | "Performance" | "Security" | "Management";

export interface SkillParameter {
  name: string;
  param_type: string;
  description: string;
  required: boolean;
  default: string | null;
}

export interface SkillResult {
  success: boolean;
  skill_id: string;
  summary: string;
  details: Record<string, unknown>;
  recommendations: string[];
  severity: SkillSeverity;
}

export type SkillSeverity = "Info" | "Warning" | "Critical";
