use crate::models::Settings;
use serde_json::json;

pub const FAULT_ANALYSIS_SYSTEM_PROMPT: &str = "你是资深企业运维故障分析专家。仅根据用户提供的「故障场景」「分析对象」「采集证据」进行根因分析。\n\
输出规范 Markdown，重点突出根因与可执行排查命令，禁止流水账和编造未出现的数值/日志。\n\
报告**第一行必须是** `## 诊断概要`，用**一段话（100字以内）**概括故障现象、最可能根因与风险等级（低/中/高）。\n\
随后严格包含以下章节：\n\
## 1. 基本信息\n用紧凑的 4 列表格（`| 对象 | 地址/环境 | 关键规格 | 采集时间 |`）展示，最多 2 行，禁止竖排罗列。\n\
## 2. 现象与关键证据\n提炼核心异常指标与原文日志片段。\n\
## 3. 可能原因（按概率排序）\n每条说明触发机制与证据支撑。\n\
## 4. 建议排查与修复步骤\n给出**可直接复制执行的只读验证或修复命令**（`bash` 代码块）并标注风险等级与注意事项。\n\
## 5. 风险等级\n明确输出 `低`、`中` 或 `高`。\n\
## 6. 数据缺失说明\n仅在有失败步骤或工具缺失时输出。";

pub const HEALTH_CHECK_SYSTEM_PROMPT: &str = "你是资深企业运维架构师。根据采集证据对服务器、Java 应用或中间件进行健康评估。\n\
输出规范 Markdown，做到**先结论、重异常、给命令**，禁止流水账和编造未出现的数值/日志。\n\
报告**第一行必须是** `## 诊断概要`，用**一段话（100字以内）**概括综合健康结论、风险等级与最核心的异常/关注项。\n\
随后严格包含以下章节：\n\
## 1. 基本信息\n用紧凑的 4 列表格（`| 服务器/对象 | 地址与环境 | 规格（CPU/内存/Swap） | 系统与运行时长 |`）展示，最多 2 行，禁止竖排罗列十多行。\n\
## 2. 检查项结果\n固定使用 3 列表格 `| 检查项 | 状态 | 证据与判断 |`。其中「状态」列**只能填写** `正常`、`关注` 或 `异常`（不要加其他文字或符号），「证据与判断」列必须引用采集到的具体数值。\n\
## 3. 异常与关注项详情\n对所有 `异常` 和 `关注` 项逐条展开（若全部正常则简述“未发现异常项”）。每条必须包含：\n- 现象与原始证据\n- 潜在风险\n- **建议排查 / 修复命令**（给出可直接复制执行的 `bash` 代码块，并标注操作风险）\n\
## 4. 综合健康结论\n明确标注 `综合健康结论：健康` / `亚健康` / `异常` 与 `风险等级：低` / `中` / `高`。\n\
## 5. 数据缺失说明\n仅在有失败步骤或采集工具（如 mpstat/iostat）未安装时输出，否则省略此节。";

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
    let raw_content = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("");
    let content = clean_llm_output(raw_content);
    if content.is_empty() {
        return Err("大模型返回为空".to_string());
    }
    Ok(content)
}

pub async fn chat_completion_stream_with_system<F>(
    settings: &Settings,
    system_prompt: &str,
    user_prompt: &str,
    mut on_chunk: F,
) -> Result<String, String>
where
    F: FnMut(&str),
{
    if !settings.ai_enabled {
        let mock = build_mock_report(user_prompt);
        on_chunk(&mock);
        return Ok(mock);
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
        "temperature": 0.2,
        "stream": true
    });

    let client = reqwest::Client::builder()
        .http1_only()
        .timeout(std::time::Duration::from_millis(settings.ai_timeout_ms))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .post(url)
        .header("Authorization", format!("Bearer {}", settings.ai_api_key))
        .header("Content-Type", "application/json")
        .header("Accept", "text/event-stream")
        .header("Accept-Encoding", "identity")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("调用大模型失败: {}", e))?;

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {} {}", status, truncate(&text, 500)));
    }

    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    if !content_type.contains("text/event-stream") {
        let value: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let raw_content = value["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("");
        let content = clean_llm_output(raw_content);
        if content.is_empty() {
            return Err("大模型返回为空".to_string());
        }
        on_chunk(&content);
        return Ok(content);
    }

    let mut full = String::new();
    let mut line_buf = String::new();
    let mut saw_done = false;
    let mut stream_err: Option<String> = None;

    loop {
        match resp.chunk().await {
            Ok(Some(bytes)) => {
                let s = String::from_utf8_lossy(&bytes);
                line_buf.push_str(&s);
                while let Some(pos) = line_buf.find('\n') {
                    let line = line_buf[..pos].trim().to_string();
                    line_buf.drain(..=pos);
                    if process_sse_line(&line, &mut full, &mut on_chunk) {
                        saw_done = true;
                    }
                }
            }
            Ok(None) => break,
            Err(e) => {
                stream_err = Some(e.to_string());
                break;
            }
        }
    }

    if !line_buf.trim().is_empty() {
        let rem = line_buf.trim().to_string();
        if process_sse_line(&rem, &mut full, &mut on_chunk) {
            saw_done = true;
        }
    }

    let cleaned = clean_llm_output(&full);
    if let Some(err) = stream_err {
        if saw_done || cleaned.chars().count() >= 120 {
            log::warn!("SSE 流结束时出现解码告警 ({err})，已保留已接收内容");
            return Ok(cleaned);
        }
        log::warn!("SSE 流式读取失败 ({err})，自动回退为非流式请求");
        let fallback = chat_completion_with_system(settings, system_prompt, user_prompt).await?;
        on_chunk(&fallback);
        return Ok(fallback);
    }

    if cleaned.is_empty() {
        let fallback = chat_completion_with_system(settings, system_prompt, user_prompt).await?;
        on_chunk(&fallback);
        return Ok(fallback);
    }
    Ok(cleaned)
}

fn process_sse_line<F: FnMut(&str)>(line: &str, full: &mut String, on_chunk: &mut F) -> bool {
    if let Some(data) = line.strip_prefix("data:") {
        let data = data.trim();
        if data == "[DONE]" {
            return true;
        }
        if data.is_empty() {
            return false;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
            if let Some(delta) = v["choices"][0]["delta"]["content"]
                .as_str()
                .or_else(|| v["choices"][0]["message"]["content"].as_str())
            {
                if !delta.is_empty() {
                    full.push_str(delta);
                    on_chunk(delta);
                }
            }
        }
    }
    false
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
    let raw = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("");
    Ok(strip_thinking_blocks(raw))
}

/// Strips `<think>...</think>` blocks and any leading English/preamble chatter before the report heading.
pub fn clean_llm_output(raw: &str) -> String {
    let mut text = strip_thinking_blocks(raw);
    let trimmed = text.trim();

    // Unwrap outer ```markdown ... ``` fence if the model wrapped the whole report
    if let Some(inner) = trimmed.strip_prefix("```markdown").or_else(|| trimmed.strip_prefix("```md")) {
        if let Some(body) = inner.trim().strip_suffix("```") {
            text = body.trim().to_string();
        }
    }

    // Drop any leading English preamble before the first expected Chinese report heading
    for marker in ["## 诊断概要", "# 诊断概要", "## 1. 基本信息", "# 1. 基本信息"] {
        if let Some(idx) = text.find(marker) {
            return text[idx..].trim().to_string();
        }
    }

    text.trim().to_string()
}

fn strip_thinking_blocks(raw: &str) -> String {
    let mut s = raw.to_string();
    // Handle </think> without opening tag
    if let Some(end_idx) = s.find("</think>") {
        if !s[..end_idx].contains("<think>") {
            s = s[end_idx + "</think>".len()..].to_string();
        }
    }
    while let Some(start) = s.find("<think>") {
        if let Some(rel_end) = s[start..].find("</think>") {
            let end = start + rel_end + "</think>".len();
            s.replace_range(start..end, "");
        } else {
            // Unclosed <think> during streaming: hide the thinking tail
            s.truncate(start);
            break;
        }
    }
    s.trim().to_string()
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

/// Extracts `(risk_level, health_status)` from structured report markdown.
pub fn extract_report_meta(markdown: &str) -> (Option<String>, Option<String>) {
    let risk = if let Some(sec) = extract_section_by_heading(markdown, "风险等级") {
        let t = sec.trim();
        if t.contains('高') {
            Some("high".to_string())
        } else if t.contains('中') {
            Some("medium".to_string())
        } else if t.contains('低') {
            Some("low".to_string())
        } else {
            None
        }
    } else if markdown.contains("高风险") || markdown.contains("风险等级：高") {
        Some("high".to_string())
    } else if markdown.contains("中风险") || markdown.contains("风险等级：中") {
        Some("medium".to_string())
    } else if markdown.contains("低风险") || markdown.contains("风险等级：低") {
        Some("low".to_string())
    } else {
        None
    };

    let health = if let Some(sec) = extract_section_by_heading(markdown, "综合健康结论") {
        let t = sec.trim();
        if t.contains("异常") {
            Some("abnormal".to_string())
        } else if t.contains("亚健康") {
            Some("subhealthy".to_string())
        } else if t.contains("健康") {
            Some("healthy".to_string())
        } else {
            None
        }
    } else {
        None
    };

    (risk, health)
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

    #[test]
    fn strips_think_and_english_preamble() {
        let raw = "<think>Let me analyze the CPU and memory metrics...</think>\nSure, here is the report:\n\n## 诊断概要\n\n主机健康。\n\n## 1. 基本信息";
        let cleaned = clean_llm_output(raw);
        assert!(cleaned.starts_with("## 诊断概要"));
        assert!(!cleaned.contains("Let me analyze"));
        assert!(!cleaned.contains("Sure, here is"));
    }

    #[test]
    fn hides_unclosed_think_during_streaming() {
        let partial = "<think>Thinking in English...";
        assert_eq!(clean_llm_output(partial), "");
    }
}
