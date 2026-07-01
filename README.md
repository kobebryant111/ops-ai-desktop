# Ops AI Desktop

AI 运维助手桌面客户端 — Tauri v2 + React + Rust + SQLite

## 功能

- **仪表盘**：资产总览、服务器卡片、快捷诊断
- **服务器管理**：SSH 配置、测试连接
- **应用 & 中间件**：Java / Redis / MySQL 等资源录入
- **AI 诊断**：SSH 采集证据 + 大模型分析报告 + 追问
- **报告**：诊断报告保存与查看
- **设置**：AI API / SSH 参数

UI 风格：**Neo-Brutalism**（粗边框 + 硬阴影 + 网格背景）

## 环境要求

- Node.js 18+
- Rust (rustup)
- macOS: Xcode Command Line Tools
- Windows 打包: 建议在 Windows 或 GitHub Actions 上 `npm run tauri build`

## 开发

```bash
cd ops-ai-desktop
npm install
npm run tauri dev
```

## 构建

```bash
npm run tauri build
```

## GitHub Actions 打 Windows 包（推荐）

在 Mac 上交叉编译 Windows 包环境复杂，**推荐推送到 GitHub 后由 Actions 在 `windows-latest` 上自动打包**。

1. 初始化并推送仓库：

```bash
cd ops-ai-desktop
git init
git add .
git commit -m "init ops-ai-desktop"
git remote add origin <你的 GitHub 仓库地址>
git push -u origin main
```

2. 打开 GitHub 仓库 → **Actions** → **Build Windows** → **Run workflow**（或 push 到 `main` / 打 tag `v0.1.0` 自动触发）。

3. 构建完成后，在对应 Run 页面的 **Artifacts** 下载 `Ops-AI-Desktop-Windows`（内含 `.exe` 安装包，如有则含 `.msi`）。

打 tag（如 `v0.1.0`）推送时，还会自动创建 **GitHub Release** 并附上安装包。

## 数据存储

- SQLite: `{app_data_dir}/ops_ai.db`
- macOS: `~/Library/Application Support/com.opsai.desktop/`

## 安全提示

V1 在本地 **明文存储** SSH 密码与 AI Key，仅用于测试/演示。

## 技术栈

| 层级 | 技术 |
|------|------|
| 桌面 | Tauri v2 |
| 前端 | React 18 + Vite + TypeScript + TailwindCSS 3 |
| 后端 | Rust (rusqlite, ssh2, reqwest, tokio) |
| AI | OpenAI 兼容 API |

详细需求见 [docs/PRD.md](./docs/PRD.md)（完整产品需求文档，可交给 AI 继续开发）。
