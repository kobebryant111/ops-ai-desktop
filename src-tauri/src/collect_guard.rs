/// Validates that a remote command is read-only / observational only.
pub fn validate_command(cmd: &str) -> Result<(), String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return Err("命令不能为空".to_string());
    }
    if trimmed.contains('\n') {
        return Err("每条命令只能是一行".to_string());
    }

    let lower = trimmed.to_lowercase();

    // Split compound commands before leaf checks. Order matters: `||` must be
    // handled before `|`, otherwise `grep x || netstat` is split into empty parts.
    if lower.contains(';') {
        for part in lower.split(';') {
            let p = part.trim();
            if !p.is_empty() {
                validate_command(p)?;
            }
        }
        return Ok(());
    }
    if lower.contains("||") {
        for part in lower.split("||") {
            validate_command(part.trim())?;
        }
        return Ok(());
    }
    if lower.contains("&&") {
        for part in lower.split("&&") {
            validate_command(part.trim())?;
        }
        return Ok(());
    }
    if lower.contains('|') {
        for part in lower.split('|') {
            validate_command(part.trim())?;
        }
        return Ok(());
    }

    validate_command_leaf(&lower)
}

fn validate_command_leaf(lower: &str) -> Result<(), String> {
    let forbidden_substrings = [
        " rm ",
        " rm-",
        "\trm ",
        " rmdir ",
        " mv ",
        " cp ",
        " chmod ",
        " chown ",
        " chgrp ",
        " kill ",
        " pkill ",
        " killall ",
        " systemctl stop",
        " systemctl restart",
        " systemctl disable",
        " service stop",
        " service restart",
        " shutdown",
        " reboot",
        " poweroff",
        " init 0",
        " init 6",
        " mkfs",
        " fdisk ",
        " parted ",
        " dd ",
        " wipefs",
        " truncate ",
        " sed -i",
        " sed -i'",
        " > /",
        " >> /",
        " >$",
        " >>$",
        " update ",
        " insert ",
        " delete ",
        " drop ",
        " alter ",
        " create ",
        " grant ",
        " revoke ",
        " replace into",
        " merge into",
        " flush ",
        " set global ",
        " config set",
    ];

    let padded = format!(" {} ", lower.replace('\t', " "));
    for needle in forbidden_substrings {
        if padded.contains(needle) {
            return Err(format!(
                "检测到可能的不安全操作「{}」，仅允许只读查询命令",
                needle.trim()
            ));
        }
    }

    if lower.starts_with("rm ") || lower == "rm" {
        return Err("禁止删除类命令 rm".to_string());
    }

    Ok(())
}

pub fn validate_collect_steps(steps: &[crate::models::CollectStepInput]) -> Result<(), String> {
    if steps.is_empty() {
        return Err("采集计划不能为空".to_string());
    }
    for step in steps {
        match step.kind.as_str() {
            "tail" => {
                if step.tail_config_key.as_deref().unwrap_or("").is_empty() {
                    return Err(format!("步骤「{}」缺少 tail 配置键", step.title));
                }
            }
            "preset" | "exec" => {
                if step.commands.is_empty() {
                    return Err(format!("步骤「{}」缺少命令", step.title));
                }
                for cmd in &step.commands {
                    validate_command(cmd).map_err(|e| {
                        format!("步骤「{}」命令校验失败: {e}（{cmd}）", step.title)
                    })?;
                }
            }
            other => return Err(format!("未知步骤类型: {other}")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_pipe_with_or_fallback() {
        validate_command(
            "ss -lntp 2>/dev/null | grep java || netstat -lntp 2>/dev/null | grep java",
        )
        .expect("pipe + || fallback should be allowed");
    }

    #[test]
    fn allows_or_without_pipe() {
        validate_command("jstat -gcutil 1 1 2>/dev/null || echo jstat_unavailable")
            .expect("|| fallback should be allowed");
    }

    #[test]
    fn rejects_empty_segment_from_or() {
        assert!(validate_command("echo ok || ").is_err());
    }
}
