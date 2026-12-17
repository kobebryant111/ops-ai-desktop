use crate::collect_guard::validate_collect_steps;
use crate::models::{CollectStepInput, Scenario, ScenarioPlanResponse};

const PLAN_HEADER: &str = "# 证据采集计划

> 仅允许只读查询命令（如 uptime / ps / df / tail / cat / jstat 等），禁止 rm、kill、写入重定向、UPDATE/INSERT/DELETE 等写操作。

";

const HEALTH_PLAN_HEADER: &str = "# 健康检查项

> 全面只读检查，用于评估服务器或应用是否处于健康状态。禁止任何写操作。

";

pub fn list_scenarios(category: Option<&str>) -> Vec<Scenario> {
    let all = all_scenarios();
    match category {
        Some("health") => all.into_iter().filter(|s| s.category == "health").collect(),
        Some("server") => all
            .into_iter()
            .filter(|s| s.category == "server" || s.id == "custom")
            .collect(),
        Some("java") => all
            .into_iter()
            .filter(|s| s.category == "java" || s.id == "custom")
            .collect(),
        Some("mysql") => all
            .into_iter()
            .filter(|s| s.category == "mysql" || s.id == "custom")
            .collect(),
        Some("redis") => all
            .into_iter()
            .filter(|s| s.category == "redis" || s.id == "custom")
            .collect(),
        Some("nginx") => all
            .into_iter()
            .filter(|s| s.category == "nginx" || s.id == "custom")
            .collect(),
        Some(t) if !t.is_empty() => all
            .into_iter()
            .filter(|s| s.resource_types.contains(&t.to_string()) || s.id == "custom")
            .collect(),
        _ => all,
    }
}

fn all_scenarios() -> Vec<Scenario> {
    vec![
        Scenario {
            id: "host_overview".into(),
            name: "主机健康概览".into(),
            description: "CPU、内存、磁盘、负载与 Top 进程".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "cpu_high".into(),
            name: "CPU 使用率高".into(),
            description: "CPU 利用率、iowait、Top CPU 进程".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "memory_high".into(),
            name: "内存不足".into(),
            description: "内存占用、Swap、Top 内存进程".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "disk_full".into(),
            name: "磁盘空间不足".into(),
            description: "磁盘/inode 使用率与大目录排查".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "load_high".into(),
            name: "系统负载过高".into(),
            description: "load average、不可中断 IO、阻塞进程".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "network_issue".into(),
            name: "网络连通异常".into(),
            description: "网卡、连接数、路由与 DNS 解析".into(),
            category: "server".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "full_gc".into(),
            name: "Full GC 频繁".into(),
            description: "JVM 进程、GC 日志、jstat 统计".into(),
            category: "java".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "java_slow".into(),
            name: "应用响应慢".into(),
            description: "Java 进程、端口监听、应用日志错误".into(),
            category: "java".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "java_thread".into(),
            name: "线程/死锁排查".into(),
            description: "Java 进程、线程栈 jstack、阻塞线程".into(),
            category: "java".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "java_heap".into(),
            name: "堆内存异常".into(),
            description: "堆使用 jstat、GC 原因、JVM 参数".into(),
            category: "java".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "java_oom".into(),
            name: "OOM / 进程消失".into(),
            description: "系统 OOM 日志、Java 进程、应用/GC 日志".into(),
            category: "java".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "mysql_slow".into(),
            name: "MySQL 慢查询 / 锁阻塞".into(),
            description: "活跃会话、InnoDB 锁等待、连接与错误日志".into(),
            category: "mysql".into(),
            resource_types: vec!["mysql".into()],
        },
        Scenario {
            id: "redis_issue".into(),
            name: "Redis 内存 / 阻塞排查".into(),
            description: "内存碎片、慢日志、客户端连接与持久化".into(),
            category: "redis".into(),
            resource_types: vec!["redis".into()],
        },
        Scenario {
            id: "nginx_error".into(),
            name: "Nginx 5xx / 连接异常".into(),
            description: "Worker 进程、监听连接、配置与错误日志".into(),
            category: "nginx".into(),
            resource_types: vec!["nginx".into()],
        },
        Scenario {
            id: "custom".into(),
            name: "自定义场景".into(),
            description: "基础采集 + 自定义补充说明".into(),
            category: "server".into(),
            resource_types: vec!["server".into(), "java".into()],
        },
        Scenario {
            id: "health_server".into(),
            name: "服务器健康检查".into(),
            description: "主机、CPU、内存、磁盘、网络、服务状态全面检查".into(),
            category: "health".into(),
            resource_types: vec!["server".into()],
        },
        Scenario {
            id: "health_java".into(),
            name: "Java 应用健康检查".into(),
            description: "进程、端口、JVM、GC、线程、日志全面检查".into(),
            category: "health".into(),
            resource_types: vec!["java".into()],
        },
        Scenario {
            id: "health_mysql".into(),
            name: "MySQL 健康检查".into(),
            description: "连通性、连接数、InnoDB、慢查询与复制状态".into(),
            category: "health".into(),
            resource_types: vec!["mysql".into()],
        },
        Scenario {
            id: "health_redis".into(),
            name: "Redis 健康检查".into(),
            description: "内存使用、命中率、持久化、慢日志全面检查".into(),
            category: "health".into(),
            resource_types: vec!["redis".into()],
        },
        Scenario {
            id: "health_nginx".into(),
            name: "Nginx 健康检查".into(),
            description: "Master/Worker 进程、端口、配置语法与错误日志".into(),
            category: "health".into(),
            resource_types: vec!["nginx".into()],
        },
    ]
}

pub fn scenario_name(id: &str) -> &str {
    match id {
        "host_overview" => "主机健康概览",
        "cpu_high" => "CPU 使用率高",
        "memory_high" => "内存不足",
        "disk_full" => "磁盘空间不足",
        "load_high" => "系统负载过高",
        "network_issue" => "网络连通异常",
        "full_gc" => "Full GC 频繁",
        "java_slow" => "应用响应慢",
        "java_thread" => "线程/死锁排查",
        "java_heap" => "堆内存异常",
        "java_oom" => "OOM / 进程消失",
        "mysql_slow" => "MySQL 慢查询 / 锁阻塞",
        "redis_issue" => "Redis 内存 / 阻塞排查",
        "nginx_error" => "Nginx 5xx / 连接异常",
        "custom" => "自定义场景",
        "health_server" => "服务器健康检查",
        "health_java" => "Java 应用健康检查",
        "health_mysql" => "MySQL 健康检查",
        "health_redis" => "Redis 健康检查",
        "health_nginx" => "Nginx 健康检查",
        _ => id,
    }
}

pub fn get_scenario_plan(scenario_id: &str) -> Result<ScenarioPlanResponse, String> {
    let meta = all_scenarios()
        .into_iter()
        .find(|s| s.id == scenario_id)
        .ok_or_else(|| format!("未知场景: {scenario_id}"))?;
    let steps = default_steps_for_scenario(scenario_id);
    let markdown = steps_to_markdown(&steps, scenario_id.starts_with("health_"));
    Ok(ScenarioPlanResponse {
        scenario_id: scenario_id.to_string(),
        name: meta.name,
        category: meta.category,
        markdown,
        steps,
    })
}

pub fn parse_plan_markdown(markdown: &str) -> Result<Vec<CollectStepInput>, String> {
    let mut steps = Vec::new();
    let mut current_title: Option<String> = None;
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_lines: Vec<String> = Vec::new();

    let flush = |title: &str, lang: &str, lines: &[String], steps: &mut Vec<CollectStepInput>| -> Result<(), String> {
        let lines: Vec<String> = lines
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if lines.is_empty() {
            return Ok(());
        }
        let id = format!(
            "step_{}",
            steps.len() + 1
        );
        if lang == "tail" {
            let config_key = lines.first().cloned().unwrap_or_default();
            let lines_n = lines.get(1).and_then(|s| s.parse().ok()).unwrap_or(300);
            steps.push(CollectStepInput {
                id,
                title: title.to_string(),
                kind: "tail".to_string(),
                commands: vec![],
                tail_lines: Some(lines_n),
                tail_config_key: Some(config_key),
            });
        } else {
            let kind = if lines.len() > 1 {
                "preset".to_string()
            } else {
                "exec".to_string()
            };
            steps.push(CollectStepInput {
                id,
                title: title.to_string(),
                kind,
                commands: lines.to_vec(),
                tail_lines: None,
                tail_config_key: None,
            });
        }
        Ok(())
    };

    for line in markdown.lines() {
        if line.starts_with("## ") {
            if in_code {
                flush(current_title.as_deref().unwrap_or("未命名步骤"), &code_lang, &code_lines, &mut steps)?;
                in_code = false;
                code_lines.clear();
            }
            current_title = Some(line.trim_start_matches("## ").trim().to_string());
            continue;
        }
        if line.starts_with("```") {
            if in_code {
                flush(current_title.as_deref().unwrap_or("未命名步骤"), &code_lang, &code_lines, &mut steps)?;
                code_lines.clear();
                in_code = false;
            } else {
                in_code = true;
                code_lang = line.trim_start_matches('`').trim().to_string();
            }
            continue;
        }
        if in_code {
            code_lines.push(line.to_string());
        }
    }
    if in_code {
        flush(current_title.as_deref().unwrap_or("未命名步骤"), &code_lang, &code_lines, &mut steps)?;
    }
    validate_collect_steps(&steps)?;
    Ok(steps)
}

pub fn steps_to_markdown(steps: &[CollectStepInput], health: bool) -> String {
    let mut md = if health {
        HEALTH_PLAN_HEADER.to_string()
    } else {
        PLAN_HEADER.to_string()
    };
    for step in steps {
        md.push_str(&format!("## {}\n\n", step.title));
        if step.kind == "tail" {
            md.push_str("```tail\n");
            md.push_str(step.tail_config_key.as_deref().unwrap_or("gc_log_path"));
            md.push('\n');
            md.push_str(&step.tail_lines.unwrap_or(300).to_string());
            md.push_str("\n```\n\n");
        } else {
            md.push_str("```bash\n");
            for cmd in &step.commands {
                md.push_str(cmd);
                md.push('\n');
            }
            md.push_str("```\n\n");
        }
    }
    md
}

pub fn default_steps_for_scenario(scenario_id: &str) -> Vec<CollectStepInput> {
    steps_for_scenario(scenario_id)
        .into_iter()
        .map(collect_step_from_def)
        .collect()
}

fn collect_step_from_def(step: CollectStepDef) -> CollectStepInput {
    match step.step_type {
        CollectStepType::Preset(cmds) => CollectStepInput {
            id: step.id.to_string(),
            title: step.title.to_string(),
            kind: "preset".to_string(),
            commands: cmds.iter().map(|s| s.to_string()).collect(),
            tail_lines: None,
            tail_config_key: None,
        },
        CollectStepType::Exec(cmd) => CollectStepInput {
            id: step.id.to_string(),
            title: step.title.to_string(),
            kind: "exec".to_string(),
            commands: vec![cmd.to_string()],
            tail_lines: None,
            tail_config_key: None,
        },
        CollectStepType::Tail { lines, config_key } => CollectStepInput {
            id: step.id.to_string(),
            title: step.title.to_string(),
            kind: "tail".to_string(),
            commands: vec![],
            tail_lines: Some(lines),
            tail_config_key: Some(config_key.to_string()),
        },
    }
}

pub struct CollectStepDef {
    pub id: &'static str,
    pub title: &'static str,
    pub step_type: CollectStepType,
}

pub enum CollectStepType {
    Preset(&'static [&'static str]),
    Exec(&'static str),
    Tail { lines: usize, config_key: &'static str },
}

fn host_basic() -> CollectStepDef {
    CollectStepDef {
        id: "host_basic",
        title: "主机基础信息",
        step_type: CollectStepType::Preset(&["uptime", "free -h", "df -h", "uname -a"]),
    }
}

fn java_basic() -> CollectStepDef {
    CollectStepDef {
        id: "java_process",
        title: "Java 进程",
        step_type: CollectStepType::Exec("ps -ef | grep java | grep -v grep"),
    }
}

pub fn steps_for_scenario(scenario_id: &str) -> Vec<CollectStepDef> {
    match scenario_id {
        "host_overview" => vec![
            host_basic(),
            CollectStepDef {
                id: "load_top",
                title: "负载与 Top 进程",
                step_type: CollectStepType::Exec(
                    "cat /proc/loadavg; ps aux --sort=-%cpu 2>/dev/null | head -15",
                ),
            },
        ],
        "cpu_high" => vec![
            host_basic(),
            CollectStepDef {
                id: "cpu_detail",
                title: "CPU 详情",
                step_type: CollectStepType::Exec(
                    "mpstat -P ALL 1 1 2>/dev/null; ps aux --sort=-%cpu | head -20",
                ),
            },
        ],
        "memory_high" => vec![
            host_basic(),
            CollectStepDef {
                id: "mem_detail",
                title: "内存详情",
                step_type: CollectStepType::Exec(
                    "free -h; cat /proc/meminfo | head -20; ps aux --sort=-%mem | head -20",
                ),
            },
        ],
        "disk_full" => vec![
            host_basic(),
            CollectStepDef {
                id: "disk_detail",
                title: "磁盘详情",
                step_type: CollectStepType::Exec("df -h; df -i"),
            },
            CollectStepDef {
                id: "large_dirs",
                title: "大目录排查",
                step_type: CollectStepType::Exec(
                    "du -xh /var/log /tmp /data /opt 2>/dev/null | sort -hr | head -25",
                ),
            },
        ],
        "load_high" => vec![
            host_basic(),
            CollectStepDef {
                id: "load_detail",
                title: "负载与 IO 等待",
                step_type: CollectStepType::Exec(
                    "cat /proc/loadavg; vmstat 1 2 2>/dev/null; ps aux --sort=-%cpu | head -15",
                ),
            },
        ],
        "network_issue" => vec![
            host_basic(),
            CollectStepDef {
                id: "network",
                title: "网络状态",
                step_type: CollectStepType::Exec(
                    "ip addr 2>/dev/null || ifconfig; ss -s 2>/dev/null || netstat -s; ss -lntp 2>/dev/null | head -30",
                ),
            },
        ],
        "full_gc" => vec![
            host_basic(),
            java_basic(),
            CollectStepDef {
                id: "gc_log",
                title: "GC 日志目录",
                step_type: CollectStepType::Tail {
                    lines: 300,
                    config_key: "gc_log_path",
                },
            },
            CollectStepDef {
                id: "jstat",
                title: "JVM GC 统计",
                step_type: CollectStepType::Exec(
                    "jstat -gcutil 1 1 2>/dev/null || echo jstat_unavailable",
                ),
            },
        ],
        "java_slow" => vec![
            host_basic(),
            java_basic(),
            CollectStepDef {
                id: "listen_ports",
                title: "端口监听",
                step_type: CollectStepType::Exec(
                    "ss -lntp 2>/dev/null | grep java || netstat -lntp 2>/dev/null | grep java",
                ),
            },
            CollectStepDef {
                id: "app_log_errors",
                title: "应用日志错误",
                step_type: CollectStepType::Tail {
                    lines: 200,
                    config_key: "log_path",
                },
            },
        ],
        "java_thread" => vec![
            java_basic(),
            CollectStepDef {
                id: "jstack",
                title: "线程栈采样",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); if [ -n \"$pid\" ]; then jstack -l $pid 2>/dev/null | head -200; else echo no_java_pid; fi",
                ),
            },
        ],
        "java_heap" => vec![
            java_basic(),
            CollectStepDef {
                id: "heap_stat",
                title: "堆与 GC 统计",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); jstat -gc $pid 2>/dev/null; jstat -gccause $pid 2>/dev/null",
                ),
            },
            CollectStepDef {
                id: "jvm_flags",
                title: "JVM 启动参数",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); if [ -n \"$pid\" ]; then tr '\\0' ' ' < /proc/$pid/cmdline; fi",
                ),
            },
        ],
        "java_oom" => vec![
            host_basic(),
            java_basic(),
            CollectStepDef {
                id: "oom_log",
                title: "系统 OOM 日志",
                step_type: CollectStepType::Exec(
                    "dmesg -T 2>/dev/null | grep -i 'out of memory\\|killed process' | tail -20 || dmesg 2>/dev/null | grep -i 'out of memory\\|killed process' | tail -20",
                ),
            },
            CollectStepDef {
                id: "gc_log",
                title: "GC 日志目录",
                step_type: CollectStepType::Tail {
                    lines: 200,
                    config_key: "gc_log_path",
                },
            },
            CollectStepDef {
                id: "app_log",
                title: "应用日志目录",
                step_type: CollectStepType::Tail {
                    lines: 200,
                    config_key: "log_path",
                },
            },
        ],
        "health_server" => vec![
            host_basic(),
            CollectStepDef {
                id: "cpu_load",
                title: "CPU 与系统负载",
                step_type: CollectStepType::Exec(
                    "nproc; cat /proc/loadavg; vmstat 1 2 2>/dev/null; mpstat -P ALL 1 1 2>/dev/null || top -bn1 2>/dev/null | head -12; ps aux --sort=-%cpu | head -10",
                ),
            },
            CollectStepDef {
                id: "memory",
                title: "内存、Swap 与 Top 内存进程",
                step_type: CollectStepType::Exec(
                    "free -h 2>/dev/null || free -m; cat /proc/meminfo | grep -E 'MemTotal|MemAvailable|MemFree|SwapTotal|SwapFree|Dirty|Writeback'; ps aux --sort=-%mem | head -10",
                ),
            },
            CollectStepDef {
                id: "disk",
                title: "磁盘容量、Inode 与 IO 状态",
                step_type: CollectStepType::Exec(
                    "df -h; df -i; mount | grep -E ' ro[,)]' || echo no_readonly_mount; iostat -xz 1 1 2>/dev/null | tail -20 || true",
                ),
            },
            CollectStepDef {
                id: "network",
                title: "网络接口、连接分布与监听端口",
                step_type: CollectStepType::Exec(
                    "ip -br a 2>/dev/null || ip addr 2>/dev/null || ifconfig -a 2>/dev/null; ip -s link 2>/dev/null | head -30; ss -tan 2>/dev/null | awk 'NR>1{s[$1]++} END{for(k in s) print k,s[k]}' || netstat -tan 2>/dev/null | awk 'NR>2{s[$6]++} END{for(k in s) print k,s[k]}'; ss -lntp 2>/dev/null | head -20 || netstat -lntp 2>/dev/null | head -20",
                ),
            },
            CollectStepDef {
                id: "proc_anomaly",
                title: "僵尸与不可中断(D)进程",
                step_type: CollectStepType::Exec(
                    "ps -eo stat,pid,ppid,user,%cpu,%mem,comm 2>/dev/null | awk '$1 ~ /^[DZ]/' | head -20 || echo none",
                ),
            },
            CollectStepDef {
                id: "services",
                title: "异常服务、文件句柄与时钟同步",
                step_type: CollectStepType::Exec(
                    "systemctl list-units --type=service --state=failed 2>/dev/null | head -15 || service --status-all 2>/dev/null | head -20; cat /proc/sys/fs/file-nr 2>/dev/null; timedatectl 2>/dev/null | head -6 || chronyc tracking 2>/dev/null | head -8 || ntpq -p 2>/dev/null | head -10 || date",
                ),
            },
            CollectStepDef {
                id: "kernel",
                title: "OOM 与内核异常日志",
                step_type: CollectStepType::Exec(
                    "dmesg -T 2>/dev/null | grep -iE 'oom|out of memory|killed process|segfault|i/o error' | tail -15 || dmesg 2>/dev/null | grep -iE 'oom|out of memory|killed process|segfault|i/o error' | tail -15; dmesg -T 2>/dev/null | tail -15 || dmesg 2>/dev/null | tail -15",
                ),
            },
        ],
        "health_java" => vec![
            host_basic(),
            java_basic(),
            CollectStepDef {
                id: "listen_ports",
                title: "端口监听",
                step_type: CollectStepType::Exec(
                    "ss -lntp 2>/dev/null | grep java || netstat -lntp 2>/dev/null | grep java",
                ),
            },
            CollectStepDef {
                id: "jvm_gc",
                title: "JVM GC 统计",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); jstat -gcutil $pid 2>/dev/null; jstat -gc $pid 2>/dev/null",
                ),
            },
            CollectStepDef {
                id: "jvm_flags",
                title: "JVM 启动参数",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); if [ -n \"$pid\" ]; then tr '\\0' ' ' < /proc/$pid/cmdline; fi",
                ),
            },
            CollectStepDef {
                id: "threads",
                title: "线程概况",
                step_type: CollectStepType::Exec(
                    "pid=$(pgrep -f java | head -1); if [ -n \"$pid\" ]; then ps -Lp $pid 2>/dev/null | wc -l; jstack -l $pid 2>/dev/null | head -80; fi",
                ),
            },
            CollectStepDef {
                id: "app_log",
                title: "应用日志",
                step_type: CollectStepType::Tail {
                    lines: 150,
                    config_key: "log_path",
                },
            },
            CollectStepDef {
                id: "gc_log",
                title: "GC 日志",
                step_type: CollectStepType::Tail {
                    lines: 150,
                    config_key: "gc_log_path",
                },
            },
        ],
        "mysql_slow" => vec![
            host_basic(),
            CollectStepDef {
                id: "mysql_proc",
                title: "MySQL 活跃会话",
                step_type: CollectStepType::Exec(
                    "mysql -h127.0.0.1 -P{{PORT}} -u{{USER}} -e \"SHOW FULL PROCESSLIST;\" 2>/dev/null || echo mysql_connect_failed",
                ),
            },
            CollectStepDef {
                id: "mysql_innodb",
                title: "InnoDB 状态与锁",
                step_type: CollectStepType::Exec(
                    "mysql -h127.0.0.1 -P{{PORT}} -u{{USER}} -e \"SHOW GLOBAL STATUS LIKE 'Threads%'; SHOW GLOBAL STATUS LIKE 'Innodb_row_lock%';\" 2>/dev/null",
                ),
            },
            CollectStepDef {
                id: "mysql_log",
                title: "MySQL 日志",
                step_type: CollectStepType::Tail {
                    lines: 200,
                    config_key: "log_path",
                },
            },
        ],
        "health_mysql" => vec![
            host_basic(),
            CollectStepDef {
                id: "mysql_alive",
                title: "MySQL 进程与端口",
                step_type: CollectStepType::Exec(
                    "ss -tlnp 2>/dev/null | grep {{PORT}} || netstat -tlnp 2>/dev/null | grep {{PORT}}; ps aux | grep -i mysqld | grep -v grep | head -5",
                ),
            },
            CollectStepDef {
                id: "mysql_status",
                title: "连接与核心指标",
                step_type: CollectStepType::Exec(
                    "mysql -h127.0.0.1 -P{{PORT}} -u{{USER}} -e \"SELECT VERSION(); SHOW GLOBAL STATUS WHERE Variable_name IN ('Uptime','Threads_connected','Threads_running','Max_used_connections','Slow_queries','Aborted_connects');\" 2>/dev/null || echo mysql_query_unavailable",
                ),
            },
            CollectStepDef {
                id: "mysql_log",
                title: "MySQL 错误日志",
                step_type: CollectStepType::Tail {
                    lines: 120,
                    config_key: "log_path",
                },
            },
        ],
        "redis_issue" | "health_redis" => vec![
            host_basic(),
            CollectStepDef {
                id: "redis_info",
                title: "Redis 内存与客户端",
                step_type: CollectStepType::Exec(
                    "redis-cli -h 127.0.0.1 -p {{PORT}} INFO server memory clients stats persistence 2>/dev/null | head -120 || echo redis_cli_unavailable",
                ),
            },
            CollectStepDef {
                id: "redis_slowlog",
                title: "Redis 慢日志",
                step_type: CollectStepType::Exec(
                    "redis-cli -h 127.0.0.1 -p {{PORT}} SLOWLOG GET 20 2>/dev/null || echo slowlog_unavailable",
                ),
            },
        ],
        "nginx_error" | "health_nginx" => vec![
            host_basic(),
            CollectStepDef {
                id: "nginx_proc",
                title: "Nginx 进程与连接",
                step_type: CollectStepType::Exec(
                    "ps aux | grep nginx | grep -v grep; ss -s 2>/dev/null; ss -tlnp 2>/dev/null | grep nginx",
                ),
            },
            CollectStepDef {
                id: "nginx_test",
                title: "Nginx 配置检查",
                step_type: CollectStepType::Exec(
                    "nginx -t 2>&1 || echo nginx_test_unavailable",
                ),
            },
            CollectStepDef {
                id: "nginx_log",
                title: "Nginx 错误日志",
                step_type: CollectStepType::Tail {
                    lines: 200,
                    config_key: "log_path",
                },
            },
        ],
        _ => vec![host_basic()],
    }
}

pub fn config_get(config_json: Option<&str>, key: &str) -> Option<String> {
    let text = config_json?;
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

#[cfg(test)]
mod scenario_tests {
    use super::*;
    use crate::collect_guard::validate_collect_steps;

    #[test]
    fn default_java_slow_steps_validate() {
        let steps = default_steps_for_scenario("java_slow");
        validate_collect_steps(&steps).expect("java_slow default steps should validate");
    }

    #[test]
    fn plan_markdown_roundtrip_fault_scenarios() {
        for id in [
            "full_gc",
            "java_slow",
            "java_thread",
            "java_heap",
            "java_oom",
            "host_overview",
            "cpu_high",
            "health_server",
            "mysql_slow",
            "redis_issue",
            "nginx_error",
            "health_mysql",
            "health_redis",
            "health_nginx",
        ] {
            let plan = get_scenario_plan(id).unwrap_or_else(|e| panic!("{id}: {e}"));
            parse_plan_markdown(&plan.markdown).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
}
