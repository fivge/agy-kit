# agy-kit

**Google Antigravity CLI (`agy`)** 的体验优化与外围增强工具箱，聚合自定义终端渲染工具、生命周期安全护栏与实测协议参考文档（不含提示词/`AGENTS.md` 规则）。

---

## 模块总览

| 模块 | 状态 | 职责 | 入口文档 |
| :--- | :---: | :--- | :--- |
| **`tools/statusline`** | ✅ 已落地 | 零外部依赖 Rust 自定义状态栏渲染器（`agy-statusline`，< 1 ms） | [tools/statusline/README.md](./tools/statusline/README.md) |
| **`tools/title`** | ✅ 已落地 | 零外部依赖 Rust 自定义终端窗口标题渲染器（`agy-title`，< 1 ms） | [tools/title/README.md](./tools/title/README.md) |
| **`hooks/dcg`** | ✅ 已接入 | 基于开源 Rust 库 `dcg` 的 `PreToolUse` 高危 Shell 命令防火墙 | [hooks/dcg/README.md](./hooks/dcg/README.md) |
| **`crates/agy-common`** | ✅ 内部库 | 零外部依赖 JSON 解析器与终端宽字符计算/截断公共库 | — |
| **`docs/`** | ✅ 已整理 | `agy` `statusLine` / `title` `stdin` JSON 完整字段表与脱敏实测快照 | [docs/statusline-fields.md](./docs/statusline-fields.md) |

---

## 目录结构

```text
agy-kit/
├── Cargo.toml                     # Cargo Workspace（统一管理所有 Rust 小工具）
├── Cargo.lock
├── README.md
├── crates/
│   └── agy-common/                # 共享零依赖 JSON 解析与终端宽度/截断工具
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── json.rs
│           └── text.rs
├── tools/
│   ├── statusline/                # 自定义状态栏（产出二进制 agy-statusline）
│   │   ├── Cargo.toml
│   │   ├── README.md
│   │   └── src/main.rs
│   └── title/                     # 自定义终端窗口标题（产出二进制 agy-title）
│       ├── Cargo.toml
│       ├── README.md
│       └── src/main.rs
├── hooks/
│   └── dcg/                       # Destructive Command Guard (dcg) 接入与核验指南
│       ├── README.md
│       └── hooks.example.json
└── docs/
    └── statusline-fields.md       # agy statusLine/title stdin JSON 完整字段对照与脱敏快照
```

---

## 快速上手

### 1. 编译并安装全部 Rust 工具

```bash
cargo test --workspace
cargo build --release --workspace
cp target/release/agy-statusline target/release/agy-title ~/.local/bin/
```

在 `agy` 输入框中分别启用：

```text
/statusline ~/.local/bin/agy-statusline
/title ~/.local/bin/agy-title
```

### 2. 接入 `dcg` 高危命令护栏

```bash
# 仅安装二进制（不自动改动其他 CLI 配置）
curl -fsSL "https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/install.sh" | bash

# 注册到 agy 全局 ~/.gemini/config/hooks.json
dcg install --agy
```

重开 `agy`（或 `agy -c`）后运行 `/hooks` 即可确认已加载生效，详见 [hooks/dcg/README.md](./hooks/dcg/README.md)。
