use super::inline::{escape_html, inline, plain_text};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.+)$").unwrap());
static OL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\.\s+(.+)$").unwrap());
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

// The id for a heading: an explicit id or name attribute in the source
// heading wins, otherwise the GitHub slug of its plain text.
pub fn heading_anchor(raw: &str) -> String {
    if let Some(caps) = ANCHOR_ATTR_RE.captures(raw) {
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
    content: &'a str,
}

struct ListRun {
    ordered: bool,
    items: Vec<ListItemOut>,
}

struct ListItemOut {
    content: String,
    children: Vec<ListRun>,
}

fn indent_columns(line: &str) -> usize {
    let mut col = 0;
    for ch in line.chars() {
        match ch {
            ' ' => col += 1,
            '\t' => col += 4 - (col % 4),
            _ => break,
        }
    }
    col
}

fn parse_list_item(line: &str) -> Option<ListItem<'_>> {
    let trimmed = line.trim();
    if trimmed.is_empty() || is_hr(trimmed) {
        return None;
    }
    let indent = indent_columns(line);
    let first = trimmed.chars().next()?;
    if first == '-' || first == '*' {
        let rest = &trimmed[first.len_utf8()..];
        if rest.chars().next().is_some_and(|c| c == ' ' || c == '\t') {
            return Some(ListItem {
                indent,
                ordered: false,
                content: rest.trim_start(),
            });
        }
        return None;
    }
    let caps = OL_RE.captures(trimmed)?;
    Some(ListItem {
        indent,
        ordered: true,
        content: caps.get(2).unwrap().as_str(),
    })
}

fn merge_runs(into: &mut Vec<ListRun>, more: Vec<ListRun>) {
    for run in more {
        if matches!(into.last(), Some(last) if last.ordered == run.ordered) {
            into.last_mut().unwrap().items.extend(run.items);
        } else {
            into.push(run);
        }
    }
}

// Group flat items by indent relative to the enclosing level: a deeper
// indent nests under the previous item, a shallower one returns to the
// enclosing level. Runs switch type where the marker kind changes.
fn build_runs(items: &[ListItem], pos: &mut usize, mut base: usize) -> Vec<ListRun> {
    let mut runs: Vec<ListRun> = Vec::new();
    while *pos < items.len() {
        let item = &items[*pos];
        if item.indent < base {
            break;
        }
        if item.indent > base {
            if let Some(last) = runs.last_mut().and_then(|run| run.items.last_mut()) {
                let children = build_runs(items, pos, item.indent);
                merge_runs(&mut last.children, children);
            } else {
                base = item.indent;
            }
            continue;
        }
        let ordered = item.ordered;
        let content = inline(item.content);
        *pos += 1;
        if !matches!(runs.last(), Some(run) if run.ordered == ordered) {
            runs.push(ListRun {
                ordered,
                items: Vec::new(),
            });
        }
        runs.last_mut().unwrap().items.push(ListItemOut {
            content,
            children: Vec::new(),
        });
    }
    runs
}

fn render_runs(runs: &[ListRun]) -> String {
    let mut out = String::new();
    for (index, run) in runs.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(if run.ordered { "<ol>" } else { "<ul>" });
        for item in &run.items {
            out.push('\n');
            out.push_str("<li>");
            out.push_str(&item.content);
            if item.children.is_empty() {
                out.push_str("</li>");
            } else {
                out.push('\n');
                out.push_str(&render_runs(&item.children));
                out.push_str("\n</li>");
            }
        }
        out.push('\n');
        out.push_str(if run.ordered { "</ol>" } else { "</ul>" });
    }
    out
}

fn close_table(html: &mut String, in_table: &mut bool) {
    if *in_table {
        begin_line(html);
        html.push_str("</tbody></table>");
        *in_table = false;
    }
}

fn flush_code_block(html: &mut String, code_buf: &[&str], code_lang: &str) {
    begin_line(html);
    html.push_str("<pre><code");
    if !code_lang.is_empty() {
        html.push_str(" class=\"language-");
        html.push_str(&escape_html(code_lang));
        html.push('"');
    }
    html.push('>');
    html.push_str(&escape_html(&code_buf.join("\n")));
    html.push_str("</code></pre>");
}

// The first non-empty block after front matter, when it is a level-one
// heading, is the document title. It is removed from the body so the heading
// is not rendered twice.
pub fn split_title(md: &str) -> (Option<String>, String) {
    let md = strip_bom(md);
    let mut lines: Vec<&str> = md.split('\n').collect();
    let mut i = 0;
    if lines.first().is_some_and(|line| is_front_matter_open(line)) {
        i = 1;
        while i < lines.len() {
            let end = lines[i].trim() == "---";
            i += 1;
            if end {
                break;
            }
        }
    }
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    if i < lines.len()
        && let Some(rest) = lines[i].trim_start().strip_prefix("# ")
    {
        let title = rest.trim();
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
    let lines: Vec<&str> = md.split('\n').collect();
    if !lines.first().is_some_and(|line| is_front_matter_open(line)) {
        return None;
    }
    for line in lines.iter().skip(1) {
        let line = line.trim();
        if line == "---" {
            break;
        }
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
    let lines: Vec<&str> = md.split('\n').collect();
    let mut html = String::with_capacity(md.len());
    let mut i = 0;

    if lines.first().is_some_and(|line| is_front_matter_open(line)) {
        for (j, line) in lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                i = j + 1;
                break;
            }
        }
    }

    let mut in_code = false;
    let mut in_table = false;
    let mut code_buf: Vec<&str> = Vec::new();
    let mut code_lang = String::new();
    let mut section_num = 0u32;

    while i < lines.len() {
        let line = lines[i];

        if line.trim().starts_with("```") {
            if !in_code {
                close_table(&mut html, &mut in_table);
                in_code = true;
                code_lang = line.trim()[3..].trim().to_string();
                code_buf.clear();
            } else {
                flush_code_block(&mut html, &code_buf, &code_lang);
                in_code = false;
                code_lang.clear();
            }
            i += 1;
            continue;
        }

        if in_code {
            code_buf.push(line);
            i += 1;
            continue;
        }

        let stripped = line.trim();

        if stripped.is_empty() {
            close_table(&mut html, &mut in_table);
            i += 1;
            continue;
        }

        if is_hr(stripped) {
            close_table(&mut html, &mut in_table);
            i += 1;
            continue;
        }

        if let Some(caps) = HEADING_RE.captures(stripped) {
            close_table(&mut html, &mut in_table);
            let level = caps.get(1).unwrap().as_str().len();
            let raw = caps.get(2).unwrap().as_str();
            let anchor = escape_html(&unique_anchor(&heading_anchor(raw), used_ids));
            let content = inline(raw);

            begin_line(&mut html);
            if level == 2 {
                section_num += 1;
                html.push_str("<h2 id=\"");
                html.push_str(&anchor);
                html.push_str("\"><span class=\"num\">");
                html.push_str(section_num.to_string().as_str());
                html.push_str("</span>");
                html.push_str(&content);
                html.push_str("</h2>");
                begin_line(&mut html);
                html.push_str("<div class=\"rule\"></div>");
            } else if level == 3 {
                html.push_str("<h3 id=\"");
                html.push_str(&anchor);
                html.push_str("\">");
                html.push_str(&content);
                html.push_str("</h3>");
            } else {
                let lvl = level.to_string();
                html.push_str("<h");
                html.push_str(&lvl);
                html.push_str(" id=\"");
                html.push_str(&anchor);
                html.push_str("\">");
                html.push_str(&content);
                html.push_str("</h");
                html.push_str(&lvl);
                html.push('>');
            }
            i += 1;
            continue;
        }

        if stripped.contains('|') && stripped.starts_with('|') {
            let cells: Vec<&str> = stripped
                .split('|')
                .skip(1)
                .take(stripped.matches('|').count() - 1)
                .map(|s| s.trim())
                .collect();

            if in_table && cells.iter().all(|c| SEP_RE.is_match(c)) {
                i += 1;
                continue;
            }

            if !in_table {
                if cells.iter().all(|c| SEP_RE.is_match(c)) {
                    i += 1;
                    continue;
                }
                in_table = true;
                begin_line(&mut html);
                html.push_str("<table><thead><tr>");
                for c in &cells {
                    html.push_str("<th>");
                    html.push_str(&inline(c));
                    html.push_str("</th>");
                }
                html.push_str("</tr></thead><tbody>");
            } else {
                begin_line(&mut html);
                html.push_str("<tr>");
                for c in &cells {
                    html.push_str("<td>");
                    html.push_str(&inline(c));
                    html.push_str("</td>");
                }
                html.push_str("</tr>");
            }
            i += 1;
            continue;
        } else {
            close_table(&mut html, &mut in_table);
        }

        if stripped.starts_with('>') {
            let content = inline(stripped.trim_start_matches('>').trim());
            begin_line(&mut html);
            html.push_str("<div class=\"callout\"><p>");
            html.push_str(&content);
            html.push_str("</p></div>");
            i += 1;
            continue;
        }

        if parse_list_item(line).is_some() {
            let mut items: Vec<ListItem<'_>> = Vec::new();
            while i < lines.len() {
                let Some(item) = parse_list_item(lines[i]) else {
                    break;
                };
                items.push(item);
                i += 1;
            }
            let base = items.first().map(|item| item.indent).unwrap_or(0);
            let mut pos = 0;
            let runs = build_runs(&items, &mut pos, base);
            begin_line(&mut html);
            html.push_str(&render_runs(&runs));
            continue;
        }

        let content = inline(stripped);
        begin_line(&mut html);
        html.push_str("<p>");
        html.push_str(&content);
        html.push_str("</p>");
        i += 1;
    }

    close_table(&mut html, &mut in_table);

    if in_code {
        flush_code_block(&mut html, &code_buf, &code_lang);
    }

    html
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
}
