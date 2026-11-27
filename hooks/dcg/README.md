# dcg（Destructive Command Guard）Hook 接入指南

通过开源 Rust 安全工具 **[`Dicklesworthstone/destructive_command_guard`](https://github.com/Dicklesworthstone/destructive_command_guard) (`dcg`)**，为 `agy` 的 `run_command` 工具提供全局 `PreToolUse` 高危命令硬拦截。

---

## 为什么选 `dcg`

* **原生支持 `agy`**：自带 `dcg install --agy`，直接识别 `agy` 的 `toolCall.args.CommandLine` 嵌套结构，拦截时返回标准 `{"decision":"deny","reason":"..."}` JSON 协议。
* **极速零体感延迟**：Rust + SIMD 静态/AST 分析，安全命令放行 < 1 ms（无外部网络调用、无远端遥测）。
* **免维护规则包**：内置 50+ 模块化安全规则包，覆盖 Git（`reset --hard` / 强推）、文件系统（`rm -rf /` 或 `~`）、Docker、Kubernetes、数据库、云 CLI 及 heredoc/内联脚本分析。
* **安全核查要点**：MIT 开源、Release 带 SHA256 / Minisign / Sigstore 校验；历史超时绕过漏洞 `CVE-2026-77474` 已在 `v0.6.6` 修复（实测使用 `v0.17.2+`）。

---

## 安装与接入

### 1. 安装二进制（不自动改动其他 CLI 配置）

```bash
# 先下载脚本审阅后再执行（或直接查看最新 Release 包）
curl -fsSL "https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/install.sh" -o /tmp/dcg-install.sh
bash /tmp/dcg-install.sh --verify
```

确认版本（应 `>= 0.6.6`）：

```bash
dcg --version
```

### 2. 为 `agy` 注册全局 Hook

```bash
dcg install --agy
```

该命令会在 `~/.gemini/config/hooks.json` 中写入 `PreToolUse` 钩子（参考模板见 [hooks.example.json](./hooks.example.json)）。

### 3. 重启 `agy` 并确认加载

退出并重新进入 `agy`（或使用 `agy -c` 续接当前会话），输入：

```text
/hooks
```

确认列表中已加载 `PreToolUse` → `run_command` → `~/.local/bin/dcg`。

---

## 本地冒烟测试

```bash
# 1. 安全命令：退出码 0，正常放行
printf '%s' '{"toolCall":{"id":"t1","name":"run_command","args":{"CommandLine":"git status"}},"stepIdx":1,"hookEventName":"PreToolUse","cwd":"/tmp"}' | dcg

# 2. 高危命令：stdout 返回 {"decision":"deny","reason":"BLOCKED by dcg ..."}
printf '%s' '{"toolCall":{"id":"t2","name":"run_command","args":{"CommandLine":"git reset --hard HEAD"}},"stepIdx":2,"hookEventName":"PreToolUse","cwd":"/tmp"}' | dcg
```

---

## 常用运维操作

| 场景 | 命令 |
| :--- | :--- |
| 临时单次放行某条被拦命令 | 按拦截提示中的验证码执行：`dcg allow-once <6位码>` |
| 查看某条命令为什么被拦截 | `dcg explain -- "<命令>"` |
| 将某条规则加入个人白名单 | `dcg allowlist add <pack:rule> --user` |
| 检查本地集成健康状态 | `dcg doctor` |

---

## 边界说明

`dcg` 专注拦截 **`run_command`（Shell 命令）**，不覆盖 `write_file` / `edit_file` 等文件工具。全局规则/系统配置文件的修改约束目前由提示词软规则把关；后续如有需要，可扩展基于 `PreToolUse` 的文件写入护栏或轻量 AI 决策模型（如 `gemini-decision-1`）。
