mod json;

use json::JsonValue;
use std::collections::BTreeMap;
use std::io::{self, Read};

// ANSI colors tuned for high readability on light terminal themes (colorScheme = "light").
const RESET: &str = "\x1b[0m";
const DIM_SEP: &str = "\x1b[38;5;244m";
const MUTED: &str = "\x1b[38;5;246m";
const TEXT_DARK: &str = "\x1b[38;5;238m";
const GREEN: &str = "\x1b[38;5;28m";
const GREEN_BOLD: &str = "\x1b[1;38;5;28m";
const AMBER: &str = "\x1b[38;5;166m";
const RED_BOLD: &str = "\x1b[1;38;5;160m";
const QUOTA_COLOR: &str = "\x1b[38;5;24m";
const MODEL_COLOR: &str = "\x1b[1;38;5;25m";
const CYAN_BOLD: &str = "\x1b[1;38;5;30m";
const PURPLE_BOLD: &str = "\x1b[1;38;5;91m";
const COUNT_BOLD: &str = "\x1b[1;38;5;24m";
const SUBAGENT_NAME: &str = "\x1b[1;38;5;25m";
const SUBAGENT_MODEL: &str = "\x1b[38;5;30m";

// Thresholds for context_window.total_input_tokens
const WARN_TOKENS: u64 = 200_000;
const DANGER_TOKENS: u64 = 400_000;

// Small horizontal margin to prevent accidental right-edge wrapping inside TUI borders.
const SAFE_HORIZONTAL_MARGIN: usize = 2;
const DEFAULT_TERMINAL_WIDTH: usize = 100;

#[derive(Debug, Default)]
struct Payload {
    model_name: String,
    total_input_tokens: u64,
    quota: BTreeMap<String, QuotaBucket>,
    artifact_count: u64,
    task_count: u64,
    subagents: Vec<SubagentInfo>,
    cycle_mode: Option<String>,
    terminal_width: Option<usize>,
}

#[derive(Debug, Default)]
struct QuotaBucket {
    remaining_fraction: Option<f64>,
    disabled: bool,
}

#[derive(Debug, Default)]
struct SubagentInfo {
    name: String,
    model: String,
    role: String,
    status: String,
}

impl Payload {
    fn from_json(root: &JsonValue) -> Self {
        let mut p = Self::default();

        if let Some(model) = root.get("model") {
            let display = model
                .get("display_name")
                .and_then(JsonValue::as_str)
                .unwrap_or("");
            let id = model.get("id").and_then(JsonValue::as_str).unwrap_or("");
            p.model_name = if !display.is_empty() {
                display.to_string()
            } else {
                id.to_string()
            };
        }

        if let Some(cw) = root.get("context_window") {
            p.total_input_tokens = cw
                .get("total_input_tokens")
                .and_then(JsonValue::as_u64)
                .unwrap_or(0);
        }

        if let Some(quota_obj) = root.get("quota").and_then(JsonValue::as_object) {
            for (k, v) in quota_obj {
                let bucket = QuotaBucket {
                    remaining_fraction: v.get("remaining_fraction").and_then(JsonValue::as_f64),
                    disabled: v
                        .get("disabled")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(false),
                };
                p.quota.insert(k.clone(), bucket);
            }
        }

        p.artifact_count = root
            .get("artifact_count")
            .and_then(JsonValue::as_u64)
            .unwrap_or(0);
        p.task_count = root
            .get("task_count")
            .and_then(JsonValue::as_u64)
            .unwrap_or(0);

        if let Some(arr) = root.get("subagents").and_then(JsonValue::as_array) {
            for item in arr {
                p.subagents.push(SubagentInfo {
                    name: item
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string(),
                    model: item
                        .get("model")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string(),
                    role: item
                        .get("role")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string(),
                    status: item
                        .get("status")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }

        p.cycle_mode = root
            .get("cycle_mode")
            .and_then(JsonValue::as_str)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        p.terminal_width = root
            .get("terminal_width")
            .and_then(JsonValue::as_u64)
            .map(|n| n as usize);

        p
    }
}

fn main() {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        return;
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }

    let root = match json::parse(trimmed) {
        Ok(v) => v,
        Err(_) => return,
    };

    let payload = Payload::from_json(&root);
    let output = render_statusline(&payload);
    if !output.is_empty() {
        println!("{output}");
    }
}

fn render_statusline(payload: &Payload) -> String {
    let effective_width = payload
        .terminal_width
        .unwrap_or(DEFAULT_TERMINAL_WIDTH)
        .saturating_sub(SAFE_HORIZONTAL_MARGIN)
        .max(20);

    let running_subagents: Vec<&SubagentInfo> = payload
        .subagents
        .iter()
        .filter(|s| s.status.eq_ignore_ascii_case("running"))
        .collect();

    let mut lines: Vec<String> = Vec::new();

    // Line 1: [context tokens | quota]  <--->  [model.display_name]
    let line1 = render_line1(payload, effective_width);
    if !line1.is_empty() {
        lines.push(line1);
    }

    // Line 2: [Artifact / Tasks / Subagents overview]  <--->  [cycle_mode]
    if let Some(line2) = render_line2(payload, running_subagents.len(), effective_width) {
        lines.push(line2);
    }

    // Line 3+: Running subagents details (Style 3A, unlimited count)
    for sub_line in render_subagent_lines(&running_subagents, effective_width) {
        lines.push(sub_line);
    }

    // Line 4 (Reserved): Swarm dedicated status line once an official swarm field is available
    if let Some(swarm_line) = render_swarm_line(payload, effective_width) {
        lines.push(swarm_line);
    }

    lines.join("\n")
}

fn render_line1(payload: &Payload, width: usize) -> String {
    let mut left_parts: Vec<String> = Vec::new();

    // 1. Context tokens (integer K / 1M, colored by 200K / 400K thresholds, no prefix)
    let tokens = payload.total_input_tokens;
    let k = (tokens + 500) / 1000;
    let ctx_color = if tokens >= DANGER_TOKENS {
        RED_BOLD
    } else if tokens >= WARN_TOKENS {
        AMBER
    } else {
        GREEN
    };
    left_parts.push(format!("{ctx_color}{k}K/1M{RESET}"));

    // 2. Quota: gemini-5h & gemini-weekly (compact, fixed color)
    let mut q_parts: Vec<String> = Vec::new();
    if let Some(pct) = quota_pct(&payload.quota, "gemini-5h") {
        q_parts.push(format!("5h: {pct}%"));
    }
    if let Some(pct) = quota_pct(&payload.quota, "gemini-weekly") {
        q_parts.push(format!("7d: {pct}%"));
    }
    if !q_parts.is_empty() {
        left_parts.push(format!("{QUOTA_COLOR}{}{RESET}", q_parts.join(" · ")));
    }

    let left = left_parts.join(&format!(" {DIM_SEP}│{RESET} "));

    // Right: model.display_name
    let right = if payload.model_name.is_empty() {
        String::new()
    } else {
        format!("{MODEL_COLOR}{}{RESET}", payload.model_name)
    };

    align_left_right(&left, &right, width)
}

fn quota_pct(map: &BTreeMap<String, QuotaBucket>, key: &str) -> Option<i64> {
    let bucket = map.get(key)?;
    if bucket.disabled {
        return None;
    }
    let frac = bucket.remaining_fraction?;
    let pct = (frac.clamp(0.0, 1.0) * 100.0).round() as i64;
    Some(pct)
}

fn render_line2(payload: &Payload, running_subagents: usize, width: usize) -> Option<String> {
    let mut left_parts: Vec<String> = Vec::new();

    if payload.artifact_count > 0 {
        left_parts.push(format!(
            "{TEXT_DARK}Artifact: {COUNT_BOLD}{}{RESET}{MUTED}(Ctrl+R){RESET}",
            payload.artifact_count
        ));
    }

    if payload.task_count > 0 {
        left_parts.push(format!(
            "{TEXT_DARK}Tasks: {COUNT_BOLD}{}{RESET}{MUTED}(/tasks){RESET}",
            payload.task_count
        ));
    }

    if running_subagents > 0 {
        left_parts.push(format!(
            "{TEXT_DARK}Subagents: {COUNT_BOLD}{running_subagents}{RESET}{MUTED}(/agents){RESET}"
        ));
    }

    let left = left_parts.join(&format!(" {DIM_SEP}·{RESET} "));

    // Right: cycle_mode (omitted in default mode -> render nothing)
    let right = match payload.cycle_mode.as_deref() {
        Some(mode) if !mode.is_empty() => {
            let color = match mode {
                "auto" => CYAN_BOLD,
                "accept-edits" => GREEN_BOLD,
                "plan" => PURPLE_BOLD,
                _ => TEXT_DARK,
            };
            format!("{color}{mode}{RESET}")
        }
        _ => String::new(),
    };

    if left.is_empty() && right.is_empty() {
        return None;
    }

    Some(align_left_right(&left, &right, width))
}

fn render_subagent_lines(running: &[&SubagentInfo], width: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(running.len());

    for sub in running {
        let name = if sub.name.is_empty() {
            "subagent"
        } else {
            sub.name.as_str()
        };
        let status = if sub.status.is_empty() {
            "running"
        } else {
            sub.status.as_str()
        };

        let mut line = format!(
            "  {DIM_SEP}↳{RESET} {GREEN}[{status}]{RESET} {SUBAGENT_NAME}{name}{RESET}"
        );

        if !sub.model.is_empty() {
            line.push_str(&format!(
                " {DIM_SEP}│{RESET} {SUBAGENT_MODEL}{}{RESET}",
                sub.model
            ));
        }

        let role_clean = normalize_whitespace(&sub.role);
        if !role_clean.is_empty() {
            let sep = format!(" {DIM_SEP}│{RESET} ");
            let prefix_w = visible_width(&line) + visible_width(&sep);
            if width > prefix_w + 4 {
                let avail = width - prefix_w;
                let truncated = truncate_to_width(&role_clean, avail);
                line.push_str(&sep);
                line.push_str(&format!("{TEXT_DARK}{truncated}{RESET}"));
            }
        }

        out.push(line);
    }

    out
}

/// Reserved extension point for Line 4 (Swarm).
/// Currently agy's statusLine JSON has no dedicated `swarm` field; once verified, render here.
fn render_swarm_line(_payload: &Payload, _width: usize) -> Option<String> {
    None
}

fn align_left_right(left: &str, right: &str, width: usize) -> String {
    if right.is_empty() {
        return left.to_string();
    }
    let right_w = visible_width(right);
    if left.is_empty() {
        let pad = width.saturating_sub(right_w);
        return format!("{}{right}", " ".repeat(pad));
    }
    let left_w = visible_width(left);
    let gap = width.saturating_sub(left_w + right_w).max(2);
    format!("{left}{}{right}", " ".repeat(gap))
}

fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Calculate rendered terminal column width, ignoring ANSI CSI escape sequences.
fn visible_width(s: &str) -> usize {
    let mut width = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for seq_c in chars.by_ref() {
                if ('@'..='~').contains(&seq_c) {
                    break;
                }
            }
            continue;
        }
        width += char_display_width(c);
    }
    width
}

fn truncate_to_width(s: &str, max_cols: usize) -> String {
    if visible_width(s) <= max_cols {
        return s.to_string();
    }
    if max_cols == 0 {
        return String::new();
    }
    if max_cols == 1 {
        return "…".to_string();
    }

    let limit = max_cols - 1;
    let mut acc = String::new();
    let mut used = 0;
    for c in s.chars() {
        let w = char_display_width(c);
        if used + w > limit {
            break;
        }
        acc.push(c);
        used += w;
    }
    acc.push('…');
    acc
}

/// Approximate East Asian / emoji display column width without external crates.
fn char_display_width(c: char) -> usize {
    let cp = c as u32;
    if cp < 0x20 || cp == 0x7F {
        return 0;
    }
    if (0x0300..=0x036F).contains(&cp)
        || (0x1AB0..=0x1AFF).contains(&cp)
        || (0x1DC0..=0x1DFF).contains(&cp)
        || (0x20D0..=0x20FF).contains(&cp)
        || (0xFE00..=0xFE0F).contains(&cp)
        || (0xFE20..=0xFE2F).contains(&cp)
    {
        return 0;
    }
    if (0x1100..=0x115F).contains(&cp)
        || (0x2E80..=0xA4CF).contains(&cp)
        || (0xAC00..=0xD7A3).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xFE10..=0xFE19).contains(&cp)
        || (0xFE30..=0xFE6F).contains(&cp)
        || (0xFF00..=0xFF60).contains(&cp)
        || (0xFFE0..=0xFFE6).contains(&cp)
        || (0x1F300..=0x1FAFF).contains(&cp)
        || (0x20000..=0x3FFFD).contains(&cp)
    {
        return 2;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' && chars.peek() == Some(&'[') {
                chars.next();
                for seq_c in chars.by_ref() {
                    if ('@'..='~').contains(&seq_c) {
                        break;
                    }
                }
                continue;
            }
            out.push(c);
        }
        out
    }

    #[test]
    fn default_mode_no_extras_collapses_to_one_line() {
        let raw = r#"{
            "context_window": { "total_input_tokens": 98086 },
            "quota": {
                "gemini-5h": { "remaining_fraction": 0.891 },
                "gemini-weekly": { "remaining_fraction": 0.9727 }
            },
            "model": { "display_name": "Gemini 4 Neon (High)" },
            "terminal_width": 100
        }"#;
        let payload = Payload::from_json(&json::parse(raw).unwrap());
        let rendered = render_statusline(&payload);
        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), 1);
        let plain = strip_ansi(lines[0]);
        assert!(plain.starts_with("98K/1M │ 5h: 89% · 7d: 97%"));
        assert!(plain.ends_with("Gemini 4 Neon (High)"));
        assert!(rendered.contains(GREEN));
    }

    #[test]
    fn context_color_thresholds_work() {
        let make = |tokens: u64| {
            let p = Payload {
                total_input_tokens: tokens,
                ..Default::default()
            };
            render_statusline(&p)
        };
        assert!(make(199_999).contains(GREEN));
        assert!(make(200_000).contains(AMBER));
        assert!(make(399_999).contains(AMBER));
        assert!(make(400_000).contains(RED_BOLD));
    }

    #[test]
    fn full_multi_line_with_running_and_completed_subagents() {
        let raw = r#"{
            "context_window": { "total_input_tokens": 235400 },
            "quota": {
                "gemini-5h": { "remaining_fraction": 0.89 },
                "gemini-weekly": { "remaining_fraction": 0.97 }
            },
            "model": { "display_name": "Gemini 4 Neon (High)" },
            "artifact_count": 3,
            "task_count": 5,
            "cycle_mode": "plan",
            "subagents": [
                { "name": "research", "model": "Gemini 3.5 Flash Lite", "role": "Inspect docs\nand summarize", "status": "running" },
                { "name": "old-worker", "model": "Gemini 3.5 Flash Lite", "role": "Already done", "status": "completed" },
                { "name": "self", "model": "Gemini 4 Neon (High)", "role": "Write Rust code and run tests", "status": "running" }
            ],
            "terminal_width": 113
        }"#;
        let payload = Payload::from_json(&json::parse(raw).unwrap());
        let rendered = render_statusline(&payload);
        let lines: Vec<String> = rendered.lines().map(strip_ansi).collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].starts_with("235K/1M │ 5h: 89% · 7d: 97%"));
        assert!(lines[0].ends_with("Gemini 4 Neon (High)"));
        assert!(lines[1].starts_with("Artifact: 3(Ctrl+R) · Tasks: 5(/tasks) · Subagents: 2(/agents)"));
        assert!(lines[1].ends_with("plan"));
        assert!(lines[2].contains("[running] research │ Gemini 3.5 Flash Lite │ Inspect docs and summarize"));
        assert!(lines[3].contains("[running] self │ Gemini 4 Neon (High) │ Write Rust code and run tests"));
    }

    #[test]
    fn truncate_handles_cjk_width() {
        let s = "中文测试内容很长很长";
        let t = truncate_to_width(s, 7);
        assert!(visible_width(&t) <= 7);
        assert!(t.ends_with('…'));
    }
}
