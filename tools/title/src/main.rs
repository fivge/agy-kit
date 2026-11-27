use agy_common::json::{self, JsonValue};
use agy_common::text::{normalize_whitespace, truncate_to_width};
use std::env;
use std::io::{self, Read};

// Status emojis (plain text, no ANSI escapes in terminal window titles)
const ICON_IDLE: &str = "✨";
const ICON_WORKING: &str = "🌀";
const ICON_WAITING_CONFIRM: &str = "🔔";
const ICON_INIT: &str = "⏳";
const ICON_ERROR: &str = "❌";

// Keep conversation_title compact enough for Windows Terminal tab widths
const MAX_TITLE_COLS: usize = 24;

#[derive(Debug, Default)]
struct TitlePayload {
    agent_state: String,
    tool_confirmation_pending: bool,
    dir: String,
    conversation_title: String,
}

impl TitlePayload {
    fn from_json(root: &JsonValue) -> Self {
        let agent_state = root
            .get("agent_state")
            .and_then(JsonValue::as_str)
            .unwrap_or("idle")
            .to_string();

        let tool_confirmation_pending = root
            .get("tool_confirmation_pending")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);

        let ws_dir = root
            .get("workspace")
            .and_then(|w| w.get("current_dir"))
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        let cwd = root.get("cwd").and_then(JsonValue::as_str).unwrap_or("");
        let dir = if !ws_dir.is_empty() { ws_dir } else { cwd }.to_string();

        let conversation_title = root
            .get("conversation_title")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_string();

        Self {
            agent_state,
            tool_confirmation_pending,
            dir,
            conversation_title,
        }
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

    let payload = TitlePayload::from_json(&root);
    let home = env::var("HOME").ok();
    let title = render_title(&payload, home.as_deref());
    if !title.is_empty() {
        println!("{title}");
    }
}

fn render_title(payload: &TitlePayload, home_dir: Option<&str>) -> String {
    let icon = status_icon(payload);
    let dir_label = format_dir_label(&payload.dir, home_dir);
    let conv_clean = normalize_whitespace(&payload.conversation_title);
    let conv_short = if conv_clean.is_empty() {
        String::new()
    } else {
        truncate_to_width(&conv_clean, MAX_TITLE_COLS)
    };

    match (dir_label.is_empty(), conv_short.is_empty()) {
        (false, false) => format!("{icon} {dir_label} · {conv_short}"),
        (false, true) => format!("{icon} {dir_label}"),
        (true, false) => format!("{icon} {conv_short}"),
        (true, true) => format!("{icon} agy"),
    }
}

fn status_icon(payload: &TitlePayload) -> &'static str {
    if payload.tool_confirmation_pending {
        return ICON_WAITING_CONFIRM;
    }
    match payload.agent_state.as_str() {
        "working" | "tool_use" | "reviewing" => ICON_WORKING,
        "authenticating" | "initializing" => ICON_INIT,
        "error" => ICON_ERROR,
        _ => ICON_IDLE,
    }
}

fn format_dir_label(path: &str, home_dir: Option<&str>) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let normalized = trimmed.trim_end_matches(['/', '\\']);
    if normalized.is_empty() {
        return "/".to_string();
    }

    if let Some(home) = home_dir {
        let home_norm = home.trim_end_matches(['/', '\\']);
        if !home_norm.is_empty() && normalized == home_norm {
            return "~".to_string();
        }
    }

    normalized
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(normalized)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_idle_with_dir_and_conversation_title() {
        let raw = r#"{
            "agent_state": "idle",
            "workspace": { "current_dir": "/home/user/dev/cli/agy-kit" },
            "conversation_title": "实现 agy-title 终端标题"
        }"#;
        let p = TitlePayload::from_json(&json::parse(raw).unwrap());
        assert_eq!(
            render_title(&p, Some("/home/user")),
            "✨ agy-kit · 实现 agy-title 终端标题"
        );
    }

    #[test]
    fn confirmation_pending_overrides_working_state() {
        let raw = r#"{
            "agent_state": "working",
            "tool_confirmation_pending": true,
            "cwd": "/home/user/dev/web-app"
        }"#;
        let p = TitlePayload::from_json(&json::parse(raw).unwrap());
        assert_eq!(render_title(&p, Some("/home/user")), "🔔 web-app");
    }

    #[test]
    fn maps_all_agent_states_and_home_dir() {
        let check = |state: &str, expected_icon: &str| {
            let p = TitlePayload {
                agent_state: state.to_string(),
                dir: "/home/user/".to_string(),
                ..Default::default()
            };
            assert_eq!(
                render_title(&p, Some("/home/user")),
                format!("{expected_icon} ~")
            );
        };
        check("idle", "✨");
        check("working", "🌀");
        check("tool_use", "🌀");
        check("reviewing", "🌀");
        check("authenticating", "⏳");
        check("initializing", "⏳");
        check("error", "❌");
    }

    #[test]
    fn truncates_long_conversation_title_cleanly() {
        let p = TitlePayload {
            agent_state: "working".to_string(),
            dir: "/home/user/dev/agy-kit".to_string(),
            conversation_title: "这是一个非常非常长的会话标题用来验证截断效果\n第二行".to_string(),
            ..Default::default()
        };
        let rendered = render_title(&p, Some("/home/user"));
        assert!(rendered.starts_with("🌀 agy-kit · "));
        assert!(rendered.ends_with('…'));
        assert!(!rendered.contains('\n'));
    }
}
