# Antigravity CLI (`agy`) StatusLine `stdin` JSON 字段参考与实测快照

- **验证 CLI 版本**：`agy 1.5.18`
- **官方文档参考**：`https://antigravity.google/docs/cli/statusline.md` & `settings.md`
- **说明**：以下快照与字段说明基于本地实测抓取结果整理，个人邮箱、用户名、路径与会话 UUID 均已脱敏。

---

## 一、官方字段表 × 实测对照

> 图例：`✅ 实测存在` ｜ `⚪ 默认快照省略/按条件出现`

### 1. 模型与思考深度

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `model` | object \| null | ✅ 存在 | 当前选中模型信息；未选择模型前为 `null` |
| `model.id` | string | `"Gemini 4 Neon (High)"` | 模型标识 |
| `model.display_name` | string | `"Gemini 4 Neon (High)"` | 界面展示名称 |
| `model.effort` | string | `"high"` | 思考强度（`low` ~ `max`），仅多档位模型存在 |

### 2. 上下文窗口（Context Window）

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `context_window.context_window_size` | int | `1048576` (1M) | 模型总上下文窗口大小（未知时为 `0`） |
| `context_window.used_percentage` | float | `9.354209899902344` | 当前上下文已用百分比，精确等于 `total_input_tokens / context_window_size * 100` |
| `context_window.remaining_percentage` | float | `90.64579010009766` | 当前上下文剩余百分比（`100 - used_percentage`） |
| `context_window.total_input_tokens` | int | `98086` | **当前上下文实际已占用的 token 数**（非多轮累加值，会随校准微调，直接决定 `used_percentage`） |
| `context_window.total_output_tokens` | int | `25634` | 本会话模型**累计输出**的 token 总数（每轮累加 `current_usage.output_tokens`，**不计入** `used_percentage`） |
| `context_window.current_usage` | object \| null | ✅ 存在 | 最近一次请求明细（首次模型响应前为 `null`） |
| `context_window.current_usage.input_tokens` | int | `2362` | 本轮新输入 tokens |
| `context_window.current_usage.output_tokens` | int | `944` | 本轮输出 tokens |
| `context_window.current_usage.cache_read_input_tokens` | int | `90101` | 本轮命中的缓存输入 tokens |
| `context_window.current_usage.cache_creation_input_tokens` | int | `0` | 本轮新建缓存 tokens |
| `exceeds_200k_tokens` | bool \| null | `false` | 会话上下文是否超过 200,000 tokens（首轮响应前为 `null`） |

### 3. 配额与花费（Quota & Cost）

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `quota` | object | ✅ 存在（4 个桶） | 按配额桶 ID 映射的配额状态（如 `gemini-5h`、`gemini-weekly`、`3p-5h`、`3p-weekly`） |
| `quota.<bucket>.remaining_fraction` | float | `0.8910012` (`gemini-5h`)<br>`0.97275025` (`gemini-weekly`)<br>`1` (`3p-5h` / `3p-weekly`) | 剩余配额比例（`0.0` ~ `1.0`）；部分桶可能返回 `remaining_amount` |
| `quota.<bucket>.reset_time` | string | `"2026-11-27T07:53:40Z"` (UTC) | 配额重置时间戳（未激活桶为 `"1970-01-01T00:00:00Z"`） |
| `quota.<bucket>.reset_in_seconds` | int | `3458` (`gemini-5h`)<br>`590258` (`gemini-weekly`) | 距离下次配额重置的剩余秒数（未激活桶为 `0`） |
| `quota.<bucket>.disabled` | bool | ⚪ 未出现 | 可选字段，表示该配额桶已禁用 |
| `cost` | object | ⚪ 未出现 | 估算美元花费（`total_usd` / `subagent_usd` / `estimated`）；无费用上报时省略（订阅制账号下通常不返回） |

### 4. Agent 运行状态与交互模式

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `agent_state` | string | `"working"` | 当前运行态：`idle` / `working` / `tool_use` / `reviewing` / `authenticating` / `initializing` / `error` |
| `cycle_mode` | string | `"auto"` | `Shift+Tab` 切换的执行模式：`accept-edits` / `auto` / `plan`；**处于 `default` 模式时该字段省略** |
| `sandbox.enabled` | bool | `false` | 终端沙箱是否开启 |
| `vim` | object | ⚪ 未出现 | 仅开启 Vim 编辑模式时出现：`{ "mode": "NORMAL"\|"INSERT"\|"VISUAL"\|"VISUAL LINE" }` |
| `tool_confirmation_pending` | bool | ⚪ 未出现 | 仅弹出工具权限确认框时为 `true`，其余时候省略 |
| `pending_input_count` | int | ⚪ 未出现 | 排队等待发送的用户消息数（为 `0` 时省略） |

### 5. 并发子代理、后台任务与产物

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `subagents` | array | ✅ 实测触发：<br>`[{"name":"research", "model":"Gemini 3.5 Flash Lite", "role":"<task prompt>", "status":"running"\|"completed"}]` | 子代理列表：**已完成的子代理（`completed`）仍会保留在数组中**，统计运行中数量需过滤 `status == "running"`；`role` 字段内容为任务提示词（可能较长） |
| `task_count` | int | ✅ 实测触发：`1`（结束后省略） | 当前**正在运行**的后台异步任务数（含后台命令、定时任务等；归 `0` 时省略） |
| `artifact_count` | int | ✅ 实测触发：`1` | 当前会话累计生成的 Artifact 数量（为 `0` 时省略，生成后持续保留计数） |

### 6. 工作区、版本控制与会话元信息

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `cwd` | string | `"/home/user/workspace"` | 启动 CLI 时的工作目录 |
| `workspace.current_dir` | string | `"/home/user/workspace"` | 当前工作区目录 |
| `workspace.project_dir` | string | `"/home/user/workspace"` | 当前项目根目录 |
| `vcs` | object | ⚪ 仅在仓库目录出现 | 仅含 `type`（`"git"` / `"jj"` / `"hg"`），**不包含分支名和脏状态**；非仓库目录省略 |
| `conversation_id` | string | `"12345678-abcd-ef01-2345-6789abcdef01"` | 当前会话 UUID（首轮开始前为空） |
| `session_id` | string | `"12345678-abcd-ef01-2345-6789abcdef01"` | 与 `conversation_id` 相同（兼容字段） |
| `conversation_title` | string | ⚪ 未出现 | 会话标题（未生成或未命名时省略） |
| `transcript_path` | string | `"/home/user/.gemini/antigravity/brain/<uuid>/.system_generated/logs/transcript.jsonl"` | 会话记录文件路径 |

### 7. 账号与终端环境

| 字段路径 | 类型 | 实测示例 / 状态 | 含义与变化规律 |
| :--- | :--- | :--- | :--- |
| `plan_tier` | string | `"Google AI Pro"` | 当前登录账号订阅档位（可选） |
| `email` | string | `"user@example.com"` | 登录账号邮箱 |
| `agent` | object | ⚪ 未出现 | 自定义 Agent 时含 `name`（默认 Agent 省略） |
| `version` | string | `"1.5.18"` | `agy` CLI 版本号 |
| `product` | string | `"antigravity"` | 产品名称 |
| `terminal_width` | int | `113` | 当前终端实时列宽（用于左右对齐与宽字符截断） |

---

## 二、实测关键注意事项

1. **配额桶结构**：订阅账号会返回 4 个配额桶：`gemini-5h`、`gemini-weekly`、`3p-5h`、`3p-weekly`；未激活的桶 `remaining_fraction: 1`、`reset_in_seconds: 0`、`reset_time: "1970-01-01T00:00:00Z"`。
2. **上下文计算**：`total_input_tokens` 即当前上下文实际占用量，精确满足 `used_percentage == total_input_tokens / context_window_size * 100`；`total_output_tokens` 是本会话累计输出总量，不计入占用率。
3. **`cycle_mode` 默认模式**：`Shift+Tab` 循环顺序为 `default -> accept-edits -> auto -> plan -> default`，处于 `default` 模式时 `cycle_mode` 字段会直接省略。
4. **`subagents` 留存特性**：已完成的子代理仍留在 `subagents` 数组中（`status: "completed"`），展示活跃子代理时必须按 `status == "running"` 过滤。
5. **`vcs` 不含分支名**：`vcs` 只提供 `{ "type": "git" | "jj" | "hg" }`，如需分支名或脏状态需自行读取 VCS。

---

## 三、脱敏后的实测 JSON 快照

```json
{
  "agent_state": "working",
  "context_window": {
    "context_window_size": 1048576,
    "current_usage": {
      "cache_creation_input_tokens": 0,
      "cache_read_input_tokens": 90101,
      "input_tokens": 2362,
      "output_tokens": 944
    },
    "remaining_percentage": 90.64579010009766,
    "total_input_tokens": 98086,
    "total_output_tokens": 25634,
    "used_percentage": 9.354209899902344
  },
  "conversation_id": "12345678-abcd-ef01-2345-6789abcdef01",
  "cwd": "/home/user/workspace",
  "cycle_mode": "auto",
  "email": "user@example.com",
  "exceeds_200k_tokens": false,
  "model": {
    "display_name": "Gemini 4 Neon (High)",
    "effort": "high",
    "id": "Gemini 4 Neon (High)"
  },
  "plan_tier": "Google AI Pro",
  "product": "antigravity",
  "quota": {
    "3p-5h": {
      "remaining_fraction": 1,
      "reset_in_seconds": 0,
      "reset_time": "1970-01-01T00:00:00Z"
    },
    "3p-weekly": {
      "remaining_fraction": 1,
      "reset_in_seconds": 0,
      "reset_time": "1970-01-01T00:00:00Z"
    },
    "gemini-5h": {
      "remaining_fraction": 0.8910012,
      "reset_in_seconds": 3458,
      "reset_time": "2026-11-27T07:53:40Z"
    },
    "gemini-weekly": {
      "remaining_fraction": 0.97275025,
      "reset_in_seconds": 590258,
      "reset_time": "2026-12-04T02:53:40Z"
    }
  },
  "sandbox": {
    "enabled": false
  },
  "session_id": "12345678-abcd-ef01-2345-6789abcdef01",
  "terminal_width": 113,
  "transcript_path": "/home/user/.gemini/antigravity/brain/12345678-abcd-ef01-2345-6789abcdef01/.system_generated/logs/transcript.jsonl",
  "version": "1.5.18",
  "workspace": {
    "current_dir": "/home/user/workspace",
    "project_dir": "/home/user/workspace"
  }
}
```

---

## 四、`statusLine` 配置项与运行约束

位于 `~/.gemini/antigravity-cli/settings.json`：

| 配置项 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `command` | string | — | 通过 `sh -c` 执行的命令，开头 `~` 自动展开为家目录 |
| `type` | string | `"command"` | 可选，目前仅支持 `"command"` |
| `enabled` | bool | `true` | `false` 时停用自定义脚本并回退默认状态栏（保留 `command`） |
| `padding` | int | `0` | 状态栏上方空行数 |
| `stack_with_default` | bool | `false` | `false` 完全替换默认状态栏；`true` 叠加显示在默认状态栏下方 |

**运行限制**：
- 刷新频率上限：每 **300ms** 最多执行一次
- 单次执行超时：**5 秒**
- 连续失败 **30 次** 自动禁用（`/statusline enable` 可重新启用）
- 支持**多行输出**和 **ANSI 颜色转义码**
