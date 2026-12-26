use regex::{Captures, Regex};
use std::fmt::Write as _;
use std::sync::LazyLock;

static BOLD_ITALIC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*\*(.+?)\*\*\*").unwrap());
static BOLD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*(.+?)\*\*").unwrap());
static ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*(.+?)\*").unwrap());
static STRIKE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"~~(.+?)~~").unwrap());
static STRIKE_SINGLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"~([^~\s](?:[^~]*?[^~\s])?)~").unwrap());
static IMAGE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"!\[([^\]]*)\]\(((?:[^()\s]|\([^()]*\))+)(?:\s+(?:&quot;(.*?)&quot;|&#39;(.*?)&#39;))?\)"#,
    )
    .unwrap()
});
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"\[([^\]]+)\]\(((?:[^()\s]|\([^()]*\))+)(?:\s+(?:&quot;(.*?)&quot;|&#39;(.*?)&#39;))?\)"#,
    )
    .unwrap()
});
static ANGLE_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&lt;((?:https?|ftp)://[^\s]+?)&gt;").unwrap());
static ANGLE_EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"&lt;([A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,})&gt;").unwrap()
});

fn push_escaped(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\'' => out.push_str("&#39;"),
        _ => out.push(ch),
    }
}

pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        push_escaped(&mut out, ch);
    }
    out
}

// Escaped plain text for inline content: character references are decoded the
// way a browser decodes them for display, then the result is escaped. Runs on
// masked text (code spans and backslash-escaped characters already replaced by
// placeholder characters), so those stay literal.
fn escape_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            let semi = (i + 1..chars.len()).take(32).find(|&k| chars[k] == ';');
            let decoded = semi.and_then(|end| {
                let name: String = chars[i + 1..end].iter().collect();
                if name.is_empty() {
                    None
                } else {
                    decode_entity(&name).map(|text| (end, text))
                }
            });
            if let Some((end, text)) = decoded {
                for ch in text.chars() {
                    if token_index(ch as u32).is_some() {
                        let _ = write!(out, "&#x{:X};", ch as u32);
                    } else {
                        push_escaped(&mut out, ch);
                    }
                }
                i = end + 1;
                continue;
            }
            out.push_str("&amp;");
            i += 1;
            continue;
        }
        push_escaped(&mut out, chars[i]);
        i += 1;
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

fn find_underscore_closer(chars: &[char], mut j: usize, len: usize) -> Option<(usize, usize)> {
    let mut in_tag = false;
    while j < chars.len() {
        let ch = chars[j];
        if ch == '<' {
            in_tag = true;
            j += 1;
            continue;
        }
        if ch == '>' && in_tag {
            in_tag = false;
            j += 1;
            continue;
        }
        if !in_tag && ch == '_' {
            let mut run = 1;
            while j + run < chars.len() && chars[j + run] == '_' {
                run += 1;
            }
            if run == len {
                let prev = j.checked_sub(1).and_then(|k| chars.get(k)).copied();
                let next = chars.get(j + run).copied();
                let prev_ok = prev.is_some_and(|p| !p.is_whitespace() && p != '_');
                let next_ok = next.is_none_or(|n| !n.is_alphanumeric() && n != '_');
                if prev_ok && next_ok {
                    return Some((j, run));
                }
            }
            j += run;
            continue;
        }
        j += 1;
    }
    None
}

fn find_gt_after(
    chars: &[char],
    from: usize,
    cached: &mut Option<usize>,
    exhausted: &mut bool,
) -> Option<usize> {
    if *exhausted {
        return None;
    }
    if let Some(pos) = *cached
        && pos >= from
    {
        return Some(pos);
    }
    let mut found = None;
    let mut j = from;
    while j + 4 <= chars.len() {
        if chars[j] == '&' && chars[j + 1] == 'g' && chars[j + 2] == 't' && chars[j + 3] == ';' {
            found = Some(j);
            break;
        }
        j += 1;
    }
    if found.is_some() {
        *cached = found;
    } else {
        *cached = None;
        *exhausted = true;
    }
    found
}

// Underscore emphasis and strong emphasis with word-boundary rules, so
// snake_case words stay literal. Runs on decorated HTML: tags are copied
// verbatim and their attribute values are never scanned.
fn emphasize_underscores(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut no_closer_from = [usize::MAX; 4];
    let mut gt_cached = None;
    let mut gt_exhausted = false;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '<'
            && let Some(rel) = chars[i..].iter().position(|&c| c == '>')
        {
            let end = i + rel + 1;
            for &c in &chars[i..end] {
                out.push(c);
            }
            i = end;
            continue;
        }
        if ch == '&'
            && chars.get(i..i + 4) == Some(&['&', 'l', 't', ';'])
            && let Some(close) = find_gt_after(&chars, i + 4, &mut gt_cached, &mut gt_exhausted)
        {
            let end = close + 4;
            for &c in &chars[i..end] {
                out.push(c);
            }
            i = end;
            continue;
        }
        if ch == '_' {
            let mut run = 1;
            while i + run < chars.len() && chars[i + run] == '_' {
                run += 1;
            }
            let prev = i.checked_sub(1).and_then(|k| chars.get(k)).copied();
            let next = chars.get(i + run).copied();
            let prev_ok = prev.is_none_or(|c| !c.is_alphanumeric() && c != '_');
            let next_ok = next.is_some_and(|c| !c.is_whitespace() && c != '_');
            let start = i + run;
            let closer = if run <= 3 && prev_ok && next_ok && no_closer_from[run] > start {
                let found = find_underscore_closer(&chars, start, run);
                if found.is_none() {
                    no_closer_from[run] = start;
                }
                found
            } else {
                None
            };
            if let Some((close, close_len)) = closer {
                let (open_tag, close_tag) = match run {
                    1 => ("<em>", "</em>"),
                    2 => ("<strong>", "</strong>"),
                    _ => ("<strong><em>", "</em></strong>"),
                };
                let inner: String = chars[i + run..close].iter().collect();
                out.push_str(open_tag);
                out.push_str(&emphasize_underscores(&inner));
                out.push_str(close_tag);
                i = close + close_len;
                continue;
            }
            for _ in 0..run {
                out.push('_');
            }
            i += run;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

// Monotonic search cursor: `from` must not move backwards, so the scanned
// bytes are never revisited when a delimiter is missing or far away.
struct ForwardFinder<'a> {
    text: &'a str,
    needle: &'a str,
    cached: Option<usize>,
    exhausted: bool,
}

impl<'a> ForwardFinder<'a> {
    fn new(text: &'a str, needle: &'a str) -> Self {
        Self {
            text,
            needle,
            cached: None,
            exhausted: false,
        }
    }

    fn find(&mut self, from: usize) -> Option<usize> {
        if self.exhausted {
            return None;
        }
        if let Some(pos) = self.cached
            && pos >= from
        {
            return Some(pos);
        }
        if from >= self.text.len() {
            self.cached = None;
            self.exhausted = true;
            return None;
        }
        match self.text[from..].find(self.needle) {
            Some(rel) => {
                let pos = from + rel;
                self.cached = Some(pos);
                Some(pos)
            }
            None => {
                self.cached = None;
                self.exhausted = true;
                None
            }
        }
    }
}

struct WhitespaceFinder<'a> {
    text: &'a str,
    cached: Option<usize>,
    exhausted: bool,
}

impl<'a> WhitespaceFinder<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            cached: None,
            exhausted: false,
        }
    }

    fn find(&mut self, from: usize) -> Option<usize> {
        if self.exhausted {
            return None;
        }
        if let Some(pos) = self.cached
            && pos >= from
        {
            return Some(pos);
        }
        if from >= self.text.len() {
            self.cached = None;
            self.exhausted = true;
            return None;
        }
        let found = self.text[from..]
            .char_indices()
            .find_map(|(offset, ch)| ch.is_whitespace().then_some(from + offset));
        match found {
            Some(pos) => {
                self.cached = Some(pos);
                Some(pos)
            }
            None => {
                self.cached = None;
                self.exhausted = true;
                None
            }
        }
    }
}

fn angle_url_prefix_len(inner: &str) -> Option<usize> {
    ["https://", "http://", "ftp://"]
        .into_iter()
        .find_map(|prefix| inner.starts_with(prefix).then_some(prefix.len()))
}

fn is_angle_email(inner: &str) -> bool {
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric()
            || matches!(bytes[i], b'.' | b'_' | b'%' | b'+' | b'-'))
    {
        i += 1;
    }
    if i == 0 || bytes.get(i) != Some(&b'@') {
        return false;
    }
    i += 1;
    let domain_start = i;
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'.' | b'-')) {
        i += 1;
    }
    if i != bytes.len() || i == domain_start {
        return false;
    }
    let domain = &bytes[domain_start..];
    let Some(dot) = domain.iter().rposition(|&b| b == b'.') else {
        return false;
    };
    dot > 0 && domain.len() - dot > 2 && domain[dot + 1..].iter().all(|b| b.is_ascii_alphabetic())
}

// Keep `*` and `~` inside escaped `<...>` autolink candidates out of the
// emphasis and strike rules, so the URL stays whole until the angle-autolink
// step turns it into a link and the placeholders are restored.
//
// Each `&gt;` closes one segment. Only the earliest `&lt;` in that segment
// whose own inner text is a URL or email candidate protects markers; text
// before that match still goes through emphasis and strike rules normally.
fn protect_angle_autolink_markers(text: &str, tokens: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(text.len());
    if !text.contains("&lt;") {
        out.push_str(text);
        return out;
    }
    let mut gt_finder = ForwardFinder::new(text, "&gt;");
    let mut ws_finder = WhitespaceFinder::new(text);
    let mut pos = 0;
    while pos < text.len() {
        let Some(gt) = gt_finder.find(pos) else {
            out.push_str(&text[pos..]);
            break;
        };
        let segment = &text[pos..gt];
        let mut candidate = None;
        let mut search = 0;
        while let Some(rel) = segment[search..].find("&lt;") {
            let start = pos + search + rel;
            let inner = &text[start + 4..gt];
            let url = angle_url_prefix_len(inner).is_some_and(|prefix_len| {
                let suffix_start = start + 4 + prefix_len;
                gt > suffix_start && ws_finder.find(suffix_start).is_none_or(|ws| ws >= gt)
            });
            if url || is_angle_email(inner) {
                candidate = Some(start);
                break;
            }
            search += rel + "&lt;".len();
        }
        if let Some(start) = candidate {
            out.push_str(&text[pos..start]);
            out.push_str("&lt;");
            for ch in text[start + 4..gt].chars() {
                if ch == '*' || ch == '~' {
                    match store_token(tokens, ch.to_string()) {
                        Some(token) => out.push(token),
                        None => out.push(ch),
                    }
                } else {
                    out.push(ch);
                }
            }
            out.push_str("&gt;");
        } else {
            out.push_str(&text[pos..gt + 4]);
        }
        pos = gt + 4;
    }
    out
}

// Replace generated HTML tags with placeholders so emphasis rules can span
// across a tag without reading or rewriting its attributes.
fn protect_tags(text: &str, tokens: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text.as_bytes()[i] == b'<'
            && let Some(rel) = text[i..].find('>')
        {
            let end = i + rel + 1;
            let tag = &text[i..end];
            match store_token(tokens, tag.to_string()) {
                Some(token) => out.push(token),
                None => out.push_str(tag),
            }
            i = end;
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn restore_tokens_since(html: &str, tokens: &mut Vec<String>, from: usize) -> String {
    let mut out = String::with_capacity(html.len() + (tokens.len() - from) * 8);
    for ch in html.chars() {
        if let Some(index) = token_index(ch as u32)
            && index >= from
            && let Some(token) = tokens.get(index)
        {
            out.push_str(token);
            continue;
        }
        out.push(ch);
    }
    tokens.truncate(from);
    out
}

fn decorate(text: &str, tokens: &mut Vec<String>) -> String {
    let text = protect_angle_autolink_markers(text, tokens);
    let text = IMAGE_RE.replace_all(&text, |caps: &Captures| {
        let alt = &caps[1];
        let url = &caps[2];
        if is_scriptable_url(url) {
            return alt.to_string();
        }
        let title = caps.get(3).or_else(|| caps.get(4));
        let title_attr = match title {
            Some(title) => format!(r#" title="{}""#, title.as_str()),
            None => String::new(),
        };
        format!(r#"<img src="{url}" alt="{alt}"{title_attr} style="max-width:100%;height:auto">"#)
    });
    let text = LINK_RE.replace_all(&text, |caps: &Captures| {
        if is_scriptable_url(&caps[2]) {
            return caps[1].to_string();
        }
        let title = caps.get(3).or_else(|| caps.get(4));
        let title_attr = match title {
            Some(title) => format!(r#" title="{}""#, title.as_str()),
            None => String::new(),
        };
        format!(r#"<a href="{}"{title_attr}>{}</a>"#, &caps[2], &caps[1])
    });
    let tag_tokens_start = tokens.len();
    let text = protect_tags(&text, tokens);
    let text = BOLD_ITALIC_RE.replace_all(&text, "<strong><em>$1</em></strong>");
    let text = BOLD_RE.replace_all(&text, "<strong>$1</strong>");
    let text = ITALIC_RE.replace_all(&text, "<em>$1</em>");
    let text = STRIKE_RE.replace_all(&text, "<del>$1</del>");
    let text = STRIKE_SINGLE_RE.replace_all(&text, "<del>$1</del>");
    let text = restore_tokens_since(&text, tokens, tag_tokens_start);
    let text = emphasize_underscores(&text);
    autolink_outside_tags(&text)
}

fn replace_angle_autolinks(segment: &str) -> String {
    let text = ANGLE_URL_RE.replace_all(segment, r#"<a href="$1">$1</a>"#);
    ANGLE_EMAIL_RE
        .replace_all(&text, r#"<a href="mailto:$1">$1</a>"#)
        .to_string()
}

// Angle autolinks are plain text syntax: tags already generated by links and
// images are copied verbatim, so their attributes are never rewritten, and an
// autolink inside an existing link label stays literal instead of nesting an
// anchor.
fn autolink_outside_tags(html: &str) -> String {
    let chars: Vec<char> = html.chars().collect();
    let mut out = String::with_capacity(html.len() + 32);
    let mut buf = String::new();
    let mut in_anchor = false;
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<'
            && let Some(rel) = chars[i..].iter().position(|&c| c == '>')
        {
            if !buf.is_empty() {
                if in_anchor {
                    out.push_str(&buf);
                } else {
                    out.push_str(&replace_angle_autolinks(&buf));
                }
                buf.clear();
            }
            let end = i + rel + 1;
            let tag: String = chars[i..end].iter().collect();
            if tag.starts_with("<a ") || tag == "<a>" {
                in_anchor = true;
            } else if tag.starts_with("</a") {
                in_anchor = false;
            }
            out.push_str(&tag);
            i = end;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    if !buf.is_empty() {
        if in_anchor {
            out.push_str(&buf);
        } else {
            out.push_str(&replace_angle_autolinks(&buf));
        }
    }
    out
}

const TOKEN_RANGES: [(u32, u32); 3] = [(0xE000, 0xF8FF), (0xF0000, 0xFFFFD), (0x100000, 0x10FFFD)];

fn token_char(index: usize) -> Option<char> {
    let mut index = index as u32;
    for (start, end) in TOKEN_RANGES {
        let len = end - start + 1;
        if index < len {
            return char::from_u32(start + index);
        }
        index -= len;
    }
    None
}

fn token_index(code: u32) -> Option<usize> {
    let mut offset = 0usize;
    for (start, end) in TOKEN_RANGES {
        if (start..=end).contains(&code) {
            return Some(offset + (code - start) as usize);
        }
        offset += (end - start + 1) as usize;
    }
    None
}

fn store_token(tokens: &mut Vec<String>, html: String) -> Option<char> {
    let code = token_char(tokens.len())?;
    tokens.push(html);
    Some(code)
}

fn restore_tokens(html: String, tokens: &[String]) -> String {
    let mut out = String::with_capacity(html.len() + tokens.len() * 8);
    for ch in html.chars() {
        if let Some(index) = token_index(ch as u32)
            && let Some(token) = tokens.get(index)
        {
            out.push_str(token);
            continue;
        }
        out.push(ch);
    }
    out
}

fn find_code_close(chars: &[char], mut j: usize, run: usize) -> Option<usize> {
    while j < chars.len() {
        if chars[j] == '`' {
            let mut close_run = 1;
            while j + close_run < chars.len() && chars[j + close_run] == '`' {
                close_run += 1;
            }
            if close_run == run {
                return Some(j);
            }
            j += close_run;
        } else {
            j += 1;
        }
    }
    None
}

// Replace inline code spans and backslash-escaped punctuation with single
// placeholder characters from the private use area, so later inline rules can
// run across them (a bold span or a link may wrap a code span) without
// touching their contents.
fn mask_code_and_escapes(text: &str, tokens: &mut Vec<String>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if token_index(ch as u32).is_some()
            && let Some(token) = store_token(tokens, ch.to_string())
        {
            out.push(token);
            i += 1;
            continue;
        }
        if ch == '\\'
            && i + 1 < chars.len()
            && chars[i + 1].is_ascii_punctuation()
            && let Some(token) = store_token(tokens, escape_html(&chars[i + 1].to_string()))
        {
            out.push(token);
            i += 2;
            continue;
        }
        if ch == '`' {
            let mut run = 1;
            while i + run < chars.len() && chars[i + run] == '`' {
                run += 1;
            }
            if let Some(close) = find_code_close(&chars, i + run, run) {
                let raw: String = chars[i + run..close].iter().collect();
                let mut content = raw.replace('\n', " ");
                if content.len() >= 2
                    && content.starts_with(' ')
                    && content.ends_with(' ')
                    && content.chars().any(|c| c != ' ')
                {
                    content = content[1..content.len() - 1].to_string();
                }
                let html = format!("<code>{}</code>", escape_html(&content));
                if let Some(token) = store_token(tokens, html) {
                    out.push(token);
                    i = close + run;
                    continue;
                }
            }
            for _ in 0..run {
                out.push('`');
            }
            i += run;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

pub fn inline(text: &str) -> String {
    let mut tokens = Vec::new();
    let masked = mask_code_and_escapes(text, &mut tokens);
    let escaped = escape_text(&masked);
    let decorated = decorate(&escaped, &mut tokens);
    restore_tokens(decorated, &tokens)
}

fn next_char_positions(chars: &[char], target: char) -> Vec<usize> {
    let mut next = vec![usize::MAX; chars.len() + 1];
    let mut nearest = usize::MAX;
    for index in (0..chars.len()).rev() {
        if chars[index] == target {
            nearest = index;
        }
        next[index] = nearest;
    }
    next
}

// Link starting at chars[open] == '[': returns (text start, text end, index
// after the closing ')') for the inline [text](url) form the renderer
// accepts. Images allow an empty label; links do not, and reference-style
// brackets are not links. The URL must be non-empty and not start or end with
// whitespace.
fn link_span(
    chars: &[char],
    open: usize,
    next_bracket: &[usize],
    next_paren: &[usize],
    allow_empty_label: bool,
) -> Option<(usize, usize, usize)> {
    let close = *next_bracket.get(open + 1)?;
    if close == usize::MAX || (!allow_empty_label && close == open + 1) {
        return None;
    }
    let after = close + 1;
    if chars.get(after) != Some(&'(') {
        return None;
    }
    let end = *next_paren.get(after + 1)?;
    if end == usize::MAX
        || end == after + 1
        || chars.get(after + 1).is_some_and(|c| c.is_whitespace())
        || chars.get(end - 1).is_some_and(|c| c.is_whitespace())
    {
        return None;
    }
    Some((open + 1, close, end + 1))
}

fn decode_entity(name: &str) -> Option<String> {
    let named = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "mdash" => "\u{2014}",
        "ndash" => "\u{2013}",
        "hellip" => "\u{2026}",
        "copy" => "\u{a9}",
        "reg" => "\u{ae}",
        "trade" => "\u{2122}",
        "lsquo" => "\u{2018}",
        "rsquo" => "\u{2019}",
        "ldquo" => "\u{201c}",
        "rdquo" => "\u{201d}",
        "times" => "\u{d7}",
        "divide" => "\u{f7}",
        "middot" => "\u{b7}",
        "bull" => "\u{2022}",
        "laquo" => "\u{ab}",
        "raquo" => "\u{bb}",
        "deg" => "\u{b0}",
        "plusmn" => "\u{b1}",
        "frac12" => "\u{bd}",
        "frac14" => "\u{bc}",
        "frac34" => "\u{be}",
        "sup2" => "\u{b2}",
        "sup3" => "\u{b3}",
        "euro" => "\u{20ac}",
        "pound" => "\u{a3}",
        "yen" => "\u{a5}",
        "cent" => "\u{a2}",
        "sect" => "\u{a7}",
        "para" => "\u{b6}",
        "larr" => "\u{2190}",
        "rarr" => "\u{2192}",
        "uarr" => "\u{2191}",
        "darr" => "\u{2193}",
        "harr" => "\u{2194}",
        "check" => "\u{2713}",
        "ne" => "\u{2260}",
        "le" => "\u{2264}",
        "ge" => "\u{2265}",
        "asymp" => "\u{2248}",
        "infin" => "\u{221e}",
        "micro" => "\u{b5}",
        _ => "",
    };
    if !named.is_empty() {
        return Some(named.to_string());
    }
    let code = if let Some(hex) = name.strip_prefix("#x").or(name.strip_prefix("#X")) {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        let dec = name.strip_prefix('#')?;
        dec.parse::<u32>().ok()?
    };
    char::from_u32(code).map(|ch| ch.to_string())
}

// Plain text of a Markdown inline span, for heading slugs: code span
// contents verbatim, link and image text only, emphasis markers and HTML
// tags dropped, character references decoded.
pub fn plain_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let next_bracket = next_char_positions(&chars, ']');
    let next_paren = next_char_positions(&chars, ')');
    let next_gt = next_char_positions(&chars, '>');
    let mut out = String::with_capacity(text.len());
    let mut no_code_close_from: Vec<(usize, usize)> = Vec::new();
    let mut no_underscore_from = [usize::MAX; 4];
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '`' => {
                let mut run = 1;
                while i + run < chars.len() && chars[i + run] == '`' {
                    run += 1;
                }
                let start = i + run;
                let known_fail = no_code_close_from
                    .iter()
                    .any(|&(length, from)| length == run && from <= start);
                let close = if known_fail {
                    None
                } else {
                    let found = find_code_close(&chars, start, run);
                    if found.is_none() {
                        no_code_close_from.push((run, start));
                    }
                    found
                };
                match close {
                    Some(close) => {
                        let mut content: String = chars[start..close].iter().collect();
                        if content.len() >= 2
                            && content.starts_with(' ')
                            && content.ends_with(' ')
                            && content.chars().any(|c| c != ' ')
                        {
                            content = content[1..content.len() - 1].to_string();
                        }
                        out.push_str(&content);
                        i = close + run;
                    }
                    None => {
                        for _ in 0..run {
                            out.push('`');
                        }
                        i += run;
                    }
                }
            }
            '!' if chars.get(i + 1) == Some(&'[') => {
                match link_span(&chars, i + 1, &next_bracket, &next_paren, true) {
                    Some((start, end, after)) => {
                        let inner: String = chars[start..end].iter().collect();
                        out.push_str(&plain_text(&inner));
                        i = after;
                    }
                    None => {
                        out.push('!');
                        i += 1;
                    }
                }
            }
            '[' => match link_span(&chars, i, &next_bracket, &next_paren, false) {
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
            '<' => {
                let close = next_gt[i + 1];
                if close == usize::MAX {
                    out.push('<');
                    i += 1;
                } else {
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
            }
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
            '_' => {
                let mut run = 1;
                while i + run < chars.len() && chars[i + run] == '_' {
                    run += 1;
                }
                let prev = i.checked_sub(1).and_then(|k| chars.get(k)).copied();
                let next = chars.get(i + run).copied();
                let prev_ok = prev.is_none_or(|c| !c.is_alphanumeric() && c != '_');
                let next_ok = next.is_some_and(|c| !c.is_whitespace() && c != '_');
                let start = i + run;
                let closer = if run <= 3 && prev_ok && next_ok && no_underscore_from[run] > start {
                    let found = find_underscore_closer(&chars, start, run);
                    if found.is_none() {
                        no_underscore_from[run] = start;
                    }
                    found
                } else {
                    None
                };
                if let Some((close, close_len)) = closer {
                    let inner: String = chars[start..close].iter().collect();
                    out.push_str(&plain_text(&inner));
                    i = close + close_len;
                } else {
                    for _ in 0..run {
                        out.push('_');
                    }
                    i += run;
                }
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
        assert_eq!(inline("[x](javascript:alert(1))"), "x");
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
    fn strikethrough() {
        assert_eq!(inline("~~gone~~"), "<del>gone</del>");
        assert_eq!(inline("~also~"), "<del>also</del>");
        assert_eq!(inline("a ~ b ~ c"), "a ~ b ~ c");
        assert_eq!(inline("~~**bold**~~"), "<del><strong>bold</strong></del>");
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
    fn character_references_decode_in_prose_but_not_in_code() {
        assert_eq!(
            inline("Tom &amp; Jerry &lt;tag&gt; &mdash; &copy; 2026"),
            "Tom &amp; Jerry &lt;tag&gt; \u{2014} \u{a9} 2026"
        );
        assert_eq!(inline("Tom & Jerry"), "Tom &amp; Jerry");
        assert_eq!(inline("`&amp;`"), "<code>&amp;amp;</code>");
    }

    #[test]
    fn underscore_emphasis_respects_word_boundaries() {
        assert_eq!(
            inline("A _demo_ and __strong__ and ___both___ word."),
            "A <em>demo</em> and <strong>strong</strong> and <strong><em>both</em></strong> word."
        );
        assert_eq!(inline("_a_ and _b_"), "<em>a</em> and <em>b</em>");
        assert_eq!(inline("foo_bar_baz"), "foo_bar_baz");
        assert_eq!(
            inline("**bold _em_ bold**"),
            "<strong>bold <em>em</em> bold</strong>"
        );
        assert_eq!(
            inline("[a _b_ c](https://example.com)"),
            "<a href=\"https://example.com\">a <em>b</em> c</a>"
        );
    }

    #[test]
    fn backslash_escapes_render_literally() {
        assert_eq!(
            inline("Literal \\*stars\\*, \\_under\\_, \\[brackets\\], a\\\\b, and \\`ticks\\`."),
            "Literal *stars*, _under_, [brackets], a\\b, and `ticks`."
        );
        assert_eq!(inline("\\<x\\>"), "&lt;x&gt;");
    }

    #[test]
    fn code_spans_accept_double_backticks_and_links_wrap_code() {
        assert_eq!(
            inline("Use ``a ` b`` and ` x `"),
            "Use <code>a ` b</code> and <code>x</code>"
        );
        assert_eq!(
            inline("[`foo()`](https://example.com)"),
            "<a href=\"https://example.com\"><code>foo()</code></a>"
        );
        assert_eq!(inline("**`code`**"), "<strong><code>code</code></strong>");
    }

    #[test]
    fn images_and_linked_images_render() {
        assert_eq!(
            inline("![Logo](https://example.com/logo.png)"),
            "<img src=\"https://example.com/logo.png\" alt=\"Logo\" style=\"max-width:100%;height:auto\">"
        );
        assert_eq!(
            inline("[![Badge](https://example.com/b.svg)](https://example.com/target)"),
            "<a href=\"https://example.com/target\"><img src=\"https://example.com/b.svg\" alt=\"Badge\" style=\"max-width:100%;height:auto\"></a>"
        );
        assert_eq!(inline("![x](javascript:alert)"), "x");
    }

    #[test]
    fn link_titles_and_balanced_parentheses_in_urls() {
        assert_eq!(
            inline("[title](https://example.com \"My Title\")"),
            "<a href=\"https://example.com\" title=\"My Title\">title</a>"
        );
        assert_eq!(
            inline("[wiki](https://en.wikipedia.org/wiki/Rust_(programming_language))"),
            "<a href=\"https://en.wikipedia.org/wiki/Rust_(programming_language)\">wiki</a>"
        );
        assert_eq!(
            inline("![Alt](https://example.com/i.png \"Logo\")"),
            "<img src=\"https://example.com/i.png\" alt=\"Alt\" title=\"Logo\" style=\"max-width:100%;height:auto\">"
        );
    }

    #[test]
    fn angle_autolinks() {
        assert_eq!(
            inline("Visit <https://example.com/docs> or <a@b.com>."),
            "Visit <a href=\"https://example.com/docs\">https://example.com/docs</a> or <a href=\"mailto:a@b.com\">a@b.com</a>."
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

    #[test]
    fn angle_autolinks_do_not_rewrite_generated_tag_attributes() {
        assert_eq!(
            inline("[x](https://a.com/&lt;https://b.com&gt;)"),
            "<a href=\"https://a.com/&lt;https://b.com&gt;\">x</a>"
        );
        assert_eq!(
            inline("[x](https://a.com \"&lt;https://b.com&gt;\")"),
            "<a href=\"https://a.com\" title=\"&lt;https://b.com&gt;\">x</a>"
        );
        assert_eq!(
            inline("![&lt;https://b.com&gt;](https://a.com/i.png)"),
            "<img src=\"https://a.com/i.png\" alt=\"&lt;https://b.com&gt;\" style=\"max-width:100%;height:auto\">"
        );
        assert_eq!(
            inline("[<https://b.com>](https://a.com)"),
            "<a href=\"https://a.com\">&lt;https://b.com&gt;</a>"
        );
        assert_eq!(
            inline("**<https://example.com>**"),
            "<strong><a href=\"https://example.com\">https://example.com</a></strong>"
        );
    }

    #[test]
    fn private_use_characters_do_not_collide_with_placeholders() {
        assert_eq!(
            inline("\u{E000} and `code`"),
            "\u{E000} and <code>code</code>"
        );
        assert_eq!(
            inline("&#xE000; and `code`"),
            "&#xE000; and <code>code</code>"
        );
    }

    #[test]
    fn plain_text_strips_underscore_emphasis_and_accepts_longer_backtick_spans() {
        assert_eq!(
            plain_text("_Demo_ and __Strong__ and foo_bar"),
            "Demo and Strong and foo_bar"
        );
        assert_eq!(plain_text("use `a ``b`` c` now"), "use a ``b`` c now");
    }

    #[test]
    fn emphasis_markers_in_link_and_image_attributes_stay_literal() {
        assert_eq!(
            inline("[x](https://ex.com/*a*/b)"),
            r#"<a href="https://ex.com/*a*/b">x</a>"#
        );
        assert_eq!(
            inline("[x](https://ex.com/~a~b)"),
            r#"<a href="https://ex.com/~a~b">x</a>"#
        );
        assert_eq!(
            inline("![alt](https://ex.com/*i*.png)"),
            r#"<img src="https://ex.com/*i*.png" alt="alt" style="max-width:100%;height:auto">"#
        );
        assert_eq!(
            inline("[x](https://e.com \"a *b* c\")"),
            r#"<a href="https://e.com" title="a *b* c">x</a>"#
        );
        assert_eq!(
            inline("![a *b* c](https://e.com/i.png)"),
            r#"<img src="https://e.com/i.png" alt="a *b* c" style="max-width:100%;height:auto">"#
        );
        assert_eq!(
            inline("[x](https://e.com \"a ~~b~~ c\")"),
            r#"<a href="https://e.com" title="a ~~b~~ c">x</a>"#
        );
        assert_eq!(
            inline("[**bold**](https://e.com)"),
            r#"<a href="https://e.com"><strong>bold</strong></a>"#
        );
        assert_eq!(
            inline("[a _b_ c](https://e.com)"),
            r#"<a href="https://e.com">a <em>b</em> c</a>"#
        );
        assert_eq!(
            inline("[`foo()`](https://example.com)"),
            r#"<a href="https://example.com"><code>foo()</code></a>"#
        );
        assert_eq!(
            inline("[![Badge](https://example.com/b.svg)](https://example.com/target)"),
            r#"<a href="https://example.com/target"><img src="https://example.com/b.svg" alt="Badge" style="max-width:100%;height:auto"></a>"#
        );
        assert_eq!(
            inline("[x](https://a.com/&lt;https://b.com**&gt;)"),
            r#"<a href="https://a.com/&lt;https://b.com**&gt;">x</a>"#
        );
        assert_eq!(inline("[x](javascript:*a*)"), "x");
        assert_eq!(inline("[**x**](javascript:alert)"), "<strong>x</strong>");
        assert_eq!(inline("![**x**](javascript:alert)"), "<strong>x</strong>");
    }

    #[test]
    fn angle_autolinks_keep_stars_and_tildes_in_url_and_label() {
        assert_eq!(
            inline("<https://a**b**>"),
            r#"<a href="https://a**b**">https://a**b**</a>"#
        );
        assert_eq!(
            inline("<https://a~~b~~>"),
            r#"<a href="https://a~~b~~">https://a~~b~~</a>"#
        );
        assert_eq!(
            inline("<https://a~b~>"),
            r#"<a href="https://a~b~">https://a~b~</a>"#
        );
        assert_eq!(
            inline("<https://a*b*>"),
            r#"<a href="https://a*b*">https://a*b*</a>"#
        );
        assert_eq!(
            inline("`<https://a**b**>`"),
            "<code>&lt;https://a**b**&gt;</code>"
        );
        assert_eq!(
            inline("[<https://a**b**>](https://x.com)"),
            r#"<a href="https://x.com">&lt;https://a**b**&gt;</a>"#
        );
        assert_eq!(
            inline("<javascript:alert(1)>"),
            "&lt;javascript:alert(1)&gt;"
        );
        assert_eq!(inline("<data:text/html,x>"), "&lt;data:text/html,x&gt;");
        assert_eq!(inline("<vbscript:msgbox(1)>"), "&lt;vbscript:msgbox(1)&gt;");
        let refused = inline("<javascript:*a*>");
        assert!(!refused.contains("<a "), "{}", refused);
        assert!(refused.starts_with("&lt;javascript:"), "{}", refused);
        let quoted = inline("<https://a\"onmouseover=\"b>");
        assert!(!quoted.contains("\"onmouseover"), "{}", quoted);
        assert!(quoted.starts_with("<a href=\"https://a&quot;onmouseover=&quot;b\">"));
        assert!(!inline("**<https://example.com>**").contains("&lt;"));
    }

    #[test]
    fn angle_autolink_protection_stays_linear_on_long_lines() {
        let opens = "<".repeat(20_000);
        assert_eq!(inline(&opens), "&lt;".repeat(20_000));

        let repeated = "<x ".repeat(8_000);
        assert_eq!(inline(&repeated), "&lt;x ".repeat(8_000));

        let closed = format!("{}>", "<".repeat(20_000));
        assert_eq!(inline(&closed), format!("{}&gt;", "&lt;".repeat(20_000)));

        let no_close = "<http://a ".repeat(10_000);
        assert_eq!(inline(&no_close), "&lt;http://a ".repeat(10_000));

        let far_close = format!("{} &gt;", "<https://".repeat(2_000));
        assert_eq!(
            inline(&far_close),
            format!("{} &gt;", "&lt;https://".repeat(2_000))
        );

        assert_eq!(
            inline("<https://a**b**>"),
            r#"<a href="https://a**b**">https://a**b**</a>"#
        );
    }

    #[test]
    fn angle_autolinks_protect_only_the_matched_candidate_span() {
        assert_eq!(
            inline("<x *em* <https://example.com>"),
            "&lt;x <em>em</em> <a href=\"https://example.com\">https://example.com</a>"
        );
        assert_eq!(
            inline("<x **bold** ~gone~ <https://a**b**>"),
            "&lt;x <strong>bold</strong> <del>gone</del> <a href=\"https://a**b**\">https://a**b**</a>"
        );
        assert_eq!(
            inline("<i *em* <a@b.com>"),
            "&lt;i <em>em</em> <a href=\"mailto:a@b.com\">a@b.com</a>"
        );
        assert_eq!(
            inline("<https://a**b**>"),
            r#"<a href="https://a**b**">https://a**b**</a>"#
        );
    }

    #[test]
    fn plain_text_link_and_image_forms_match_the_renderer() {
        assert_eq!(plain_text("[](https://e.com)"), "[](https://e.com)");
        assert_eq!(plain_text("[text][ref]"), "[text][ref]");
        assert_eq!(plain_text("[text]()"), "[text]()");
        assert_eq!(plain_text("[text]( )"), "[text]( )");
        assert_eq!(plain_text("[text](url)"), "text");
        assert_eq!(plain_text("![](i.png)"), "");
        assert_eq!(plain_text("![alt](i.png)"), "alt");
    }
}
