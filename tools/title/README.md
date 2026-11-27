# agy-title（预留）

用于后续实现 **Google Antigravity CLI (`agy`)** 自定义终端窗口/标签页标题渲染器（对应 `agy` 的 `/title` 命令与 `settings.json` 中的 `title` 配置块）。

---

## 机制与规划

* **输入协议**：与 `statusLine` 共用同一套实时 `stdin` JSON 状态快照（字段说明见 [../../docs/statusline-fields.md](../../docs/statusline-fields.md)）。
* **配置入口**（`~/.gemini/antigravity-cli/settings.json`）：
  ```json
  {
    "title": {
      "type": "command",
      "command": "~/.local/bin/agy-title",
      "enabled": true
    }
  }
  ```
  或直接在 `agy` 中运行 `/title ~/.local/bin/agy-title`（`/title on`、`/title off` 随时开关）。
* **后续实现计划**：
  1. 确定窗口标题要展示的信息（如目录名、Agent 运行态图标、`conversation_title`、`cycle_mode` 等）。
  2. 将本目录初始化为 Cargo Workspace 成员（在根目录 `Cargo.toml` 的 `members` 中取消注释 `"tools/title"`），与 `tools/statusline` 保持一致的零依赖 Rust 实现，编译产物安装至 `~/.local/bin/agy-title`。
