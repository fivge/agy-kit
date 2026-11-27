# agy-title

零外部依赖的 **Google Antigravity CLI (`agy`)** 自定义终端窗口/标签页标题渲染器，基于纯 Rust 2024 标准库编写，单次执行 **< 1 ms**。

---

## 效果预览（Windows Terminal / 多标签页）

```text
[ ✨ agy-kit · 实现 title ]   [ 🌀 ai-insight · 修登录 bug ]   [ 🔔 web-app ]
```

* 无 `conversation_title` 时自动显示为 `✨ agy-kit`（家目录显示为 `~`）
* `conversation_title` 过长时按中英文显示宽度自动截断并补 `…`（上限 24 列）

---

## 状态图标规则（优先级从高到低）

| 条件 | 图标 | 含义 |
| :--- | :---: | :--- |
| `tool_confirmation_pending == true` | `🔔` | 等待权限/工具确认（最高优先级） |
| `agent_state` = `working` / `tool_use` / `reviewing` | `🌀` | 工作中 / 执行工具 |
| `agent_state` = `authenticating` / `initializing` | `⏳` | 认证 / 初始化中 |
| `agent_state` = `error` | `❌` | 出错 |
| `agent_state` = `idle`（及其他默认态） | `✨` | 空闲待命（Gemini 品牌标识） |

---

## 构建与启用

在仓库根目录执行：

```bash
cargo test -p agy-title
cargo build --release -p agy-title
cp target/release/agy-title ~/.local/bin/agy-title
```

在 `agy` 输入框中直接启用：

```text
/title ~/.local/bin/agy-title
```

或写入 `~/.gemini/antigravity-cli/settings.json`：

```json
{
  "title": {
    "type": "command",
    "command": "~/.local/bin/agy-title",
    "enabled": true
  }
}
```

> 提示：在 Windows Terminal 中，若启用后标题未变化，请确认对应 Profile 未开启 `suppressApplicationTitle: true`。

本地调试：

```bash
echo '{"agent_state":"idle","workspace":{"current_dir":"/home/user/dev/agy-kit"},"conversation_title":"优化标题"}' | ~/.local/bin/agy-title
```

输入字段详见 [../../docs/statusline-fields.md](../../docs/statusline-fields.md)。
