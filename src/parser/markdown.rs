use super::inline::{escape_html, inline, plain_text};
use regex::Regex;
use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.+)$").unwrap());
static CLOSING_HASHES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+#+\s*$").unwrap());
static OL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)[.)]\s+(.+)$").unwrap());
static SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[-:]+$").unwrap());
static ANCHOR_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<[^>]*\s(?:id|name)\s*=\s*["']([^"']+)["']"#).unwrap());

fn strip_bom(md: &str) -> &str {
    md.strip_prefix('\u{feff}').unwrap_or(md)
}

// Opening front-matter fence: a trailing carriage return is line-ending
// noise in CRLF files, so "---\r" opens front matter exactly like "---".
fn is_front_matter_open(line: &str) -> bool {
    line.strip_suffix('\r').unwrap_or(line) == "---"
}

// Normalize CRLF input: line content never carries the trailing carriage
// return, so fences and table cells behave exactly like LF input.
fn split_lines(md: &str) -> Vec<&str> {
    md.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

// Front matter needs an opening and closing fence and at least one YAML key
// line between them; every line between the fences must be YAML-shaped (blank,
// comment, indented, list item or a key with a space or end after the colon),
// otherwise a document that opens with a horizontal rule would lose content.
fn front_matter_end(lines: &[&str]) -> Option<usize> {
    if !lines.first().is_some_and(|line| is_front_matter_open(line)) {
        return None;
    }
    let mut has_key = false;
    for (index, line) in lines.iter().enumerate().skip(1) {
        let trimmed = line.trim();
        if trimmed == "---" {
            return has_key.then_some(index);
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        if trimmed == "-" || trimmed.starts_with("- ") {
            continue;
        }
        let (key, value) = trimmed.split_once(':')?;
        let key = key.trim();
        if key.is_empty()
            || !key
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
        {
            return None;
        }
        if !(value.is_empty() || value.starts_with(' ') || value.starts_with('\t')) {
            return None;
        }
        has_key = true;
    }
    None
}

fn is_hr(line: &str) -> bool {
    let Some(c) = line.chars().next() else {
        return false;
    };
    if !matches!(c, '-' | '*' | '_') {
        return false;
    }
    let mut count = 1;
    for ch in line.chars().skip(1) {
        match ch {
            _ if ch == c => count += 1,
            ' ' | '\t' => {}
            _ => return false,
        }
    }
    count >= 3
}

// Buffer helpers: the old Vec<String> + join("\n") is replaced by one String;
// begin_line reproduces the join separator between document parts.
fn begin_line(html: &mut String) {
    if !html.is_empty() {
        html.push('\n');
    }
}

// GitHub-style heading slug: lowercase, keep word characters, hyphens and
// underscores, turn each whitespace character into a hyphen, drop the rest
// (so "5.1 Overrides" -> "51-overrides"). Computed from the source heading
// text only, never from the injected section number.
fn slugify(plain: &str) -> String {
    let mut out = String::with_capacity(plain.len());
    for ch in plain.chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.extend(ch.to_lowercase());
        } else if ch.is_whitespace() {
            out.push('-');
        }
    }
    out
}

// Remove inline code spans before looking for an explicit anchor attribute:
// `<a id="x">` inside backticks is code text, not an anchor.
fn without_code_spans(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            let mut run = 1;
            while i + run < chars.len() && chars[i + run] == '`' {
                run += 1;
            }
            let mut j = i + run;
            let mut close = None;
            while j < chars.len() {
                if chars[j] == '`' {
                    let mut close_run = 1;
                    while j + close_run < chars.len() && chars[j + close_run] == '`' {
                        close_run += 1;
                    }
                    if close_run == run {
                        close = Some(j);
                        break;
                    }
                    j += close_run;
                } else {
                    j += 1;
                }
            }
            if let Some(close) = close {
                i = close + run;
                continue;
            }
            for _ in 0..run {
                out.push('`');
            }
            i += run;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

// The id for a heading: an explicit id or name attribute in the source
// heading wins, otherwise the GitHub slug of its plain text.
pub fn heading_anchor(raw: &str) -> String {
    if let Some(caps) = ANCHOR_ATTR_RE.captures(&without_code_spans(raw)) {
        return caps[1].to_string();
    }
    let slug = slugify(&plain_text(raw.trim()));
    if slug.is_empty() {
        "heading".to_string()
    } else {
        slug
    }
}

fn unique_anchor(base: &str, used: &mut HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    for n in 1.. {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    unreachable!("suffix search over an infinite range")
}

struct ListItem<'a> {
    indent: usize,
    ordered: bool,
    marker: char,
    start: u32,
    content_col: usize,
    content: &'a str,
}

// One line as seen from a list item: a suffix of the source line with up to
// `pad` leading spaces left over from a split tab. Indentation columns, the
// trimmed start and the trimmed end are cached, so taking a dedented view is a
// cheap copy rather than a new string, and trimming never rescans the line.
#[derive(Clone, Copy)]
struct LineView<'a> {
    text: &'a str,
    indent: u32,
    content: u32,
    trim_end: u32,
    pad: u8,
    has_tab: bool,
}

// A rendered block inside a list item: paragraphs stay distinct so a lone
// paragraph can be emitted inline in its <li> (the tight-list form), while
// headings and nested lists already carry their own markup.
enum Block {
    Paragraph(String),
    Html(String),
}

fn leading_ws_columns(text: &str, start_col: usize) -> usize {
    let mut col = start_col;
    for ch in text.chars() {
        match ch {
            ' ' => col += 1,
            '\t' => col += 4 - (col % 4),
            _ => break,
        }
    }
    col - start_col
}

impl<'a> LineView<'a> {
    fn from_str(text: &'a str) -> Self {
        let mut col = 0usize;
        let mut has_tab = false;
        for ch in text.chars() {
            match ch {
                ' ' => col += 1,
                '\t' => {
                    has_tab = true;
                    col += 4 - (col % 4);
                }
                _ => break,
            }
        }
        Self {
            text,
            indent: col as u32,
            content: (text.len() - text.trim_start().len()) as u32,
            trim_end: text.trim_end().len() as u32,
            pad: 0,
            has_tab,
        }
    }

    fn blank() -> Self {
        Self::from_str("")
    }

    fn trimmed(&self) -> &'a str {
        let start = self.content as usize;
        let end = self.trim_end as usize;
        if start >= end || start >= self.text.len() {
            ""
        } else {
            &self.text[start..end]
        }
    }

    fn trimmed_start(&self) -> &'a str {
        let start = self.content as usize;
        if start >= self.text.len() {
            ""
        } else {
            &self.text[start..]
        }
    }

    fn full_text(&self) -> Cow<'a, str> {
        if self.pad == 0 {
            Cow::Borrowed(self.text)
        } else {
            let mut out = String::with_capacity(self.text.len() + self.pad as usize);
            for _ in 0..self.pad {
                out.push(' ');
            }
            out.push_str(self.text);
            Cow::Owned(out)
        }
    }

    // Remove up to `cols` columns of leading whitespace, the inverse of the
    // indent that attaches a continuation line to a list item.
    fn strip_columns(&self, cols: usize) -> Self {
        if cols == 0 {
            return *self;
        }
        let mut removed = 0usize;
        let mut col = 0usize;
        let mut pad = self.pad as usize;
        while pad > 0 {
            removed += 1;
            col += 1;
            pad -= 1;
            if removed >= cols {
                return self.advance(0, pad);
            }
        }
        let mut consumed = 0usize;
        for (idx, ch) in self.text.char_indices() {
            if removed >= cols {
                return self.advance(consumed, 0);
            }
            match ch {
                ' ' => {
                    removed += 1;
                    col += 1;
                    consumed = idx + 1;
                }
                '\t' => {
                    let width = 4 - (col % 4);
                    col += width;
                    removed += width;
                    if removed > cols {
                        return self.advance(idx + 1, removed - cols);
                    }
                    consumed = idx + 1;
                }
                _ => return self.advance(idx, 0),
            }
        }
        Self::blank()
    }

    fn advance(&self, consumed: usize, new_pad: usize) -> Self {
        let text: &'a str = &self.text[consumed..];
        let content = (self.content as usize).saturating_sub(consumed) as u32;
        let trim_end = (self.trim_end as usize).saturating_sub(consumed) as u32;
        let (indent, has_tab) = if self.pad == 0 && !self.has_tab && new_pad == 0 {
            (
                (self.indent as usize).saturating_sub(consumed) as u32,
                false,
            )
        } else {
            let mut col = new_pad;
            let mut has_tab = false;
            for ch in text.chars() {
                match ch {
                    ' ' => col += 1,
                    '\t' => {
                        has_tab = true;
                        col += 4 - (col % 4);
                    }
                    _ => break,
                }
            }
            (col as u32, has_tab)
        };
        Self {
            text,
            indent,
            content,
            trim_end,
            pad: new_pad as u8,
            has_tab,
        }
    }
}

fn parse_list_item_text<'a>(trimmed: &'a str, indent: usize) -> Option<ListItem<'a>> {
    if trimmed.is_empty() || is_hr(trimmed) {
        return None;
    }
    let first = trimmed.chars().next()?;
    if first == '-' || first == '*' || first == '+' {
        let marker_len = first.len_utf8();
        let rest = &trimmed[marker_len..];
        if rest.chars().next().is_some_and(|c| c == ' ' || c == '\t') {
            let ws = leading_ws_columns(rest, indent + marker_len).clamp(1, 4);
            return Some(ListItem {
                indent,
                ordered: false,
                marker: first,
                start: 1,
                content_col: indent + marker_len + ws,
                content: rest.trim_start(),
            });
        }
        return None;
    }
    let caps = OL_RE.captures(trimmed)?;
    let digits = caps.get(1).unwrap().as_str();
    let marker_len = digits.len() + 1;
    let marker = trimmed.as_bytes()[digits.len()] as char;
    let rest = &trimmed[marker_len..];
    let ws = leading_ws_columns(rest, indent + marker_len).clamp(1, 4);
    Some(ListItem {
        indent,
        ordered: true,
        marker,
        start: digits.parse().unwrap_or(1),
        content_col: indent + marker_len + ws,
        content: caps.get(2).unwrap().as_str(),
    })
}

fn parse_list_item_view<'a>(line: &LineView<'a>) -> Option<ListItem<'a>> {
    parse_list_item_text(line.trimmed(), line.indent as usize)
}

// Whether a trimmed line begins a list item, without building the item.
fn is_list_item_start(trimmed: &str) -> bool {
    let Some(first) = trimmed.chars().next() else {
        return false;
    };
    if matches!(first, '-' | '*' | '+') {
        return trimmed[first.len_utf8()..]
            .chars()
            .next()
            .is_some_and(|c| c == ' ' || c == '\t');
    }
    first.is_ascii_digit() && OL_RE.is_match(trimmed)
}

// Whether a trimmed line begins a block other than a paragraph; used to
// decide if an unindented line may lazily continue a list item's paragraph.
fn starts_block_text(trimmed: &str) -> bool {
    trimmed.is_empty()
        || fence_open(trimmed).is_some()
        || (trimmed.starts_with('#') && HEADING_RE.is_match(trimmed))
        || is_hr(trimmed)
        || trimmed.starts_with('>')
        || trimmed.starts_with('|')
        || is_list_item_start(trimmed)
}

fn task_checkbox(text: &str) -> Option<(bool, &str)> {
    for (marker, checked) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
        if let Some(rest) = text.strip_prefix(marker)
            && (rest.is_empty() || rest.starts_with(' '))
        {
            return Some((checked, rest));
        }
    }
    None
}

fn render_list_item(blocks: &[Block], task: Option<bool>) -> String {
    let mut out = String::from("<li>");
    if let Some(checked) = task {
        out.push_str(if checked {
            "<input type=\"checkbox\" checked disabled>"
        } else {
            "<input type=\"checkbox\" disabled>"
        });
    }
    if let Some((first, rest)) = blocks.split_first() {
        match first {
            Block::Paragraph(text) => {
                if task.is_some() && !text.is_empty() {
                    out.push(' ');
                }
                out.push_str(text);
            }
            Block::Html(html) => out.push_str(html),
        }
        for block in rest {
            out.push('\n');
            match block {
                Block::Paragraph(text) => {
                    out.push_str("<p>");
                    out.push_str(text);
                    out.push_str("</p>");
                }
                Block::Html(html) => out.push_str(html),
            }
        }
        if !rest.is_empty() {
            out.push('\n');
        }
    }
    out.push_str("</li>");
    out
}

struct ListRun {
    ordered: bool,
    marker: char,
    start: u32,
    items: Vec<String>,
}

struct PendingItem {
    next_pos: usize,
    ordered: bool,
    marker: char,
    start: u32,
    task: Option<bool>,
}

enum ListStep<'a> {
    Item(Rc<Vec<LineView<'a>>>),
    Done { html: String, next: usize },
}

// Parse one list starting at `start`. Each item owns the lines indented to
// its content column (plus deeper list markers); blank lines between them
// keep the list together. Item content is parsed as ordinary blocks by a
// block frame on the shared heap stack, so a heading, paragraph, nested list
// or code fence can live inside an <li> without call-stack recursion.
struct ListJob<'a> {
    lines: Rc<Vec<LineView<'a>>>,
    base: usize,
    pos: usize,
    runs: Vec<ListRun>,
    pending: Option<PendingItem>,
}

impl<'a> ListJob<'a> {
    fn new(lines: Rc<Vec<LineView<'a>>>, start: usize) -> Self {
        let base = parse_list_item_view(&lines[start])
            .map(|item| item.indent)
            .unwrap_or(0);
        Self {
            lines,
            base,
            pos: start,
            runs: Vec::new(),
            pending: None,
        }
    }

    fn next_step(&mut self) -> ListStep<'a> {
        let lines = Rc::clone(&self.lines);
        if self.pos < lines.len()
            && let Some(item) = parse_list_item_view(&lines[self.pos])
            && item.indent == self.base
        {
            // A task checkbox is source syntax on the marker line, never
            // bracket text that came from escapes or character references.
            let task = task_checkbox(item.content);
            let first_content = task.map(|(_, rest)| rest).unwrap_or(item.content);
            let mut item_lines: Vec<LineView<'a>> = Vec::new();
            item_lines.push(LineView::from_str(first_content));
            let mut pending_blanks = 0usize;
            let mut last_is_paragraph = !starts_block_text(item.content);
            let mut open_fence: Option<(char, usize)> = None;
            let mut j = self.pos + 1;
            while j < lines.len() {
                let next = lines[j];
                if next.trimmed().is_empty() {
                    pending_blanks += 1;
                    j += 1;
                    continue;
                }
                let indent = next.indent as usize;
                if indent >= item.content_col {
                    let dedented = next.strip_columns(item.content_col);
                    for _ in 0..pending_blanks {
                        item_lines.push(LineView::blank());
                    }
                    pending_blanks = 0;
                    let dedented_trimmed = dedented.trimmed();
                    if let Some((ch, len)) = open_fence {
                        if fence_close(dedented_trimmed, ch, len) {
                            open_fence = None;
                        }
                        last_is_paragraph = false;
                    } else if let Some((ch, len, _)) = fence_open(dedented_trimmed) {
                        open_fence = Some((ch, len));
                        last_is_paragraph = false;
                    } else {
                        last_is_paragraph = !starts_block_text(dedented_trimmed);
                    }
                    item_lines.push(dedented);
                } else {
                    let nested = parse_list_item_view(&next);
                    if let Some(nested) =
                        nested.as_ref().filter(|nested| nested.indent > item.indent)
                    {
                        for _ in 0..pending_blanks {
                            item_lines.push(LineView::blank());
                        }
                        pending_blanks = 0;
                        last_is_paragraph = false;
                        item_lines.push(next.strip_columns(nested.indent));
                    } else if pending_blanks == 0
                        && last_is_paragraph
                        && open_fence.is_none()
                        && nested.is_none()
                        && !starts_block_text(next.trimmed())
                    {
                        // Lazy continuation: an unindented plain line
                        // continues the item's open paragraph until a blank
                        // line or another block.
                        item_lines.push(LineView::from_str(next.trimmed_start()));
                    } else {
                        break;
                    }
                }
                j += 1;
            }
            self.pending = Some(PendingItem {
                next_pos: j,
                ordered: item.ordered,
                marker: item.marker,
                start: item.start,
                task: task.map(|(checked, _)| checked),
            });
            return ListStep::Item(Rc::new(item_lines));
        }
        ListStep::Done {
            html: self.render_runs(),
            next: self.pos,
        }
    }

    fn complete_item(&mut self, blocks: &[Block]) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        let li = render_list_item(blocks, pending.task);
        if self
            .runs
            .last()
            .is_none_or(|run| run.ordered != pending.ordered || run.marker != pending.marker)
        {
            self.runs.push(ListRun {
                ordered: pending.ordered,
                marker: pending.marker,
                start: pending.start,
                items: Vec::new(),
            });
        }
        self.runs.last_mut().unwrap().items.push(li);
        self.pos = pending.next_pos;
    }

    fn render_runs(&self) -> String {
        let mut out = String::new();
        for (index, run) in self.runs.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            if run.ordered {
                if run.start == 1 {
                    out.push_str("<ol>");
                } else {
                    out.push_str(&format!("<ol start=\"{}\">", run.start));
                }
            } else {
                out.push_str("<ul>");
            }
            for li in &run.items {
                out.push('\n');
                out.push_str(li);
            }
            out.push('\n');
            out.push_str(if run.ordered { "</ol>" } else { "</ul>" });
        }
        out
    }
}

fn split_table_cells(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.trim().chars().collect();
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    if chars.first() == Some(&'|') {
        i = 1;
    }
    let mut ended_with_pipe = false;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' {
            let mut run = 1;
            while chars.get(i + run) == Some(&'\\') {
                run += 1;
            }
            if chars.get(i + run) == Some(&'|') {
                if run % 2 == 1 {
                    for _ in 0..run - 1 {
                        current.push('\\');
                    }
                    current.push('|');
                    ended_with_pipe = false;
                    i += run + 1;
                    continue;
                }
                for _ in 0..run {
                    current.push('\\');
                }
                ended_with_pipe = false;
                i += run;
                continue;
            }
            for _ in 0..run {
                current.push('\\');
            }
            ended_with_pipe = false;
            i += run;
            continue;
        }
        if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
            ended_with_pipe = i == chars.len() - 1;
            i += 1;
            continue;
        }
        current.push(ch);
        ended_with_pipe = false;
        i += 1;
    }
    if !ended_with_pipe {
        cells.push(current.trim().to_string());
    }
    if cells.len() == 1 && cells[0].is_empty() {
        cells.clear();
    }
    cells
}

fn separator_alignment(cell: &str) -> Option<&'static str> {
    let left = cell.starts_with(':');
    let right = cell.ends_with(':');
    let dashes = cell.trim_matches(':');
    if dashes.is_empty() || !dashes.chars().all(|c| c == '-') {
        return None;
    }
    match (left, right) {
        (true, true) => Some("center"),
        (true, false) => Some("left"),
        (false, true) => Some("right"),
        (false, false) => None,
    }
}

fn align_attr(align: Option<&str>) -> String {
    match align {
        Some(value) => format!(" align=\"{value}\""),
        None => String::new(),
    }
}

fn close_table(blocks: &mut [Block], in_table: &mut bool) {
    if *in_table {
        if let Some(Block::Html(html)) = blocks.last_mut() {
            html.push_str("\n</tbody></table>");
        }
        *in_table = false;
    }
}

fn render_code_block<'s, I>(code_lines: I, code_lang: &str) -> String
where
    I: IntoIterator<Item = &'s str>,
{
    let mut raw = String::new();
    for (index, line) in code_lines.into_iter().enumerate() {
        if index > 0 {
            raw.push('\n');
        }
        raw.push_str(line);
    }
    let mut html = String::from("<pre><code");
    if !code_lang.is_empty() {
        html.push_str(" class=\"language-");
        html.push_str(&escape_html(code_lang));
        html.push('"');
    }
    html.push('>');
    html.push_str(&escape_html(&raw));
    html.push_str("</code></pre>");
    html
}

// The first non-empty block after front matter, when it is a level-one
// heading, is the document title. It is removed from the body so the heading
// is not rendered twice.
pub fn split_title(md: &str) -> (Option<String>, String) {
    let md = strip_bom(md);
    let mut lines = split_lines(md);
    let mut i = front_matter_end(&lines).map(|end| end + 1).unwrap_or(0);
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    if i < lines.len()
        && let Some(rest) = lines[i].trim_start().strip_prefix("# ")
    {
        let title = CLOSING_HASHES_RE.replace(rest.trim(), "");
        let title = title.trim();
        if !title.is_empty() {
            let title = title.to_string();
            lines.remove(i);
            return (Some(title), lines.join("\n"));
        }
    }
    (None, md.to_string())
}

pub fn extract_lede(md: &str) -> Option<String> {
    let md = strip_bom(md);
    let lines = split_lines(md);
    let end = front_matter_end(&lines)?;
    for line in lines.iter().take(end).skip(1) {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("lede:") {
            return Some(value.trim().to_string());
        }
    }
    None
}

pub fn md_to_html(md: &str) -> String {
    md_to_html_with_used_ids(md, &mut HashSet::new())
}

// used_ids carries heading anchors already present before the body (the
// title h1) so body headings never reuse one.
pub fn md_to_html_with_used_ids(md: &str, used_ids: &mut HashSet<String>) -> String {
    let md = strip_bom(md);
    let lines = split_lines(md);
    let start = front_matter_end(&lines).map(|end| end + 1).unwrap_or(0);

    let mut section_num = 0u32;
    let views: Vec<LineView<'_>> = lines[start..]
        .iter()
        .map(|&line| LineView::from_str(line))
        .collect();
    let blocks = parse_blocks(Rc::new(views), used_ids, true, false, &mut section_num);
    let mut html = String::with_capacity(md.len());
    for block in &blocks {
        begin_line(&mut html);
        match block {
            Block::Paragraph(text) => {
                html.push_str("<p>");
                html.push_str(text);
                html.push_str("</p>");
            }
            Block::Html(raw) => html.push_str(raw),
        }
    }
    html
}

fn render_heading(
    level: usize,
    raw: &str,
    used_ids: &mut HashSet<String>,
    numbered: bool,
    section_num: &mut u32,
) -> String {
    let anchor = escape_html(&unique_anchor(&heading_anchor(raw), used_ids));
    let content = inline(raw);
    if level == 2 && numbered {
        *section_num += 1;
        format!(
            "<h2 id=\"{anchor}\"><span class=\"num\">{section_num}</span>{content}</h2>\n<div class=\"rule\"></div>"
        )
    } else if level == 3 {
        format!("<h3 id=\"{anchor}\">{content}</h3>")
    } else {
        format!("<h{level} id=\"{anchor}\">{content}</h{level}>")
    }
}

// Opening fence: three or more backticks or tildes; the info string gives the
// language class (first word only). Closing fences must use the same character,
// at least the opening length, and carry no info string.
fn fence_open(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = line.trim_start();
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|&c| c == ch).count();
    if len < 3 {
        return None;
    }
    let info = &trimmed[len..];
    if ch == '`' && info.contains('`') {
        return None;
    }
    Some((ch, len, info.trim()))
}

fn fence_close(line: &str, ch: char, len: usize) -> bool {
    let trimmed = line.trim();
    let count = trimmed.chars().take_while(|&c| c == ch).count();
    count >= len && trimmed[count..].trim().is_empty()
}

// One block-parsing context. It stops and hands control back to the driver
// when it reaches a list marker, so nested lists run as heap-allocated frames
// instead of call-stack recursion.
struct ParseBlocksFrame<'a> {
    lines: Rc<Vec<LineView<'a>>>,
    i: usize,
    blocks: Vec<Block>,
    numbered: bool,
    merge_paragraphs: bool,
    fence: Option<(char, usize)>,
    in_table: bool,
    can_merge_paragraph: bool,
    code_buf: Vec<Cow<'a, str>>,
    code_lang: String,
    table_align: Vec<Option<&'static str>>,
}

enum BlocksStep {
    List { start: usize },
    Done,
}

impl<'a> ParseBlocksFrame<'a> {
    fn new(lines: Rc<Vec<LineView<'a>>>, numbered: bool, merge_paragraphs: bool) -> Self {
        Self {
            lines,
            i: 0,
            blocks: Vec::new(),
            numbered,
            merge_paragraphs,
            fence: None,
            in_table: false,
            can_merge_paragraph: false,
            code_buf: Vec::new(),
            code_lang: String::new(),
            table_align: Vec::new(),
        }
    }

    fn resume_list(&mut self, html: String, next: usize) {
        self.blocks.push(Block::Html(html));
        self.i = next;
    }

    // Parse a run of lines into blocks. List items call this again on their
    // own dedented lines with `numbered` off, so a heading or paragraph inside
    // an item renders with the same rules without touching section counts.
    // `merge_paragraphs` joins adjacent plain lines into one paragraph (soft
    // wraps inside a list item); top-level keeps its one-paragraph-per-line
    // markup.
    fn step(&mut self, used_ids: &mut HashSet<String>, section_num: &mut u32) -> BlocksStep {
        let lines = Rc::clone(&self.lines);
        while self.i < lines.len() {
            let line = lines[self.i];

            if let Some((ch, len)) = self.fence {
                if fence_close(line.trimmed(), ch, len) {
                    let html = render_code_block(
                        self.code_buf.iter().map(|line| line.as_ref()),
                        &self.code_lang,
                    );
                    self.blocks.push(Block::Html(html));
                    self.fence = None;
                    self.code_lang.clear();
                } else {
                    self.code_buf.push(line.full_text());
                }
                self.i += 1;
                continue;
            }

            if let Some((ch, len, info)) = fence_open(line.trimmed()) {
                close_table(&mut self.blocks, &mut self.in_table);
                self.can_merge_paragraph = false;
                self.fence = Some((ch, len));
                self.code_lang = info.split_whitespace().next().unwrap_or("").to_string();
                self.code_buf.clear();
                self.i += 1;
                continue;
            }

            if !self.in_table
                && !self.can_merge_paragraph
                && !line.trimmed().is_empty()
                && line.indent as usize >= 4
            {
                let mut raw_code: Vec<String> = Vec::new();
                let mut j = self.i;
                while j < lines.len() {
                    let candidate = lines[j];
                    if candidate.trimmed().is_empty() {
                        raw_code.push(String::new());
                        j += 1;
                    } else if candidate.indent as usize >= 4 {
                        raw_code.push(
                            candidate
                                .strip_columns(4)
                                .full_text()
                                .trim_end()
                                .to_string(),
                        );
                        j += 1;
                    } else {
                        break;
                    }
                }
                while raw_code.last().is_some_and(|line| line.is_empty()) {
                    raw_code.pop();
                }
                let html = render_code_block(raw_code.iter().map(|line| line.as_str()), "");
                self.blocks.push(Block::Html(html));
                self.i = j;
                continue;
            }

            let stripped = line.trimmed();

            if stripped.is_empty() {
                close_table(&mut self.blocks, &mut self.in_table);
                self.can_merge_paragraph = false;
                self.i += 1;
                continue;
            }

            if is_hr(stripped) {
                close_table(&mut self.blocks, &mut self.in_table);
                self.can_merge_paragraph = false;
                self.i += 1;
                continue;
            }

            if let Some(caps) = HEADING_RE.captures(stripped) {
                close_table(&mut self.blocks, &mut self.in_table);
                self.can_merge_paragraph = false;
                let level = caps.get(1).unwrap().as_str().len();
                let raw = caps.get(2).unwrap().as_str();
                let raw = CLOSING_HASHES_RE.replace(raw, "");
                self.blocks.push(Block::Html(render_heading(
                    level,
                    raw.trim(),
                    used_ids,
                    self.numbered,
                    section_num,
                )));
                self.i += 1;
                continue;
            }

            let table_cells = if stripped.contains('|') {
                let cells = split_table_cells(stripped);
                let next_is_separator = self.i + 1 < lines.len() && {
                    let next_line = lines[self.i + 1].trimmed();
                    let next = if next_line.contains('|') {
                        split_table_cells(next_line)
                    } else {
                        Vec::new()
                    };
                    !next.is_empty() && next.iter().all(|c| SEP_RE.is_match(c))
                };
                if !cells.is_empty()
                    && (self.in_table || stripped.starts_with('|') || next_is_separator)
                {
                    Some(cells)
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(cells) = table_cells {
                self.can_merge_paragraph = false;
                if self.in_table && cells.iter().all(|c| SEP_RE.is_match(c)) {
                    self.i += 1;
                    continue;
                }

                if !self.in_table {
                    if cells.iter().all(|c| SEP_RE.is_match(c)) {
                        self.i += 1;
                        continue;
                    }
                    self.table_align = if self.i + 1 < lines.len() {
                        let next_line = lines[self.i + 1].trimmed();
                        let next = if next_line.contains('|') {
                            split_table_cells(next_line)
                        } else {
                            Vec::new()
                        };
                        if !next.is_empty() && next.iter().all(|c| SEP_RE.is_match(c)) {
                            next.iter().map(|c| separator_alignment(c)).collect()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };
                    self.in_table = true;
                    let mut table = String::from("<table><thead><tr>");
                    for (index, c) in cells.iter().enumerate() {
                        table.push_str("<th");
                        table.push_str(&align_attr(self.table_align.get(index).copied().flatten()));
                        table.push('>');
                        table.push_str(&inline(c));
                        table.push_str("</th>");
                    }
                    table.push_str("</tr></thead><tbody>");
                    self.blocks.push(Block::Html(table));
                } else {
                    let mut row = String::from("<tr>");
                    for (index, c) in cells.iter().enumerate() {
                        row.push_str("<td");
                        row.push_str(&align_attr(self.table_align.get(index).copied().flatten()));
                        row.push('>');
                        row.push_str(&inline(c));
                        row.push_str("</td>");
                    }
                    row.push_str("</tr>");
                    if let Some(Block::Html(table)) = self.blocks.last_mut() {
                        table.push('\n');
                        table.push_str(&row);
                    }
                }
                self.i += 1;
                continue;
            } else {
                close_table(&mut self.blocks, &mut self.in_table);
            }

            if stripped.starts_with('>') {
                self.can_merge_paragraph = false;
                let mut paragraphs: Vec<String> = Vec::new();
                let mut current: Vec<String> = Vec::new();
                let mut j = self.i;
                while j < lines.len() {
                    let trimmed = lines[j].trimmed();
                    let Some(quoted) = trimmed.strip_prefix('>') else {
                        break;
                    };
                    let content = quoted.trim();
                    if content.is_empty() {
                        if !current.is_empty() {
                            paragraphs.push(current.join("\n"));
                            current.clear();
                        }
                    } else {
                        current.push(inline(content));
                    }
                    j += 1;
                }
                if !current.is_empty() {
                    paragraphs.push(current.join("\n"));
                }
                let body: String = paragraphs
                    .iter()
                    .map(|paragraph| format!("<p>{paragraph}</p>"))
                    .collect();
                self.blocks
                    .push(Block::Html(format!("<div class=\"callout\">{body}</div>")));
                self.i = j;
                continue;
            }

            if parse_list_item_view(&lines[self.i]).is_some() {
                self.can_merge_paragraph = false;
                return BlocksStep::List { start: self.i };
            }

            if self.i + 1 < lines.len() {
                let next = lines[self.i + 1].trimmed();
                let level = if !next.is_empty() && next.chars().all(|c| c == '=') {
                    Some(1)
                } else if !next.is_empty() && next.chars().all(|c| c == '-') {
                    Some(2)
                } else {
                    None
                };
                if let Some(level) = level {
                    close_table(&mut self.blocks, &mut self.in_table);
                    self.can_merge_paragraph = false;
                    self.blocks.push(Block::Html(render_heading(
                        level,
                        stripped,
                        used_ids,
                        self.numbered,
                        section_num,
                    )));
                    self.i += 2;
                    continue;
                }
            }

            let content = inline(stripped);
            let merged = self.merge_paragraphs
                && self.can_merge_paragraph
                && matches!(self.blocks.last(), Some(Block::Paragraph(_)));
            if merged {
                if let Some(Block::Paragraph(paragraph)) = self.blocks.last_mut() {
                    paragraph.push('\n');
                    paragraph.push_str(&content);
                }
            } else {
                self.blocks.push(Block::Paragraph(content));
            }
            self.can_merge_paragraph = true;
            self.i += 1;
        }

        close_table(&mut self.blocks, &mut self.in_table);

        if self.fence.is_some() {
            let html = render_code_block(
                self.code_buf.iter().map(|line| line.as_ref()),
                &self.code_lang,
            );
            self.blocks.push(Block::Html(html));
        }

        BlocksStep::Done
    }
}

enum ParseFrame<'a> {
    Blocks(ParseBlocksFrame<'a>),
    List(ListJob<'a>),
}

enum DriverAction<'a> {
    PushList {
        lines: Rc<Vec<LineView<'a>>>,
        start: usize,
    },
    PushBlocks {
        lines: Rc<Vec<LineView<'a>>>,
    },
    BlocksDone,
    ListDone {
        html: String,
        next: usize,
    },
}

fn parse_blocks<'a>(
    lines: Rc<Vec<LineView<'a>>>,
    used_ids: &mut HashSet<String>,
    numbered: bool,
    merge_paragraphs: bool,
    section_num: &mut u32,
) -> Vec<Block> {
    let mut stack: Vec<ParseFrame<'a>> = vec![ParseFrame::Blocks(ParseBlocksFrame::new(
        lines,
        numbered,
        merge_paragraphs,
    ))];
    loop {
        let action = match stack.last_mut().unwrap() {
            ParseFrame::Blocks(frame) => match frame.step(used_ids, section_num) {
                BlocksStep::List { start } => DriverAction::PushList {
                    lines: Rc::clone(&frame.lines),
                    start,
                },
                BlocksStep::Done => DriverAction::BlocksDone,
            },
            ParseFrame::List(list) => match list.next_step() {
                ListStep::Item(lines) => DriverAction::PushBlocks { lines },
                ListStep::Done { html, next } => DriverAction::ListDone { html, next },
            },
        };
        match action {
            DriverAction::PushList { lines, start } => {
                stack.push(ParseFrame::List(ListJob::new(lines, start)));
            }
            DriverAction::PushBlocks { lines } => {
                stack.push(ParseFrame::Blocks(ParseBlocksFrame::new(
                    lines, false, true,
                )));
            }
            DriverAction::BlocksDone => {
                let ParseFrame::Blocks(frame) = stack.pop().unwrap() else {
                    unreachable!();
                };
                let blocks = frame.blocks;
                if let Some(ParseFrame::List(list)) = stack.last_mut() {
                    list.complete_item(&blocks);
                } else {
                    return blocks;
                }
            }
            DriverAction::ListDone { html, next } => {
                let ParseFrame::List(list) = stack.pop().unwrap() else {
                    unreachable!();
                };
                debug_assert!(list.pending.is_none());
                if let Some(ParseFrame::Blocks(parent)) = stack.last_mut() {
                    parent.resume_list(html, next);
                } else {
                    unreachable!("list without a parent block frame");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_produces_empty_output() {
        assert_eq!(md_to_html(""), "");
    }

    #[test]
    fn paragraph() {
        assert_eq!(md_to_html("Hello world."), "<p>Hello world.</p>");
    }

    #[test]
    fn h1_and_h2_with_section_number() {
        let input = "# Title\n\n## Section\n";
        assert_eq!(
            md_to_html(input),
            "<h1 id=\"title\">Title</h1>\n<h2 id=\"section\"><span class=\"num\">1</span>Section</h2>\n<div class=\"rule\"></div>"
        );
    }

    #[test]
    fn unordered_list() {
        let input = "- a\n- b\n- c\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>a</li>\n<li>b</li>\n<li>c</li>\n</ul>"
        );
    }

    #[test]
    fn ordered_list() {
        let input = "1. first\n2. second\n";
        assert_eq!(
            md_to_html(input),
            "<ol>\n<li>first</li>\n<li>second</li>\n</ol>"
        );
    }

    #[test]
    fn fenced_code_block() {
        let input = "```python\ndef f():\n    pass\n```\n";
        assert_eq!(
            md_to_html(input),
            "<pre><code class=\"language-python\">def f():\n    pass</code></pre>"
        );
    }

    #[test]
    fn fence_language_cannot_break_out_of_the_class_attribute() {
        let input = "```x\"><script>alert(1)</script>\ncode\n```\n";
        let output = md_to_html(input);
        assert!(
            output.contains("class=\"language-x&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;\""),
            "{}",
            output
        );
        assert!(!output.contains("<script>"), "{}", output);
    }

    #[test]
    fn crlf_front_matter_title_and_lede_match_lf() {
        let input = "---\r\nlede: Hi there\r\n---\r\n# My Title\r\n\r\nBody\r\n";
        let (title, body) = split_title(input);
        assert_eq!(title.as_deref(), Some("My Title"));
        assert_eq!(extract_lede(input), Some("Hi there".to_string()));
        assert!(!body.contains("My Title"));
        assert_eq!(md_to_html(&body), "<p>Body</p>");
    }

    #[test]
    fn table_with_separator_row() {
        let input = "| A | B |\n|---|---|\n| 1 | 2 |\n";
        assert_eq!(
            md_to_html(input),
            "<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody>\n<tr><td>1</td><td>2</td></tr>\n</tbody></table>"
        );
    }

    #[test]
    fn complex_table_with_inline_formatting() {
        let input = "| Name | Value |\n|------|-------|\n| **bold** | `code` |\n| [link](https://example.com) | *italic* |\n";
        assert_eq!(
            md_to_html(input),
            "<table><thead><tr><th>Name</th><th>Value</th></tr></thead><tbody>\n<tr><td><strong>bold</strong></td><td><code>code</code></td></tr>\n<tr><td><a href=\"https://example.com\">link</a></td><td><em>italic</em></td></tr>\n</tbody></table>"
        );
    }

    #[test]
    fn blockquote_becomes_callout() {
        assert_eq!(
            md_to_html("> note"),
            "<div class=\"callout\"><p>note</p></div>"
        );
    }

    #[test]
    fn yaml_front_matter_is_skipped() {
        let input = "---\ntitle: Test\n---\n# Hello\n";
        assert_eq!(md_to_html(input), "<h1 id=\"hello\">Hello</h1>");
    }

    #[test]
    fn horizontal_rule_is_ignored() {
        assert_eq!(md_to_html("---"), "");
    }

    #[test]
    fn horizontal_rule_variants_are_ignored() {
        assert_eq!(md_to_html("----"), "");
        assert_eq!(md_to_html("- - -"), "");
        assert_eq!(md_to_html("*****"), "");
        assert_eq!(md_to_html("____"), "");
        assert_eq!(md_to_html("--"), "<p>--</p>");
    }

    #[test]
    fn separator_only_first_table_line_is_skipped() {
        let input = "|---|---|\n| a | b |";
        assert_eq!(
            md_to_html(input),
            "<table><thead><tr><th>a</th><th>b</th></tr></thead><tbody>\n</tbody></table>"
        );
    }

    #[test]
    fn utf8_bom_is_ignored() {
        let input = "\u{feff}---\nlede: Hi\n---\n# Hello\n";
        assert_eq!(md_to_html(input), "<h1 id=\"hello\">Hello</h1>");
        assert_eq!(extract_lede(input), Some("Hi".to_string()));
    }

    #[test]
    fn special_characters_are_escaped() {
        assert_eq!(
            md_to_html("5 < 10 and 10 > 5"),
            "<p>5 &lt; 10 and 10 &gt; 5</p>"
        );
    }

    #[test]
    fn unclosed_code_block_is_flushed_at_eof() {
        let input = "```\nline\n";
        assert_eq!(md_to_html(input), "<pre><code>line\n</code></pre>");
    }

    #[test]
    fn mixed_list_switching() {
        let input = "- a\n1. b\n- c\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>a</li>\n</ul>\n<ol>\n<li>b</li>\n</ol>\n<ul>\n<li>c</li>\n</ul>"
        );
    }

    #[test]
    fn h3_heading() {
        assert_eq!(
            md_to_html("### Subsection"),
            "<h3 id=\"subsection\">Subsection</h3>"
        );
    }

    #[test]
    fn extract_lede_from_front_matter() {
        let input = "---\nlede: A short summary\n---\n# Hello\n";
        assert_eq!(extract_lede(input), Some("A short summary".to_string()));
    }

    #[test]
    fn no_lede_when_no_front_matter() {
        assert_eq!(extract_lede("# Hello\n"), None);
    }

    #[test]
    fn first_heading_becomes_the_title_and_leaves_the_body() {
        let (title, body) = split_title("---\nlede: x\n---\n# Hello\n\n## Next\n");
        assert_eq!(title.as_deref(), Some("Hello"));
        assert!(!body.contains("# Hello"));
        assert!(body.contains("## Next"));
    }

    #[test]
    fn heading_after_content_is_left_alone() {
        let (title, body) = split_title("Intro\n\n# Later\n");
        assert_eq!(title, None);
        assert!(body.contains("# Later"));
    }

    #[test]
    fn only_the_first_heading_is_the_title() {
        let (title, body) = split_title("\n\n# One\n\n# Two\n");
        assert_eq!(title.as_deref(), Some("One"));
        assert!(body.contains("# Two"));
    }

    #[test]
    fn svg_fence_is_treated_as_plain_code_block() {
        let input = "```svg\n<svg viewBox=\"0 0 100 20\"><rect x=\"5\" y=\"5\" width=\"90\" height=\"10\"/></svg>\n```";
        let output = md_to_html(input);
        assert!(output.contains("&lt;svg viewBox=&quot;0 0 100 20&quot;&gt;"));
        assert!(output.contains("&lt;/svg&gt;"));
        assert!(!output.contains("<svg"));
        assert!(!output.contains("diagram"));
    }

    #[test]
    fn fenced_code_block_still_escapes() {
        let input = "```html\n<div class=\"x\">5 < 10</div>\n```";
        let output = md_to_html(input);
        assert!(output.contains("&lt;div"));
        assert!(output.contains("&lt;"));
    }

    #[test]
    fn heading_anchor_uses_github_slugs_from_source_text() {
        assert_eq!(
            heading_anchor("1. What prompt injection is"),
            "1-what-prompt-injection-is"
        );
        assert_eq!(
            heading_anchor("5.10 Encoding and obfuscation"),
            "510-encoding-and-obfuscation"
        );
        assert_eq!(heading_anchor("What's new"), "whats-new");
        assert_eq!(
            heading_anchor("Using `foo()` and **bar** [link](https://example.com)"),
            "using-foo-and-bar-link"
        );
    }

    #[test]
    fn heading_anchor_preserves_an_explicit_anchor() {
        assert_eq!(heading_anchor("Foo <a id=\"custom\"></a>"), "custom");
        assert_eq!(heading_anchor("Foo <a name='spot'></a>"), "spot");
    }

    #[test]
    fn headings_carry_unique_ids_excluding_the_section_number() {
        let input = "## 1. Section\n\n## Dup\n\n## Dup\n\n### Dup\n";
        let output = md_to_html(input);
        assert!(output.contains("<h2 id=\"1-section\">"), "{}", output);
        assert!(output.contains("<h2 id=\"dup\">"), "{}", output);
        assert!(output.contains("<h2 id=\"dup-1\">"), "{}", output);
        assert!(output.contains("<h3 id=\"dup-2\">"), "{}", output);
    }

    #[test]
    fn nested_list_items_render_inside_the_parent_item() {
        let input = "- [5. The tricks](#5-the-tricks)\n  - [5.1 Overrides](#51-overrides)\n  - [5.2 Fake authority](#52-fake-authority)\n- [6. Next](#6-next)\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li><a href=\"#5-the-tricks\">5. The tricks</a>\n<ul>\n<li><a href=\"#51-overrides\">5.1 Overrides</a></li>\n<li><a href=\"#52-fake-authority\">5.2 Fake authority</a></li>\n</ul>\n</li>\n<li><a href=\"#6-next\">6. Next</a></li>\n</ul>"
        );
    }

    #[test]
    fn deeply_nested_and_ordered_lists() {
        let input = "1. a\n   1. b\n      - c\n   2. d\n2. e\n";
        assert_eq!(
            md_to_html(input),
            "<ol>\n<li>a\n<ol>\n<li>b\n<ul>\n<li>c</li>\n</ul>\n</li>\n<li>d</li>\n</ol>\n</li>\n<li>e</li>\n</ol>"
        );
    }

    #[test]
    fn every_contents_href_resolves_to_exactly_one_heading_id() {
        let input = "# Guide\n\n## Contents\n\n- [1. What prompt injection is](#1-what-prompt-injection-is)\n  - [5.1 Overrides and replacement instructions](#51-overrides-and-replacement-instructions)\n  - [5.2 Fake authority and role takeover](#52-fake-authority-and-role-takeover)\n\n## 1. What prompt injection is\n\n## 5. The tricks and the defense for each\n\n### 5.1 Overrides and replacement instructions\n\n### 5.2 Fake authority and role takeover\n\n### 5.1 Overrides and replacement instructions\n";
        let output = md_to_html(input);
        for href in [
            "1-what-prompt-injection-is",
            "51-overrides-and-replacement-instructions",
            "52-fake-authority-and-role-takeover",
        ] {
            assert_eq!(
                output.matches(&format!("id=\"{href}\"")).count(),
                1,
                "{}",
                output
            );
            assert!(output.contains(&format!("href=\"#{href}\"")), "{}", output);
        }
        // The repeated heading is deduplicated, so ids stay unique.
        assert!(output.contains("id=\"51-overrides-and-replacement-instructions-1\""));
    }

    #[test]
    fn heading_after_list_marker_renders_inside_the_item() {
        let input = "-   #### [chezhenkie/ytsumrizer](https://github.com/chezhenkie/ytsumrizer)\n\n    ytsumrizer - youtube summarizer downloader\n\n-   #### [chezhenkie/srt-subtitle-stripper](https://github.com/chezhenkie/srt-subtitle-stripper)\n\n    strips timecodes and de-duplicates srt files\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li><h4 id=\"chezhenkieytsumrizer\"><a href=\"https://github.com/chezhenkie/ytsumrizer\">chezhenkie/ytsumrizer</a></h4>\n<p>ytsumrizer - youtube summarizer downloader</p>\n</li>\n<li><h4 id=\"chezhenkiesrt-subtitle-stripper\"><a href=\"https://github.com/chezhenkie/srt-subtitle-stripper\">chezhenkie/srt-subtitle-stripper</a></h4>\n<p>strips timecodes and de-duplicates srt files</p>\n</li>\n</ul>"
        );
    }

    #[test]
    fn blank_lines_between_items_keep_one_list() {
        let input = "- a\n\n- b\n";
        assert_eq!(md_to_html(input), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
    }

    #[test]
    fn continuation_paragraphs_stay_inside_the_item() {
        let input = "- first\n\n  second paragraph kept in the item\n\n- next\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>first\n<p>second paragraph kept in the item</p>\n</li>\n<li>next</li>\n</ul>"
        );
    }

    #[test]
    fn heading_on_nested_bullet_renders_inside_the_child_item() {
        let input = "- parent\n  - #### child\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>parent\n<ul>\n<li><h4 id=\"child\">child</h4></li>\n</ul>\n</li>\n</ul>"
        );
    }

    #[test]
    fn atx_closing_hashes_are_stripped_from_text_and_slug() {
        assert_eq!(
            md_to_html("## Section One ##"),
            "<h2 id=\"section-one\"><span class=\"num\">1</span>Section One</h2>\n<div class=\"rule\"></div>"
        );
        assert_eq!(
            md_to_html("#### Trailing ##"),
            "<h4 id=\"trailing\">Trailing</h4>"
        );
        assert_eq!(
            md_to_html("### Title #hashtag"),
            "<h3 id=\"title-hashtag\">Title #hashtag</h3>"
        );
    }

    #[test]
    fn tilde_fences_and_longer_backtick_fences_keep_inner_markers() {
        assert_eq!(
            md_to_html("~~~python\ndef f():\n    return 1\n~~~"),
            "<pre><code class=\"language-python\">def f():\n    return 1</code></pre>"
        );
        let input = "````markdown\n```bash\necho hi\n```\n````";
        assert_eq!(
            md_to_html(input),
            "<pre><code class=\"language-markdown\">```bash\necho hi\n```</code></pre>"
        );
    }

    #[test]
    fn ordered_list_start_marker_forms_and_plus_bullets() {
        assert_eq!(
            md_to_html("5. fifth\n6. sixth"),
            "<ol start=\"5\">\n<li>fifth</li>\n<li>sixth</li>\n</ol>"
        );
        assert_eq!(
            md_to_html("1) one\n2) two"),
            "<ol>\n<li>one</li>\n<li>two</li>\n</ol>"
        );
        assert_eq!(
            md_to_html("+ plus\n+ more"),
            "<ul>\n<li>plus</li>\n<li>more</li>\n</ul>"
        );
    }

    #[test]
    fn task_list_items_render_checkboxes() {
        let input = "- [ ] todo\n- [x] done\n- [X] also done\n- [ ]nospace\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li><input type=\"checkbox\" disabled> todo</li>\n<li><input type=\"checkbox\" checked disabled> done</li>\n<li><input type=\"checkbox\" checked disabled> also done</li>\n<li>[ ]nospace</li>\n</ul>"
        );
    }

    #[test]
    fn tables_accept_missing_edge_pipes_escaped_pipes_and_alignment() {
        assert_eq!(
            md_to_html("Name | Value\n---- | -----\na | 1\n"),
            "<table><thead><tr><th>Name</th><th>Value</th></tr></thead><tbody>\n<tr><td>a</td><td>1</td></tr>\n</tbody></table>"
        );
        assert_eq!(
            md_to_html("| A | B\n|---|---|\n| 1 | 2\n"),
            "<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody>\n<tr><td>1</td><td>2</td></tr>\n</tbody></table>"
        );
        assert_eq!(
            md_to_html(
                "| Left | Center | Right |\n|:-----|:------:|------:|\n| a \\| b | c | **d** |\n"
            ),
            "<table><thead><tr><th align=\"left\">Left</th><th align=\"center\">Center</th><th align=\"right\">Right</th></tr></thead><tbody>\n<tr><td align=\"left\">a | b</td><td align=\"center\">c</td><td align=\"right\"><strong>d</strong></td></tr>\n</tbody></table>"
        );
    }

    #[test]
    fn lazy_continuation_lines_stay_in_the_list_item() {
        let input = "- first line\ncontinued lazily\nstill same item\n- second item\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>first line\ncontinued lazily\nstill same item</li>\n<li>second item</li>\n</ul>"
        );
    }

    #[test]
    fn changing_the_bullet_marker_starts_a_new_list() {
        assert_eq!(
            md_to_html("- dash\n* star\n+ plus\n"),
            "<ul>\n<li>dash</li>\n</ul>\n<ul>\n<li>star</li>\n</ul>\n<ul>\n<li>plus</li>\n</ul>"
        );
    }

    #[test]
    fn leading_horizontal_rule_is_not_swallowed_as_front_matter() {
        let input = "---\n\nIntro paragraph.\n\n---\n\nAfter.\n";
        assert_eq!(md_to_html(input), "<p>Intro paragraph.</p>\n<p>After.</p>");
        assert_eq!(split_title(input).0, None);
        assert_eq!(extract_lede(input), None);
    }

    #[test]
    fn multiline_blockquotes_form_one_callout() {
        assert_eq!(
            md_to_html("> first line\n> second line\n>\n> second paragraph"),
            "<div class=\"callout\"><p>first line\nsecond line</p><p>second paragraph</p></div>"
        );
    }

    #[test]
    fn indented_code_blocks_render_as_code() {
        let input = "Intro:\n\n    let x = 1;\n    let y = *2*;\n\nAfter.\n";
        assert_eq!(
            md_to_html(input),
            "<p>Intro:</p>\n<pre><code>let x = 1;\nlet y = *2*;</code></pre>\n<p>After.</p>"
        );
    }

    #[test]
    fn setext_headings() {
        assert_eq!(
            md_to_html("My Heading\n=========="),
            "<h1 id=\"my-heading\">My Heading</h1>"
        );
        assert_eq!(
            md_to_html("Sub heading\n-----------"),
            "<h2 id=\"sub-heading\"><span class=\"num\">1</span>Sub heading</h2>\n<div class=\"rule\"></div>"
        );
    }

    #[test]
    fn nested_list_after_a_blank_line_keeps_all_items() {
        let input = "- a\n  - b\n\n  - c\n- d\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>a\n<ul>\n<li>b</li>\n<li>c</li>\n</ul>\n</li>\n<li>d</li>\n</ul>"
        );
    }

    #[test]
    fn soft_wrapped_lines_in_a_list_item_form_one_paragraph() {
        let input = "- first line\n  second line\n- next\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>first line\nsecond line</li>\n<li>next</li>\n</ul>"
        );
    }

    #[test]
    fn fenced_code_inside_a_list_item_stays_in_the_item() {
        let input = "- example\n\n  ```python\n  x = 1\n  ```\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>example\n<pre><code class=\"language-python\">x = 1</code></pre>\n</li>\n</ul>"
        );
    }

    #[test]
    fn front_matter_needs_yaml_shaped_lines() {
        let input = "---\nhttps://example.com\n---\nBody\n";
        assert_eq!(
            md_to_html(input),
            "<h2 id=\"httpsexamplecom\"><span class=\"num\">1</span>https://example.com</h2>\n<div class=\"rule\"></div>\n<p>Body</p>"
        );
        assert_eq!(split_title(input).0, None);
        assert_eq!(extract_lede(input), None);

        let prose = "---\nplain line\ntitle: Test\n---\nBody\n";
        assert!(md_to_html(prose).starts_with("<p>plain line</p>"));

        let valid = "---\n# comment\ntags:\n  - one\nlede: Hi\n---\nBody\n";
        assert_eq!(extract_lede(valid), Some("Hi".to_string()));
        assert_eq!(md_to_html(valid), "<p>Body</p>");
    }

    #[test]
    fn crlf_fenced_code_has_no_carriage_returns() {
        let input = "```rust\r\nlet x = 1;\r\n```\r\n";
        assert_eq!(
            md_to_html(input),
            "<pre><code class=\"language-rust\">let x = 1;</code></pre>"
        );
    }

    #[test]
    fn escaped_backslash_before_a_pipe_splits_the_table_cell() {
        assert_eq!(
            md_to_html("| x \\\\| y | z |\n|---|---|---|\n"),
            "<table><thead><tr><th>x \\</th><th>y</th><th>z</th></tr></thead><tbody>\n</tbody></table>"
        );
    }

    #[test]
    fn escaped_brackets_are_not_task_checkboxes() {
        let input = "- \\[ \\] not a task\n- \\[x\\] nope\n- &#91; &#93; entity\n";
        assert_eq!(
            md_to_html(input),
            "<ul>\n<li>[ ] not a task</li>\n<li>[x] nope</li>\n<li>[ ] entity</li>\n</ul>"
        );
    }

    #[test]
    fn heading_anchors_strip_underscore_emphasis_and_ignore_code_span_anchors() {
        assert_eq!(heading_anchor("_Demo_ Heading"), "demo-heading");
        assert_eq!(heading_anchor("foo_bar heading"), "foo_bar-heading");
        assert_eq!(
            heading_anchor("Use `foo <a id=\"x\">` here"),
            "use-foo-a-idx-here"
        );
        assert_eq!(heading_anchor("Label ``a ` b`` here"), "label-a--b-here");
    }

    #[test]
    fn heading_anchors_match_rendered_link_forms() {
        assert_eq!(heading_anchor("[](https://example.com)"), "httpsexamplecom");
        assert_eq!(heading_anchor("[text][ref]"), "textref");
        assert_eq!(heading_anchor("[text](https://example.com)"), "text");
        assert_eq!(heading_anchor("![alt](i.png)"), "alt");
        assert_eq!(heading_anchor("![](i.png)"), "heading");
    }

    #[test]
    fn deep_nested_lists_balance_tags_without_recursion() {
        let depth = 500usize;
        let mut input = String::new();
        for level in 0..depth {
            for _ in 0..level * 2 {
                input.push(' ');
            }
            input.push_str("- x\n");
        }
        let output = md_to_html(&input);
        assert_eq!(output.matches("<li>").count(), depth);
        assert_eq!(output.matches("</li>").count(), depth);
        assert_eq!(output.matches("<ul>").count(), depth);
        assert_eq!(output.matches("</ul>").count(), depth);
        assert_eq!(output.matches("<li>x").count(), depth);
        assert!(output.starts_with("<ul>\n<li>x\n<ul>\n<li>x\n"));
        assert!(output.ends_with("</li>\n</ul>"));
    }
}
