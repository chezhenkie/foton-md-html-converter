use regex::{Captures, Regex};
use std::sync::LazyLock;

static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([^`]+)`").unwrap());
static BOLD_ITALIC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*\*(.+?)\*\*\*").unwrap());
static BOLD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*(.+?)\*\*").unwrap());
static ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*(.+?)\*").unwrap());
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\(([^)]+)\)").unwrap());

pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

// Scriptable URL schemes are refused as links (the text stays as plain
// text). Browsers ignore leading whitespace/control characters and remove
// tabs and newlines inside a URL, and schemes are case-insensitive, so the
// check runs on the compacted, lowercased URL.
fn is_scriptable_url(url: &str) -> bool {
    let compact: String = url
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && !c.is_control())
        .collect();
    let lower = compact.to_ascii_lowercase();
    lower.starts_with("javascript:") || lower.starts_with("data:") || lower.starts_with("vbscript:")
}

fn decorate(text: &str) -> String {
    let text = BOLD_ITALIC_RE.replace_all(text, "<strong><em>$1</em></strong>");
    let text = BOLD_RE.replace_all(&text, "<strong>$1</strong>");
    let text = ITALIC_RE.replace_all(&text, "<em>$1</em>");
    LINK_RE
        .replace_all(&text, |caps: &Captures| {
            if is_scriptable_url(&caps[2]) {
                caps[1].to_string()
            } else {
                format!(r#"<a href="{}">{}</a>"#, &caps[2], &caps[1])
            }
        })
        .to_string()
}

pub fn inline(text: &str) -> String {
    let escaped = escape_html(text);
    let mut out = String::with_capacity(escaped.len());
    let mut last = 0;

    for caps in CODE_RE.captures_iter(&escaped) {
        let span = caps.get(0).unwrap();
        out.push_str(&decorate(&escaped[last..span.start()]));
        out.push_str("<code>");
        out.push_str(&caps[1]);
        out.push_str("</code>");
        last = span.end();
    }
    out.push_str(&decorate(&escaped[last..]));
    out
}

// Link starting at chars[open] == '[': returns (link text, index after it)
// for [text](url), [text][ref] and [text][] forms, else None.
fn link_span(chars: &[char], open: usize) -> Option<(usize, usize, usize)> {
    let close = (open + 1..chars.len()).find(|&k| chars[k] == ']')?;
    let after = close + 1;
    if chars.get(after) == Some(&'(') {
        let end = (after + 1..chars.len()).find(|&k| chars[k] == ')')?;
        Some((open + 1, close, end + 1))
    } else if chars.get(after) == Some(&'[') {
        let end = (after + 1..chars.len()).find(|&k| chars[k] == ']')?;
        Some((open + 1, close, end + 1))
    } else {
        None
    }
}

fn decode_entity(name: &str) -> Option<String> {
    let decoded = match name {
        "amp" => "&".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "quot" => "\"".to_string(),
        "apos" => "'".to_string(),
        "nbsp" => " ".to_string(),
        _ => {
            let code = if let Some(hex) = name.strip_prefix("#x").or(name.strip_prefix("#X")) {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                let dec = name.strip_prefix('#')?;
                dec.parse::<u32>().ok()?
            };
            char::from_u32(code)?.to_string()
        }
    };
    Some(decoded)
}

// Plain text of a Markdown inline span, for heading slugs: code span
// contents verbatim, link and image text only, emphasis markers and HTML
// tags dropped, character references decoded.
pub fn plain_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '`' => match (i + 1..chars.len()).find(|&k| chars[k] == '`') {
                Some(close) => {
                    out.extend(&chars[i + 1..close]);
                    i = close + 1;
                }
                None => {
                    out.push('`');
                    i += 1;
                }
            },
            '!' if chars.get(i + 1) == Some(&'[') => match link_span(&chars, i + 1) {
                Some((start, end, after)) => {
                    let inner: String = chars[start..end].iter().collect();
                    out.push_str(&plain_text(&inner));
                    i = after;
                }
                None => {
                    out.push('!');
                    i += 1;
                }
            },
            '[' => match link_span(&chars, i) {
                Some((start, end, after)) => {
                    let inner: String = chars[start..end].iter().collect();
                    out.push_str(&plain_text(&inner));
                    i = after;
                }
                None => {
                    out.push('[');
                    i += 1;
                }
            },
            '<' => match (i + 1..chars.len()).find(|&k| chars[k] == '>') {
                Some(close) => {
                    let inner: String = chars[i + 1..close].iter().collect();
                    let head = inner.trim_start_matches('/');
                    let autolink = inner.contains("://") || inner.contains('@');
                    let tag = !autolink
                        && head
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_ascii_alphabetic() || c == '!');
                    if tag {
                        i = close + 1;
                    } else {
                        out.push('<');
                        i += 1;
                    }
                }
                None => {
                    out.push('<');
                    i += 1;
                }
            },
            '&' => {
                let semi = (i + 1..chars.len()).take(11).find(|&k| chars[k] == ';');
                let decoded = semi.and_then(|end| {
                    let name: String = chars[i + 1..end].iter().collect();
                    if name.is_empty() {
                        None
                    } else {
                        decode_entity(&name)
                    }
                });
                match (semi, decoded) {
                    (Some(end), Some(text)) => {
                        out.push_str(&text);
                        i = end + 1;
                    }
                    _ => {
                        out.push('&');
                        i += 1;
                    }
                }
            }
            '\\' if i + 1 < chars.len() && !chars[i + 1].is_alphanumeric() => {
                out.push(chars[i + 1]);
                i += 2;
            }
            '*' => i += 1,
            ch => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_html_escapes_core_chars() {
        assert_eq!(
            escape_html("5 < 10 & 10 > 5 \"quoted\" 'x'"),
            "5 &lt; 10 &amp; 10 &gt; 5 &quot;quoted&quot; &#39;x&#39;"
        );
    }

    #[test]
    fn link_url_with_quote_cannot_break_href() {
        let out = inline("[x](a\"onmouseover=\"y)");
        assert!(
            !out.contains("\"onmouseover"),
            "attribute injection: {}",
            out
        );
        assert!(out.starts_with("<a href=\"a&quot;onmouseover=&quot;y\">x</a>"));
    }

    #[test]
    fn scriptable_link_schemes_render_as_plain_text() {
        for input in [
            "[x](javascript:alert(1))",
            "[x](JaVaScRiPt:alert)",
            "[x]( javascript:alert)",
            "[x](java\tscript:alert)",
            "[x](data:text/html;base64,PHNjcmlwdD4=)",
            "[x]( DATA:text/html,x)",
            "[x](vbscript:msgbox)",
        ] {
            let out = inline(input);
            assert!(!out.contains("<a "), "link kept for {input}: {out}");
            assert!(out.contains('x'), "link text lost for {input}: {out}");
        }
        assert_eq!(inline("[x](javascript:alert(1))"), "x)");
        assert_eq!(inline("[x](JaVaScRiPt:alert)"), "x");
        assert_eq!(
            inline("[x](https://example.com)"),
            r#"<a href="https://example.com">x</a>"#
        );
        assert_eq!(
            inline("[x](mailto:a@example.com)"),
            r#"<a href="mailto:a@example.com">x</a>"#
        );
        assert_eq!(inline("[x](#anchor)"), "<a href=\"#anchor\">x</a>");
        assert_eq!(inline("[x](other.html)"), r#"<a href="other.html">x</a>"#);
    }

    #[test]
    fn escape_html_leaves_plain_text_unchanged() {
        assert_eq!(escape_html("hello world"), "hello world");
    }

    #[test]
    fn inline_code() {
        assert_eq!(inline("use `code` here"), "use <code>code</code> here");
    }

    #[test]
    fn inline_bold() {
        assert_eq!(inline("this is **bold**"), "this is <strong>bold</strong>");
    }

    #[test]
    fn inline_italic() {
        assert_eq!(inline("this is *italic*"), "this is <em>italic</em>");
    }

    #[test]
    fn inline_bold_italic() {
        assert_eq!(
            inline("this is ***bold italic***"),
            "this is <strong><em>bold italic</em></strong>"
        );
    }

    #[test]
    fn inline_link() {
        assert_eq!(
            inline("[example](https://example.com)"),
            r#"<a href="https://example.com">example</a>"#
        );
    }

    #[test]
    fn inline_code_escapes_html_first() {
        assert_eq!(
            inline("`<div>foo & bar</div>`"),
            "<code>&lt;div&gt;foo &amp; bar&lt;/div&gt;</code>"
        );
    }

    #[test]
    fn inline_combined_formatting() {
        assert_eq!(
            inline("**bold** and *italic* and `code`"),
            "<strong>bold</strong> and <em>italic</em> and <code>code</code>"
        );
    }

    #[test]
    fn code_span_is_protected_from_later_transforms() {
        assert_eq!(
            inline("`**x** and [a](b)`"),
            "<code>**x** and [a](b)</code>"
        );
    }

    #[test]
    fn formatting_around_code_still_works() {
        assert_eq!(
            inline("**bold** `x` *em*"),
            "<strong>bold</strong> <code>x</code> <em>em</em>"
        );
    }

    #[test]
    fn plain_text_strips_markup_to_the_rendered_words() {
        assert_eq!(
            plain_text("Using `foo()` and **bar** [link](https://example.com) ![alt](i.png)"),
            "Using foo() and bar link alt"
        );
        assert_eq!(plain_text("a <em>b</em> &amp; *c*"), "a b & c");
        assert_eq!(plain_text("&#65;&#x42;"), "AB");
        assert_eq!(plain_text("[unclosed"), "[unclosed");
    }
}
