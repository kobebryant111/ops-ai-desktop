use crate::models::Settings;
use serde_json::json;

pub const FAULT_ANALYSIS_SYSTEM_PROMPT: &str = "你是企业内网运维故障分析助手。仅根据用户提供的「故障场景」「对象信息」「采集证据」进行根因分析。\n\
输出 Markdown。报告**第一行必须是** `## 诊断概要`，用**一段话（100字以内）**概括故障现象、最可能原因与风险等级，优先突出问题和影响。\n\
随后必须包含以下章节：\n\
1. 基本信息\n2. 现象摘要\n3. 关键证据\n4. 可能原因（按概率排序）\n5. 建议排查步骤\n6. 风险等级（低/中/高）\n7. 数据缺失说明（如有失败步骤）\n\
禁止编造未出现在证据中的数值、日志内容或配置项。";

pub const HEALTH_CHECK_SYSTEM_PROMPT: &str = "你是企业内网运维健康检查助手。根据采集证据评估服务器或 Java 应用是否健康。\n\
输出 Markdown。报告**第一行必须是** `## 诊断概要`，用**一段话（100字以内）**概括综合健康结论，优先突出异常项、关注项与风险；若整体健康，明确说明健康。\n\
随后必须包含以下章节：\n\
1. 基本信息\n2. 检查项结果（逐项标注：正常 / 关注 / 异常）\n3. 综合健康结论（健康 / 亚健康 / 异常）\n4. 需关注项与优化建议\n5. 风险等级（低/中/高）\n6. 数据缺失说明（如有失败步骤）\n\
禁止编造未出现在证据中的数值、日志内容或配置项。";

pub const SYSTEM_PROMPT: &str = FAULT_ANALYSIS_SYSTEM_PROMPT;

pub async fn chat_completion(settings: &Settings, user_prompt: &str) -> Result<String, String> {
    chat_completion_with_system(settings, SYSTEM_PROMPT, user_prompt).await
}

pub async fn chat_completion_with_system(
    settings: &Settings,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    if !settings.ai_enabled {
        return Ok(build_mock_report(user_prompt));
    }
    if settings.ai_base_url.is_empty() || settings.ai_api_key.is_empty() {
        return Err("请先配置 AI API 地址和 Key".to_string());
    }

    let url = format!(
        "{}/chat/completions",
        settings.ai_base_url.trim_end_matches('/')
    );
    let body = json!({
        "model": settings.ai_model,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_prompt}
        ],
        "temperature": 0.2
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(settings.ai_timeout_ms))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .post(url)
        .header("Authorization", format!("Bearer {}", settings.ai_api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("调用大模型失败: {}", e))?;

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {} {}", status, truncate(&text, 500)));
    }

    let value: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let content = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    if content.is_empty() {
        return Err("大模型返回为空".to_string());
    }
    Ok(content)
}

pub async fn chat_with_history(
    settings: &Settings,
    system: &str,
    messages: &[(String, String)],
) -> Result<String, String> {
    if !settings.ai_enabled {
        return Ok("当前 AI 未启用，无法追问。".to_string());
    }
    let url = format!(
        "{}/chat/completions",
        settings.ai_base_url.trim_end_matches('/')
    );
    let mut msgs = vec![json!({"role":"system","content":system})];
    for (role, content) in messages {
        msgs.push(json!({"role": role, "content": content}));
    }
    let body = json!({
        "model": settings.ai_model,
        "messages": msgs,
        "temperature": 0.2
    });
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(settings.ai_timeout_ms))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .post(url)
        .header("Authorization", format!("Bearer {}", settings.ai_api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("调用大模型失败: {}", e))?;
    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {} {}", status, truncate(&text, 500)));
    }
    let value: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string())
}

pub async fn test_ai_connection(settings: &Settings) -> Result<String, String> {
    chat_completion(settings, "请回复：连接成功").await
}

fn build_mock_report(user_prompt: &str) -> String {
    format!(
        "## 诊断概要\n\n主机运行正常，Mock 模式下未调用 AI，请配置 API 后重新诊断以获取真实结论。\n\n## 诊断报告（Mock）\n\n> AI 未启用或未配置 Key，以下为 Mock 报告。\n\n### 输入摘要\n{}\n\n### 建议\n1. 核对采集证据\n2. 配置 AI 后重新诊断",
        truncate(user_prompt, 500)
    )
}

const SUMMARY_MAX_CHARS: usize = 100;

pub fn extract_report_summary(markdown: &str) -> String {
    for heading in ["诊断概要", "概要", "执行摘要"] {
        if let Some(section) = extract_section_by_heading(markdown, heading) {
            if let Some(text) = first_meaningful_line(&section) {
                return truncate_chars(&text, SUMMARY_MAX_CHARS);
            }
        }
    }
    for heading in ["综合健康结论", "现象摘要", "需关注项"] {
        if let Some(section) = extract_section_by_heading(markdown, heading) {
            if let Some(text) = summarize_section(&section) {
                return truncate_chars(&text, SUMMARY_MAX_CHARS);
            }
        }
    }
    "点击查看完整报告".to_string()
}

fn extract_section_by_heading(markdown: &str, heading: &str) -> Option<String> {
    let lines: Vec<&str> = markdown.lines().collect();
    let key = heading.to_lowercase();
    let mut start = None;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') {
            continue;
        }
        let title = trimmed.trim_start_matches('#').trim().to_lowercase();
        if title == key || title.contains(&key) {
            start = Some(i + 1);
            break;
        }
    }
    let start = start?;
    let mut end = lines.len();
    for (i, line) in lines.iter().enumerate().skip(start) {
        let trimmed = line.trim();
        if trimmed.starts_with('#') && !trimmed.starts_with("####") {
            end = i;
            break;
        }
    }
    Some(lines[start..end].join("\n"))
}

fn summarize_section(section: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for line in section.lines() {
        let text = clean_summary_line(line);
        if text.is_empty() {
            continue;
        }
        if text.starts_with("综合健康结论：") {
            parts.push(text.replace("综合健康结论：", "结论："));
            continue;
        }
        if text.starts_with("结论：") || text.contains("亚健康") || text.contains("异常") || text.contains("OOM") {
            parts.push(text);
        }
        if parts.iter().map(|p| p.chars().count()).sum::<usize>() >= 60 {
            break;
        }
    }
    if parts.is_empty() {
        first_meaningful_line(section)
    } else {
        Some(parts.join("；"))
    }
}

fn first_meaningful_line(section: &str) -> Option<String> {
    for line in section.lines() {
        let text = clean_summary_line(line);
        if text.chars().count() >= 8 {
            return Some(text);
        }
    }
    None
}

fn clean_summary_line(line: &str) -> String {
    let mut text = line.trim().to_string();
    if text.starts_with('>') {
        text = text.trim_start_matches('>').trim().to_string();
    }
    while text.starts_with('#') {
        text = text.trim_start_matches('#').trim().to_string();
    }
    text = text.replace("**", "").replace('*', "");
    if text.starts_with('|') || text == "---" || text.starts_with("---") {
        return String::new();
    }
    text
}

fn truncate_chars(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.len() <= max {
        text.to_string()
    } else {
        format!("{}...", &text[..max])
    }
}

pub fn build_fault_analysis_prompt(
    scenario_name: &str,
    server_name: &str,
    host: &str,
    env: &str,
    resource_line: &str,
    user_note: &str,
    evidence_text: &str,
) -> String {
    format!(
        "## 故障场景\n{}\n\n## 分析对象\n服务器: {} ({}, {})\n{}\n用户补充: {}\n\n## 采集证据\n{}\n\n请输出完整故障分析报告，开头必须有「## 诊断概要」（100字以内，突出问题和风险）。",
        scenario_name,
        server_name,
        host,
        env,
        resource_line,
        if user_note.is_empty() { "无" } else { user_note },
        evidence_text
    )
}

pub fn build_health_report_prompt(
    scenario_name: &str,
    server_name: &str,
    host: &str,
    env: &str,
    resource_line: &str,
    user_note: &str,
    evidence_text: &str,
) -> String {
    format!(
        "## 健康检查\n{}\n\n## 检查对象\n服务器: {} ({}, {})\n{}\n用户补充: {}\n\n## 检查证据\n{}\n\n请输出完整健康诊断报告，开头必须有「## 诊断概要」（100字以内，突出异常与风险）。",
        scenario_name,
        server_name,
        host,
        env,
        resource_line,
        if user_note.is_empty() { "无" } else { user_note },
        evidence_text
    )
}

pub fn build_diagnosis_prompt(
    scenario_name: &str,
    server_name: &str,
    host: &str,
    env: &str,
    resource_line: &str,
    user_note: &str,
    evidence_text: &str,
) -> String {
    build_fault_analysis_prompt(
        scenario_name,
        server_name,
        host,
        env,
        resource_line,
        user_note,
        evidence_text,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_summary_from_legacy_health_report() {
        let md = r#"# 3. 综合健康结论

**综合健康结论：亚健康**

当前服务器 CPU、磁盘整体正常。

但存在以下影响健康度的问题：

1. **近期发生过 OOM 内存耗尽事件**
2. **主机未配置 Swap**
"#;
        let summary = extract_report_summary(md);
        assert!(summary.contains("亚健康") || summary.contains("OOM"));
        assert!(summary.chars().count() <= 101);
    }

    #[test]
    fn extract_summary_from_new_format() {
        let md = "## 诊断概要\n\n主机亚健康：近期发生 OOM，内存仅 1.8Gi 且无 Swap，建议排查 Java 堆配置。\n\n## 1. 基本信息";
        let summary = extract_report_summary(md);
        assert!(summary.contains("OOM"));
    }
}
