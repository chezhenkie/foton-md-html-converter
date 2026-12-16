pub const CONTENT_CSS: &str = r#"*{box-sizing:border-box}
.wrap{max-width:990px;margin:0 auto;padding:64px 32px 96px}
header{border-top:3px solid var(--accent);padding-top:28px;margin-bottom:8px;transition:border-color .25s}
.kicker{font-family:var(--font-ui);font-size:calc(12px * var(--mock-scale));letter-spacing:.22em;text-transform:uppercase;color:var(--page-muted);margin:0 0 14px;transition:color .25s}
h1{font-size:calc(38px * var(--mock-scale));font-weight:var(--mock-weight);line-height:1.2;color:var(--page-ink);margin:0 0 12px;letter-spacing:-.01em;transition:color .25s}
h1 em{font-style:italic;color:var(--accent);transition:color .25s}
.lede{font-family:var(--font-serif);font-size:calc(18px * var(--mock-scale));line-height:1.5;color:var(--accent);margin:0 0 4px;font-style:italic;transition:color .25s}
.lede small{display:block;font-style:normal;font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));color:var(--page-muted);margin-top:10px;transition:color .25s}
h2{font-size:calc(26px * var(--mock-scale));font-weight:var(--mock-weight);color:var(--page-ink);margin:56px 0 6px;letter-spacing:-.01em;transition:color .25s}
h2 .num{font-family:var(--font-ui);font-size:calc(14px * var(--mock-scale));color:var(--accent);vertical-align:super;margin-right:8px;transition:color .25s}
h2+.rule{height:1px;background:var(--page-line);margin:0 0 22px;transition:background .25s}
h3{font-weight:var(--mock-weight-strong);color:var(--page-ink);font-size:calc(19px * var(--mock-scale));margin:26px 0 6px;transition:color .25s}
h1,h2,h3,h4,h5,h6{scroll-margin-top:36px}
p{margin:0 0 16px}
em{font-family:var(--font-serif);color:var(--accent);transition:color .25s}
strong{color:var(--accent);font-weight:var(--mock-weight-strong);transition:color .25s}
table{width:100%;border-collapse:collapse;margin:20px 0 28px;background:var(--card);border:1px solid var(--page-line);transition:background .25s,border-color .25s}
th,td{text-align:left;padding:10px 14px;vertical-align:top}
th{font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));letter-spacing:.04em;text-transform:uppercase;color:var(--page-muted);background:var(--card);border-bottom:2px solid var(--accent);font-weight:var(--mock-weight-strong);transition:background .25s,color .25s,border-color .25s}
td{font-family:var(--font-ui);font-size:calc(14.5px * var(--mock-scale));border-bottom:1px solid var(--page-line);color:var(--page-ink);transition:background .25s,border-color .25s,color .25s}
table em{font-family:inherit}
tr:last-child td{border-bottom:none}
.callout{border-left:4px solid var(--accent);background:var(--card);padding:16px 20px;margin:22px 0;font-family:var(--font-serif);font-style:italic;color:var(--page-muted);transition:background .25s,border-color .25s,color .25s}
.callout strong{font-family:var(--font-ui);font-style:normal}
ul,ol{margin:0 0 18px;padding-left:26px}
li{margin:0 0 8px}
li::marker{color:var(--accent)}
code{font-family:var(--font-mono);font-size:calc(13px * var(--mock-scale));background:transparent;color:var(--page-ink);border:1px solid var(--page-line);padding:1px 5px;border-radius:3px;transition:background .25s,color .25s,border-color .25s}
pre{background:var(--card);color:var(--page-ink);border:1px solid var(--page-line);padding:16px 20px;border-radius:4px;overflow-x:auto;margin:18px 0 24px;font-family:var(--font-mono);font-size:calc(13px * var(--mock-scale));line-height:1.6;transition:background .25s,color .25s,border-color .25s}
pre code{background:none;color:inherit;border:0;padding:0}
@media(max-width:620px){.wrap{padding:66px 18px 72px}h1{font-size:calc(28px * var(--mock-scale))}}"#;

#[cfg(test)]
mod tests {
    use super::CONTENT_CSS;

    #[test]
    fn table_and_code_text_never_take_the_serif_face() {
        assert!(CONTENT_CSS.contains("th{font-family:var(--font-ui);"));
        assert!(CONTENT_CSS.contains("td{font-family:var(--font-ui);"));
        assert!(CONTENT_CSS.contains("table em{font-family:inherit}"));
        assert!(CONTENT_CSS.contains("code{font-family:var(--font-mono);"));
        assert!(CONTENT_CSS.contains(
            "font-family:var(--font-mono);font-size:calc(13px * var(--mock-scale));line-height:1.6"
        ));
    }

    #[test]
    fn header_rule_is_three_pixels_and_typography_scales() {
        assert!(CONTENT_CSS.contains("header{border-top:3px solid var(--accent);"));
        assert!(!CONTENT_CSS.contains("border-top:6px"));
        for size in [
            "h1{font-size:calc(38px * var(--mock-scale));",
            "h2{font-size:calc(26px * var(--mock-scale));",
            "h2 .num{font-family:var(--font-ui);font-size:calc(14px * var(--mock-scale));",
            "h3{font-weight:var(--mock-weight-strong);color:var(--page-ink);font-size:calc(19px * var(--mock-scale));",
            ".kicker{font-family:var(--font-ui);font-size:calc(12px * var(--mock-scale));",
            ".lede{font-family:var(--font-serif);font-size:calc(18px * var(--mock-scale));",
            ".lede small{display:block;font-style:normal;font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));",
            "th{font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));",
            "td{font-family:var(--font-ui);font-size:calc(14.5px * var(--mock-scale));",
            "h1{font-size:calc(28px * var(--mock-scale))",
        ] {
            assert!(CONTENT_CSS.contains(size), "missing {size}");
        }
        assert!(
            CONTENT_CSS
                .contains("strong{color:var(--accent);font-weight:var(--mock-weight-strong);")
        );
        assert!(CONTENT_CSS.contains("th{font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));letter-spacing:.04em;text-transform:uppercase;color:var(--page-muted);background:var(--card);border-bottom:2px solid var(--accent);font-weight:var(--mock-weight-strong);"));
    }
}
