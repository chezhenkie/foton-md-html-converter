use std::sync::LazyLock;

const GEIST_WOFF2: &[u8] = include_bytes!("../assets/fonts/Geist[wght].woff2");
const GEIST_MONO_WOFF2: &[u8] = include_bytes!("../assets/fonts/GeistMono[wght].woff2");

const THEME_BASE: &str = r##":root{
  color-scheme:only light;
  --page-bg:#F3F3F1;
  --page-ink:#20242A;
  --page-muted:#4E545C;
  --page-line:#C9CCD1;
  --card:#FFFFFF;
  --accent:#9A6400;
  --pick-ink:#000000;
  --tb-ink:#4E545C;
  --tb-line:#C9CCD1;
  --thumb:#CBCBCB;
  --thumb-line:#888888;
  --font-serif:Georgia,'Times New Roman',serif;
  --font-ui:"Geist",ui-sans-serif,system-ui,sans-serif;
  --font-mono:"Geist Mono",ui-monospace,SFMono-Regular,"Roboto Mono",Menlo,Consolas,monospace;
  --mock-weight:400;
  --mock-weight-strong:600;
  --mock-scale:1;
}
html[data-theme="dark"]{
  color-scheme:only dark;
  --page-bg:#0C192E;
  --page-ink:#C9C9C9;
  --page-muted:#999999;
  --page-line:#737373;
  --card:#143231;
  --accent:#4FD1C5;
  --pick-ink:#000000;
  --tb-ink:#999999;
  --tb-line:#737373;
  --thumb:#2E2E2E;
  --thumb-line:#777777;
}
[data-os="windows"]{--font-serif:Georgia,"Times New Roman",serif}
[data-os="mac"]{--font-serif:"New York","Times New Roman",Times,serif}
[data-os="ios"]{--font-serif:"New York",Georgia,"Times New Roman",serif}
[data-os="android"]{--font-serif:"Noto Serif",serif}
[data-os="linux"]{--font-serif:"Liberation Serif","Noto Serif",serif}
body{
  margin:0;
  background:var(--page-bg);
  color:var(--page-ink);
  font-family:var(--font-ui);
  font-weight:var(--mock-weight);
  font-size:calc(16px * var(--mock-scale));
  line-height:1.6;
  transition:background .25s,color .25s;
}
[data-font="serif"] body{font-family:var(--font-serif)}
h1,h2,h3,h4,h5,h6{
  color:var(--page-ink);
  font-family:inherit;
  font-weight:var(--mock-weight);
  line-height:1.3;
  margin:0 0 .5em;
  transition:color .25s;
}
a{color:var(--accent);text-decoration:none;transition:color .2s}
a:hover{text-decoration:underline}
@media(prefers-reduced-motion:reduce){*{transition:none!important}}
@media print{
  @page{margin:12mm}
  #tb{display:none}
  .wrap{max-width:none!important;padding:0!important}
  header,table,pre,.callout,.kicker,.lede,.rule{break-inside:avoid}
}"##;

// Base64 with 600-character lines joined by CSS string continuations so every
// source and generated line stays under 700 columns.
fn base64_wrapped(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const WIDTH: usize = 600;
    fn put(out: &mut String, col: &mut usize, ch: char) {
        if *col == WIDTH {
            out.push('\\');
            out.push('\n');
            *col = 0;
        }
        out.push(ch);
        *col += 1;
    }
    let quarters = data.len().div_ceil(3);
    let mut out = String::with_capacity(quarters * 4 + quarters / (WIDTH / 4) * 2);
    let mut col = 0usize;
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        put(
            &mut out,
            &mut col,
            ALPHABET[((n >> 18) & 63) as usize] as char,
        );
        put(
            &mut out,
            &mut col,
            ALPHABET[((n >> 12) & 63) as usize] as char,
        );
        let third = if chunk.len() > 1 {
            ALPHABET[((n >> 6) & 63) as usize] as char
        } else {
            '='
        };
        put(&mut out, &mut col, third);
        let fourth = if chunk.len() > 2 {
            ALPHABET[(n & 63) as usize] as char
        } else {
            '='
        };
        put(&mut out, &mut col, fourth);
    }
    out
}

pub static THEME_CSS: LazyLock<String> = LazyLock::new(|| {
    let geist = base64_wrapped(GEIST_WOFF2);
    let geist_mono = base64_wrapped(GEIST_MONO_WOFF2);
    let mut css = String::with_capacity(geist.len() + geist_mono.len() + THEME_BASE.len() + 420);
    css.push_str("@font-face{\n  font-family:\"Geist\";\n  src:url(\"data:font/woff2;base64,");
    css.push_str(&geist);
    css.push_str("\") format(\"woff2\");\n  font-weight:100 900;\n  font-style:normal;\n  font-display:swap;\n}\n");
    css.push_str("@font-face{\n  font-family:\"Geist Mono\";\n  src:url(\"data:font/woff2;base64,");
    css.push_str(&geist_mono);
    css.push_str("\") format(\"woff2\");\n  font-weight:100 900;\n  font-style:normal;\n  font-display:swap;\n}\n");
    css.push_str(THEME_BASE);
    css
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_are_embedded_woff2_data_uris() {
        let css = THEME_CSS.as_str();
        assert!(css.contains(
            "@font-face{\n  font-family:\"Geist\";\n  src:url(\"data:font/woff2;base64,"
        ));
        assert!(css.contains(
            "@font-face{\n  font-family:\"Geist Mono\";\n  src:url(\"data:font/woff2;base64,"
        ));
        assert_eq!(css.matches("font-weight:100 900").count(), 2);
        assert_eq!(css.matches("font-display:swap").count(), 2);
        assert!(!css.contains("Italic"));
        assert!(!css.contains("http://") && !css.contains("https://"));
    }

    #[test]
    fn embedded_fonts_keep_lines_under_seven_hundred_columns() {
        let css = THEME_CSS.as_str();
        assert_eq!(base64_wrapped(b"Man").as_str(), "TWFu");
        assert_eq!(base64_wrapped(b"Ma").as_str(), "TWE=");
        assert_eq!(base64_wrapped(b"M").as_str(), "TQ==");
        let enc = base64_wrapped(&[0u8; 500]);
        assert!(enc.contains("\\\n"));
        assert!(css.lines().all(|line| line.chars().count() < 700));
    }

    #[test]
    fn geist_stacks_and_os_serif_stacks_are_preserved() {
        let css = THEME_CSS.as_str();
        assert!(css.contains("--font-ui:\"Geist\",ui-sans-serif,system-ui,sans-serif;"));
        assert!(css.contains(
            "--font-mono:\"Geist Mono\",ui-monospace,SFMono-Regular,\"Roboto Mono\",Menlo,Consolas,monospace;"
        ));
        assert!(
            css.contains("[data-os=\"windows\"]{--font-serif:Georgia,\"Times New Roman\",serif}")
        );
        assert!(css.contains(
            "[data-os=\"mac\"]{--font-serif:\"New York\",\"Times New Roman\",Times,serif}"
        ));
        assert!(css.contains(
            "[data-os=\"ios\"]{--font-serif:\"New York\",Georgia,\"Times New Roman\",serif}"
        ));
        assert!(css.contains("[data-os=\"android\"]{--font-serif:\"Noto Serif\",serif}"));
        assert!(css.contains(
            "[data-os=\"linux\"]{--font-serif:\"Liberation Serif\",\"Noto Serif\",serif}"
        ));
    }

    #[test]
    fn typography_vars_scale_content_and_print_css_is_layout_only() {
        let css = THEME_CSS.as_str();
        assert!(css.contains("--mock-weight:400;"));
        assert!(css.contains("--mock-weight-strong:600;"));
        assert!(css.contains("--mock-scale:1;"));
        assert!(css.contains("font-weight:var(--mock-weight);"));
        assert!(css.contains("font-size:calc(16px * var(--mock-scale));"));
        assert!(!css.contains("--print-bg"));
        assert!(!css.contains("--print-ink"));
        assert!(!css.contains("data-print"));
        assert!(css.contains("@media print{\n  @page{margin:12mm}\n  #tb{display:none}\n  .wrap{max-width:none!important;padding:0!important}"));
        assert!(css.contains("header,table,pre,.callout,.kicker,.lede,.rule{break-inside:avoid}"));
        assert!(!css.contains("print-color-adjust"));
        assert!(!css.contains("hr{border:none;"));
        assert!(!css.contains("var(--line)"));
        assert!(css.contains("color-scheme:only light;"));
        assert!(css.contains("color-scheme:only dark;"));
        assert!(!css.contains("color-scheme:light;"));
        assert!(!css.contains("color-scheme:dark;"));
        assert!(!css.contains("color-scheme:light!important"));
        assert!(!css.contains("--mock-weight:calc") && !css.contains("--mock-scale:calc"));
    }
}
