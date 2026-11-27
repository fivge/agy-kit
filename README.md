# agy-kit

**Google Antigravity CLI (`agy`)** 的体验优化与外围增强工具箱，聚合自定义终端渲染工具、生命周期安全护栏与实测协议参考文档（不含提示词/`AGENTS.md` 规则）。

---

## 模块总览

| 模块 | 状态 | 职责 | 入口文档 |
| :--- | :---: | :--- | :--- |
| **`tools/statusline`** | ✅ 已落地 | 零外部依赖 Rust 自定义状态栏渲染器（`agy-statusline`，< 1 ms） | [tools/statusline/README.md](./tools/statusline/README.md) |
| **`hooks/dcg`** | ✅ 已接入 | 基于开源 Rust 库 `dcg` 的 `PreToolUse` 高危 Shell 命令防火墙 | [hooks/dcg/README.md](./hooks/dcg/README.md) |
| **`tools/title`** | 🚧 预留 | 自定义终端窗口/标签页标题渲染器（`agy-title`，对应 `/title`） | [tools/title/README.md](./tools/title/README.md) |
| **`docs/`** | ✅ 已整理 | `agy` `statusLine` / `title` `stdin` JSON 完整字段表与脱敏实测快照 | [docs/statusline-fields.md](./docs/statusline-fields.md) |

---

## 目录结构

```text
agy-kit/
├── Cargo.toml                     # Cargo Workspace（统一管理所有 Rust 小工具）
├── Cargo.lock
├── README.md
├── tools/
│   ├── statusline/                # 自定义状态栏（产出二进制 agy-statusline）
│   │   ├── Cargo.toml
│   │   ├── README.md
│   │   └── src/
│   │       ├── main.rs
│   │       └── json.rs
│   └── title/                     # 预留：自定义终端窗口标题（未来产出 agy-title）
│       └── README.md
├── hooks/
│   └── dcg/                       # Destructive Command Guard (dcg) 接入与核验指南
│       ├── README.md
│       └── hooks.example.json
└── docs/
    └── statusline-fields.md       # agy statusLine/title stdin JSON 完整字段对照与脱敏快照
```

---

## 快速上手

### 1. 构建并安装内置 Rust 工具

```bash
cargo test
cargo build --release
cp target/release/agy-statusline ~/.local/bin/agy-statusline
```

在 `agy` 输入框中启用自定义状态栏：

```text
/statusline ~/.local/bin/agy-statusline
```

### 2. 接入 `dcg` 高危命令护栏

```bash
# 仅安装二进制（不自动改动其他 CLI 配置）
curl -fsSL "https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/install.sh" | bash

# 注册到 agy 全局 ~/.gemini/config/hooks.json
dcg install --agy
```

重开 `agy`（或 `agy -c`）后运行 `/hooks` 即可确认已加载生效，详见 [hooks/dcg/README.md](./hooks/dcg/README.md)。
