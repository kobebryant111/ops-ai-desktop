# AI 运维助手客户端 — 产品需求文档（PRD）

**版本：** V1.0  
**文档用途：** 供 AI / 开发人员实现桌面客户端  
**目标平台：** Windows 为主（开发环境 Mac，需支持打 Windows 包）  
**V1 原则：** 本地单机、SQLite 存储、SSH 明文密码（演示阶段）、OpenAI 兼容 LLM API  

---

## 1. 产品概述

### 1.1 产品名称

**AI 运维助手**（桌面客户端）

### 1.2 产品定位

面向运维人员的 **本地桌面工具**。用户预先配置服务器 SSH 连接、应用与中间件信息，通过 **SSH / 数据库只读连接** 自动采集运行证据，调用 **大模型** 完成 **故障诊断**，并保存 **诊断报告**。后续版本扩展巡检与报告导出。

### 1.3 核心价值

- 降低 Linux / JVM / 中间件排查门槛  
- 诊断过程 **证据驱动**，AI 不编造未采集的数据  
- 配置一次，反复诊断  

### 1.4 非目标（V1 不做）

- 堡垒机 / 跳板机集成  
- 密钥管理（V1 仅用户名 + 明文密码）  
- AI 自动执行任意 Shell（禁止）  
- 自动修复生产  
- 多用户权限 / 云端同步  
- 批量巡检（V1.2）  
- Word/PDF 导出（V1.3，V1 仅 Markdown 展示与保存）  

---

## 2. 技术栈（必须遵守）

| 层级 | 技术 |
|------|------|
| 桌面框架 | **Tauri v2** |
| 前端 | **React 18 + Vite 6 + TypeScript + TailwindCSS 3** |
| 后端（本地） | **Rust**：`rusqlite`, `ssh2`, `reqwest`, `tokio`, （`docx-rs` 预留 V1.3） |
| AI | **OpenAI 兼容 API**（如 DeepSeek、自建网关） |
| 数据库 | **SQLite**（bundled，随应用存储） |
| 前后端通信 | Tauri `invoke` 命令 |

### 2.1 项目结构

```text
ops-ai-desktop/
├── src/                          # React 前端
│   ├── pages/
│   │   ├── Dashboard.tsx
│   │   ├── Servers.tsx
│   │   ├── Resources.tsx
│   │   ├── Diagnosis.tsx
│   │   ├── Reports.tsx
│   │   └── Settings.tsx
│   ├── components/
│   ├── api/tauri.ts              # invoke 封装
│   └── App.tsx                   # Tab 路由
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── db.rs                   # SQLite
│   │   ├── models.rs
│   │   ├── commands.rs             # Tauri commands
│   │   ├── collector/              # SSH 采集
│   │   ├── diagnosis_runner.rs     # 诊断编排
│   │   ├── scenarios.rs
│   │   ├── ssh.rs
│   │   ├── llm.rs
│   │   └── state.rs
│   └── tauri.conf.json
└── docs/
    └── PRD.md
```

---

## 3. 信息架构（Tab 导航）

顶部 Tab（V1 全部可见，未实现功能可灰态 +「即将推出」）：

| 序号 | Tab 名称 | V1 范围 |
|------|----------|---------|
| 1 | **仪表盘** | ✅ 完整实现 |
| 2 | **服务器管理** | ✅ 完整实现 |
| 3 | **应用 & 中间件** | ✅ 完整实现 |
| 4 | **诊断** | ✅ **V1 核心** |
| 5 | **巡检** | ⏸ 占位页 |
| 6 | **报告** | ✅ 简版（列表 + 详情） |
| — | **设置**（右上角入口） | ✅ 完整实现 |

---

## 4. 全局设置

### 4.1 入口

右上角齿轮 → 设置页 / 抽屉。

### 4.2 AI 配置

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| ai_enabled | boolean | 是 | true | 关闭时用 Mock 报告 |
| ai_base_url | string | 是 | — | 如 `https://api.xxx.com/v1` |
| ai_api_key | string | 是 | — | 密码框，本地存储 |
| ai_model | string | 是 | — | 如 `deepseek-chat` |
| ai_timeout_ms | number | 否 | 120000 | LLM HTTP 超时 |

**功能：**

- 「测试 AI 连接」：发送最小 chat 请求，成功/失败 Toast  
- 保存到 SQLite `settings` 表  

### 4.3 通用配置

| 字段 | 默认值 | 说明 |
|------|--------|------|
| ssh_default_port | 22 | 新服务器默认端口 |
| ssh_connect_timeout_sec | 10 | SSH 连接超时 |
| evidence_max_step_bytes | 8192 | 单步输出截断 |
| evidence_max_total_bytes | 32768 | 给 LLM 的总证据上限 |

### 4.4 安全提示（UI 必须展示）

> 当前版本在本地 SQLite 中以明文存储 SSH / 数据库密码，仅适用于测试与演示环境。

---

## 5. Tab1：仪表盘

### 5.1 目标

打开应用第一眼看到 **已录入资产全貌**，快速跳转诊断与管理。

### 5.2 布局

**顶部统计卡片（4 个）：**

1. 服务器总数  
2. 应用 & 中间件总数  
3. 中间件数量（Redis + MySQL + Nginx 等非 Java）  
4. 最近 7 天诊断次数  

**筛选栏：** 搜索框（名称/IP）+ 环境筛选（全部 / prod / test / dev）

**主区域：服务器卡片网格**

每张卡片展示：

- 显示名称、IP、环境标签  
- 关联资源数量及类型摘要（如 `Java×2 Redis×1`）  
- SSH 探测状态：🟢 成功 / 🔴 失败 / ⚪ 未测试  
- 按钮：`详情` | `诊断 →`  

**侧栏 / 底部：最近诊断（最多 5 条）**

- 标题、对象、时间、状态  
- 点击跳转报告详情  

**空状态：** 无服务器时，大按钮「添加第一台服务器」→ 跳转 Tab2  

### 5.3 功能需求 ID

| ID | 需求 | 优先级 |
|----|------|--------|
| D-01 | 统计卡片数据正确 | P0 |
| D-02 | 服务器卡片列表 | P0 |
| D-03 | 卡片展示关联资源数 | P0 |
| D-04 | 搜索与环境筛选 | P1 |
| D-05 | SSH 最近探测状态展示 | P1 |
| D-06 | 跳转诊断（带 server_id） | P0 |
| D-07 | 最近诊断列表 | P1 |
| D-08 | 空状态引导 | P0 |

---

## 6. Tab2：服务器管理

### 6.1 功能

- 服务器 CRUD  
- SSH 测试连接  
- 列表搜索、环境筛选  

### 6.2 数据模型：`servers`

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| id | TEXT (UUID) | PK | |
| name | TEXT | 是 | 显示名 |
| host | TEXT | 是 | IP 或域名 |
| port | INTEGER | 是 | 默认 22 |
| username | TEXT | 是 | |
| password | TEXT | 是 | **V1 明文** |
| env | TEXT | 是 | `prod` / `test` / `dev` |
| os_type | TEXT | 否 | 如 CentOS 7 |
| tags | TEXT | 否 | 逗号分隔 |
| remark | TEXT | 否 | |
| last_probe_status | TEXT | 否 | `success` / `failed` / null |
| last_probe_at | TEXT | 否 | ISO8601 |
| last_probe_message | TEXT | 否 | 失败原因 |
| created_at | TEXT | 是 | |
| updated_at | TEXT | 是 | |

### 6.3 表单校验

- `name`, `host`, `username` 非空  
- `port` 1–65535  
- `env` 必须为枚举值  

### 6.4 功能需求 ID

| ID | 需求 | 优先级 |
|----|------|--------|
| S-01 | 新增/编辑/删除 | P0 |
| S-02 | 表单校验 | P0 |
| S-03 | 测试连接（SSH 登录 echo ok） | P0 |
| S-04 | 密码掩码 + 显示切换 | P0 |
| S-05 | 搜索与环境筛选 | P1 |
| S-06 | 删除前确认；有关联资源时警告 | P1 |
| S-07 | 测试连接后更新 last_probe_* | P1 |

---

## 7. Tab3：应用 & 中间件

### 7.1 功能

- 左侧：服务器列表  
- 右侧：选中服务器下的资源列表 + CRUD  
- 按资源类型动态表单  

### 7.2 数据模型：`resources`

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| id | TEXT (UUID) | PK | |
| server_id | TEXT | FK | → servers.id |
| type | TEXT | 是 | 见 7.3 |
| name | TEXT | 是 | |
| port | INTEGER | 否 | |
| config_json | TEXT | 否 | JSON 字符串 |
| remark | TEXT | 否 | |
| created_at | TEXT | 是 | |
| updated_at | TEXT | 是 | |

### 7.3 资源类型 `type` 枚举

| type | 显示名 | config_json 字段 |
|------|--------|------------------|
| `java` | Java 应用 | `app_port`, `log_path`, `gc_log_path`, `install_path` |
| `redis` | Redis | `port`, `password` |
| `mysql` | MySQL | `host`, `port`, `database`, `username`, `password` |
| `nginx` | Nginx | `port`, `config_path` |
| `process` | 通用进程 | `process_name`, `log_path` |
| `other` | 其他 | `description` |

**Java config_json 示例：**

```json
{
  "app_port": 8080,
  "log_path": "/data/logs/app.log",
  "gc_log_path": "/data/logs/gc.log",
  "install_path": "/opt/app"
}
```

**MySQL config_json 示例：**

```json
{
  "host": "127.0.0.1",
  "port": 3306,
  "database": "core_db",
  "username": "readonly",
  "password": "secret"
}
```

### 7.4 功能需求 ID

| ID | 需求 | 优先级 |
|----|------|--------|
| A-01 | 左服务器右资源布局 | P0 |
| A-02 | 资源 CRUD | P0 |
| A-03 | 按 type 动态表单 | P0 |
| A-04 | 类型图标区分 | P1 |
| A-05 | MySQL 测试连接（可选 P1） | P1 |
| A-06 | 删除服务器时提示关联资源 | P1 |

---

## 8. Tab4：诊断（V1 核心）

### 8.1 定位

**选对象 → 选场景 → 自动采集 → AI 分析 → 追问 → 保存报告**

- **不是** AI 自由执行 Shell  
- **是** 预置场景采集包 + LLM 分析证据  

### 8.2 页面布局

**左侧（配置区，宽约 320px）：**

1. **选择服务器**（下拉，必填）  
2. **选择资源**（下拉，可选；选后过滤场景）  
3. **选择场景**（单选卡片列表）  
4. **补充说明**（textarea，可选）  
5. **开始诊断** 按钮  

**右侧（结果区）：**

- 采集进度步骤列表（实时更新）  
- AI 报告（Markdown 渲染）  
- 原始证据（Accordion 折叠，按 step 展示）  
- 底部：追问输入框 | 保存报告 | 重新诊断 | 复制 Markdown  

**入口联动：**

- 仪表盘 `诊断→`：预填 `server_id`  
- 资源页 `诊断`：预填 `server_id` + `resource_id` + 默认场景  

### 8.3 诊断场景（V1 必做）

| scenario_id | 显示名 | 适用 | 说明 |
|-------------|--------|------|------|
| `host_overview` | 主机健康概览 | 仅服务器 | 通用 |
| `full_gc` | Full GC / JVM | Java 资源 | 需 gc_log_path |
| `cpu_high` | CPU 使用率高 | 服务器/任意 | |
| `disk_full` | 磁盘空间不足 | 服务器 | |
| `memory_high` | 内存不足 | 服务器 | |
| `custom` | 自定义描述 | 任意 | 仅 host_basic + AI |

**V1 选做（有时间则做）：** `redis_health`, `mysql_health`

**场景与资源联动：**

- type=`java` → 默认选中 `full_gc`  
- type=`redis` → `redis_health`  
- type=`mysql` → `mysql_health`  
- 仅服务器 → `host_overview`  

### 8.4 采集包定义（Rust 实现，白名单）

每个场景 = `steps[]`，每步执行后写入 `evidence_json`。

#### `host_overview`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | `uptime`, `free -h`, `df -h`, `uname -a` |
| load_top | ssh_exec | `top -b -n 1 \| head -20` 或 `ps aux --sort=-%cpu \| head -15` |

#### `full_gc`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | 同上 |
| java_process | ssh_exec | `ps -ef \| grep java \| grep -v grep` |
| gc_log | ssh_tail | path=`resource.config.gc_log_path`，lines=300；未配置则 skip |
| jstat | ssh_exec | `jstat -gcutil 1 1 2>/dev/null \|\| echo jstat_unavailable` |

#### `cpu_high`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | 同上 |
| cpu_detail | ssh_exec | `mpstat 1 1 2>/dev/null; ps aux --sort=-%cpu \| head -20` |

#### `disk_full`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | 同上 |
| disk_detail | ssh_exec | `df -h; df -i` |
| large_dirs | ssh_exec | `du -xh /var/log /tmp /data 2>/dev/null \| sort -hr \| head -20` |

#### `memory_high`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | 同上 |
| mem_detail | ssh_exec | `free -h; ps aux --sort=-%mem \| head -20` |

#### `custom`

| step_id | type | 内容 |
|---------|------|------|
| host_basic | ssh_preset | 同上 |

**采集规则：**

- 单步失败 **不中断**，标记 `status=failed` + `error`  
- 输出超过 `evidence_max_step_bytes` 截断，`truncated=true`  
- 汇总给 LLM 前总大小不超过 `evidence_max_total_bytes`  

### 8.5 诊断状态机

| status | 说明 |
|--------|------|
| `pending` | 已创建未开始 |
| `connecting` | SSH 连接中 |
| `collecting` | 采集中 |
| `analyzing` | 调 LLM |
| `success` | 完成 |
| `partial` | 完成但有失败步骤 |
| `failed` | SSH 全失败或 LLM 失败 |

### 8.6 AI 分析

**System Prompt（固定）：**

```text
你是企业内网运维诊断助手。仅根据用户提供的「诊断场景」「对象信息」「采集证据」进行分析。
输出 Markdown，必须包含以下章节：
1. 基本信息
2. 现象摘要
3. 关键证据（引用采集项）
4. 可能原因（按概率排序）
5. 建议排查步骤
6. 风险等级（低/中/高）
7. 数据缺失说明（如有失败步骤）

禁止编造未出现在证据中的数值、日志内容或配置项。
若证据不足，明确说明无法判断的部分。
```

**User Prompt 模板：**

```text
## 诊断场景
{scenario_name}

## 诊断对象
服务器: {server_name} ({host}, {env})
{resource_line}  // 若有：应用: {name} ({type}, port {port})
用户补充: {user_note}

## 采集证据
{formatted_evidence}

请输出完整诊断报告。
```

**Mock 模式（ai_enabled=false）：**

返回固定模板 + 证据前 500 字符摘要。

### 8.7 追问（V1 必做）

- 诊断成功后，用户可在底部输入追问  
- 上下文 = system + 首诊 user prompt + 首份报告 + 追问历史  
- **V1 追问不再 SSH**，仅 LLM 对话  
- 最多保留最近 10 轮追问  

### 8.8 数据模型

**`diagnosis_sessions`**

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | |
| server_id | TEXT | |
| resource_id | TEXT | 可空 |
| scenario_id | TEXT | |
| user_note | TEXT | |
| status | TEXT | 状态机 |
| evidence_json | TEXT | 完整 JSON |
| report_markdown | TEXT | |
| chat_history_json | TEXT | 追问 `[{role,content}]` |
| error_message | TEXT | |
| created_at | TEXT | |
| finished_at | TEXT | |

**`reports`**

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | |
| type | TEXT | `diagnosis` |
| ref_id | TEXT | diagnosis_sessions.id |
| title | TEXT | 自动生成，如「Full GC · app-server-01」 |
| summary | TEXT | 报告前 120 字 |
| markdown | TEXT | |
| created_at | TEXT | |

### 8.9 诊断功能需求 ID

| ID | 需求 | 优先级 |
|----|------|--------|
| DG-01 | 选择服务器/资源/场景 | P0 |
| DG-02 | 开始诊断异步执行 | P0 |
| DG-03 | 采集进度 UI 实时更新 | P0 |
| DG-04 | 6 个 V1 场景采集包 | P0 |
| DG-05 | AI 报告 Markdown 渲染 | P0 |
| DG-06 | 原始证据折叠展示 | P0 |
| DG-07 | partial / failed 状态与提示 | P0 |
| DG-08 | 追问（不补采） | P0 |
| DG-09 | 保存报告到 reports 表 | P0 |
| DG-10 | 录入字段联动（gc_log_path 等） | P0 |
| DG-11 | 配置不完整时 UI 警告 | P1 |

---

## 9. Tab5：巡检（V1 占位）

展示占位页：

- 文案：「批量巡检功能即将推出」  
- 灰态按钮，不可点击  

**V1.2 规划（本次不实现）：** 多选服务器 + 模板批量跑 `host_overview` + 汇总报告  

---

## 10. Tab6：报告（V1 简版）

### 10.1 功能

- 列表：标题、类型、对象、时间、状态  
- 详情：Markdown 渲染 + 关联 evidence 折叠  
- 搜索：按标题  
- 删除报告  

### 10.2 功能需求 ID

| ID | 需求 | 优先级 |
|----|------|--------|
| RP-01 | 报告列表 | P0 |
| RP-02 | 报告详情 | P0 |
| RP-03 | 删除 | P1 |
| RP-04 | 从诊断页「保存报告」写入 | P0 |

---

## 11. SQLite 建表 SQL

```sql
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS servers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  host TEXT NOT NULL,
  port INTEGER NOT NULL DEFAULT 22,
  username TEXT NOT NULL,
  password TEXT NOT NULL,
  env TEXT NOT NULL,
  os_type TEXT,
  tags TEXT,
  remark TEXT,
  last_probe_status TEXT,
  last_probe_at TEXT,
  last_probe_message TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS resources (
  id TEXT PRIMARY KEY,
  server_id TEXT NOT NULL,
  type TEXT NOT NULL,
  name TEXT NOT NULL,
  port INTEGER,
  config_json TEXT,
  remark TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS diagnosis_sessions (
  id TEXT PRIMARY KEY,
  server_id TEXT NOT NULL,
  resource_id TEXT,
  scenario_id TEXT NOT NULL,
  user_note TEXT,
  status TEXT NOT NULL,
  evidence_json TEXT,
  report_markdown TEXT,
  chat_history_json TEXT,
  error_message TEXT,
  created_at TEXT NOT NULL,
  finished_at TEXT,
  FOREIGN KEY (server_id) REFERENCES servers(id)
);

CREATE TABLE IF NOT EXISTS reports (
  id TEXT PRIMARY KEY,
  type TEXT NOT NULL,
  ref_id TEXT NOT NULL,
  title TEXT NOT NULL,
  summary TEXT,
  markdown TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_resources_server ON resources(server_id);
CREATE INDEX IF NOT EXISTS idx_diagnosis_created ON diagnosis_sessions(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_reports_created ON reports(created_at DESC);
```

**数据库文件路径：** `{app_data_dir}/ops_ai.db`（Tauri `app_data_dir`）

---

## 12. Tauri Commands（Rust ↔ 前端）

### 12.1 设置

| Command | 参数 | 返回 |
|---------|------|------|
| `get_settings` | — | `Settings` |
| `save_settings` | `Settings` | `()` |
| `test_ai_connection` | — | `{ ok: bool, message: string }` |

### 12.2 服务器

| Command | 参数 | 返回 |
|---------|------|------|
| `list_servers` | `{ env?, keyword? }` | `Server[]` |
| `get_server` | `id` | `Server` |
| `create_server` | `ServerInput` | `Server` |
| `update_server` | `id, ServerInput` | `Server` |
| `delete_server` | `id` | `()` |
| `test_server_connection` | `id` | `{ ok, message }` |

### 12.3 资源

| Command | 参数 | 返回 |
|---------|------|------|
| `list_resources` | `{ server_id? }` | `Resource[]` |
| `create_resource` | `ResourceInput` | `Resource` |
| `update_resource` | `id, ResourceInput` | `Resource` |
| `delete_resource` | `id` | `()` |

### 12.4 仪表盘

| Command | 参数 | 返回 |
|---------|------|------|
| `get_dashboard_stats` | — | `{ server_count, resource_count, middleware_count, diagnosis_count_7d }` |
| `list_server_cards` | `{ env?, keyword? }` | `ServerCard[]` |
| `list_recent_diagnosis` | `limit` | `DiagnosisSummary[]` |

### 12.5 诊断

| Command | 参数 | 返回 |
|---------|------|------|
| `list_scenarios` | `{ resource_type? }` | `Scenario[]` |
| `start_diagnosis` | `{ server_id, resource_id?, scenario_id, user_note? }` | `{ diagnosis_id }` |
| `get_diagnosis_status` | `diagnosis_id` | `{ status, steps: StepProgress[] }` |
| `get_diagnosis_result` | `diagnosis_id` | `DiagnosisResult` |
| `diagnosis_chat` | `{ diagnosis_id, message }` | `{ reply: string }` |
| `save_diagnosis_report` | `diagnosis_id` | `{ report_id }` |

**长任务实现：**

- `start_diagnosis` 在后台线程执行  
- 前端每 500ms 轮询 `get_diagnosis_status` 直到 `success|partial|failed`  
- 再调 `get_diagnosis_result`  

### 12.6 报告

| Command | 参数 | 返回 |
|---------|------|------|
| `list_reports` | `{ keyword? }` | `ReportSummary[]` |
| `get_report` | `id` | `ReportDetail` |
| `delete_report` | `id` | `()` |

---

## 13. 证据 JSON Schema

```typescript
interface EvidenceBundle {
  diagnosis_id: string;
  scenario_id: string;
  target: {
    server_name: string;
    host: string;
    env: string;
    resource_name?: string;
    resource_type?: string;
  };
  collected_at: string;
  steps: Array<{
    id: string;
    title: string;
    status: "success" | "failed" | "skipped";
    duration_ms: number;
    output?: string;
    error?: string;
    truncated?: boolean;
  }>;
}
```

---

## 14. UI / UX 规范

### 14.1 视觉（Neo-Brutalism）

- TailwindCSS，浅色为主  
- **粗黑边框**（3px solid #000）  
- **硬阴影**（4px 4px 0 #000，无 blur）  
- **背景**：浅蓝 `#b8dcff` + 32px 网格线  
- 主色：蓝 `#3b82f6`、黄 `#fde047`、绿 `#86efac`、红 `#fca5a5`  
- 状态色：成功绿、失败红、警告黄、进行中蓝  

### 14.2 交互

- 所有异步操作按钮 loading 态  
- Toast / 行内提示成功/失败  
- destructive 操作二次确认  
- Markdown 渲染：`react-markdown` + `remark-gfm`  

### 14.3 路由

- Tab 切换用 React state  
- 支持导航上下文：`serverId`, `resourceId`, `reportId`  

---

## 15. 日志与错误

- Rust 写本地日志：`{app_data_dir}/logs/app.log`（可选）  
- **禁止** log 打印 password / api_key  
- SSH / LLM 错误信息返回给前端展示  

---

## 16. 开发顺序

1. **脚手架**：Tauri v2 + React + TS + Tailwind + SQLite 初始化  
2. **Settings**：读写 + AI 测试  
3. **Servers CRUD** + SSH test  
4. **Resources CRUD** + 动态表单  
5. **Dashboard**：统计 + 卡片 + 空状态  
6. **Collector 引擎**：ssh2 连接 + preset/tail/exec  
7. **Diagnosis 编排**：场景 + 后台任务 + 进度  
8. **LLM 客户端**：reqwest OpenAI 兼容 + Mock  
9. **Diagnosis UI**：完整交互 + 追问  
10. **Reports** 列表/详情/保存  
11. **巡检占位页**  
12. **Windows 打包** + README  

---

## 17. V1 验收标准

1. 可配置 AI Key，测试连接成功/失败有提示  
2. 可 CRUD 服务器，密码重启后仍在，SSH 测试连接可用  
3. 可在服务器下 CRUD Java/Redis/MySQL 资源  
4. 仪表盘正确展示统计与服务器卡片  
5. 诊断 `host_overview` 对真实 SSH 服务器可采集并出 AI 报告  
6. 诊断 `full_gc` 使用录入的 `gc_log_path`  
7. 采集步骤部分失败时状态为 `partial`，报告含「数据缺失说明」  
8. 追问至少可用 3 轮  
9. 诊断报告可保存并在报告 Tab 查看  
10. Windows 可安装运行（或 Mac dev + 文档说明 win build 方式）  

---

## 18. 给 AI 开发者的明确约束

1. **禁止** LLM 直接生成并执行 Shell 命令  
2. **禁止** 在日志中输出密码  
3. **必须** 使用 SQLite，不用远程 DB  
4. **必须** 诊断采集走预置 step，见第 8.4 节  
5. **必须** 实现 Tauri commands，见第 12 节  
6. 前端文案 **中文**  

---

## 19. 后续版本（本次不实现）

| 版本 | 内容 |
|------|------|
| V1.1 | redis/mysql 诊断场景、追问触发补采 |
| V1.2 | 批量巡检 |
| V1.3 | docx-rs 导出 Word |
| V2 | 堡垒机、密钥管理、加密存储 |

---

**文档结束。**
