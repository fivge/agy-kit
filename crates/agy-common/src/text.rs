pub fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Calculate rendered terminal column width, ignoring ANSI CSI escape sequences.
pub fn visible_width(s: &str) -> usize {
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

/// Truncate UTF-8 text to fit within `max_cols` terminal columns, appending `…` if truncated.
pub fn truncate_to_width(s: &str, max_cols: usize) -> String {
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
pub fn char_display_width(c: char) -> usize {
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

    #[test]
    fn truncate_handles_cjk_width() {
        let s = "中文测试内容很长很长";
        let t = truncate_to_width(s, 7);
        assert!(visible_width(&t) <= 7);
        assert!(t.ends_with('…'));
    }

    #[test]
    fn visible_width_skips_ansi_sequences() {
        assert_eq!(visible_width("\x1b[1;32mhello\x1b[0m"), 5);
    }
}
