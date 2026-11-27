# agy-statusline

零外部依赖的 **Google Antigravity CLI (`agy`)** 自定义状态栏渲染器，使用纯 Rust 标准库编写，单次端到端执行耗时 **< 1 ms**（Release 二进制约 338 KB）。

---

## 效果预览

**日常会话（`auto` 模式，无运行中子代理）：**
```text
164K/1M │ 5h: 82% · 7d: 95%                                                       Gemini 4 Neon (High)
Artifact: 1(Ctrl+R)                                                                               auto
```

**复杂任务（含 Artifact、后台任务、多个运行中子代理）：**
```text
235K/1M │ 5h: 89% · 7d: 97%                                                       Gemini 4 Neon (High)
Artifact: 3(Ctrl+R) · Tasks: 5(/tasks) · Subagents: 2(/agents)                                    plan
  ↳ [running] research │ Gemini 3.5 Flash Lite │ Read lines 1-10 of docs/statusline-fields.md…
  ↳ [running] self     │ Gemini 4 Neon (High)  │ Refactor renderer and add unit tests…
```

*(当第二行无 Artifact/Task/运行中子代理且处于 `default` 模式时，自动折叠为单行。)*

---

## 布局与规则

| 行 | 左侧 | 右侧 | 说明 |
| :--- | :--- | :--- | :--- |
| **第 1 行** | 当前上下文占用（`K/1M`） + `gemini-5h` / `gemini-weekly` 配额剩余百分比 | `model.display_name` | 上下文按绝对 token 阈值着色：`< 200K` 绿、`200K–400K` 橙、`≥ 400K` 红；配额使用固定配色 |
| **第 2 行** | `Artifact: N(Ctrl+R)` · `Tasks: N(/tasks)` · `Subagents: N(/agents)`（均 `> 0` 才显示） | `cycle_mode`（按模式区分配色，`default` 模式省略不显示） | 左右全空时自动整行隐藏 |
| **第 3+ 行** | 逐行展示所有 `status == "running"` 的子代理明细（`status` / `name` / `model` / `role`） | — | 不限数量，按 `terminal_width` 与中英文显示宽度精准截断 `role` |
| **第 4 行** | 预留 `render_swarm_line` 扩展位 | — | 待官方 `statusLine` JSON 暴露专属 Swarm 字段后接入 |

配色默认针对 `colorScheme: "light"` 浅色终端做高对比度优化，可在 `src/main.rs` 顶部常量区自由调整。

---

## 构建与启用

### 1. 编译并安装

```bash
cargo test
cargo build --release
cp target/release/agy-statusline ~/.local/bin/agy-statusline
```

### 2. 在 `agy` 中启用（完全替换默认状态栏）

在 `agy` 输入框中直接执行：

```text
/statusline ~/.local/bin/agy-statusline
```

或者在 `~/.gemini/antigravity-cli/settings.json` 中配置：

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.local/bin/agy-statusline",
    "stack_with_default": false
  }
}
```

### 3. 本地调试

```bash
cat sample.json | ~/.local/bin/agy-statusline
```

---

## 项目结构

```text
agy-statusline/
├── Cargo.toml                  # 零外部依赖，release 开启 LTO + strip
├── src/
│   ├── main.rs                 # 状态栏渲染、ANSI 配色、宽字符对齐与单元测试
│   └── json.rs                 # 零依赖 RFC-8259 递归下降 JSON 解析器
└── docs/
    └── statusline-fields.md    # agy statusLine stdin JSON 完整字段表与脱敏实测快照
```

字段含义与实测细节详见 [docs/statusline-fields.md](./docs/statusline-fields.md)。
