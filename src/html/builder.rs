use super::toolbar::TOOLBAR_HTML;
use crate::css;
use crate::js;
use crate::parser::inline::{escape_html, inline};
use std::sync::LazyLock;

// Page shell: the constant ~230KB of CSS/JS (mostly the two embedded WOFF2
// data URIs) is assembled ONCE per process here. build_page only splices
// title, header, and body into the prebuilt chunks, so per-file cost is a
// single sized allocation plus push_str copies.
const PAGE_PRE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="darkreader-lock" content="">
<title>"#;

const PAGE_MID: &str = r#"  </header>
  <main>
"#;

const FONT_NOTICE: &str = "<!-- Geist and Geist Mono fonts: Copyright 2026 The Geist Project Authors (https://github.com/vercel/geist-font), SIL Open Font License 1.1 (https://openfontlicense.org). -->\n";

static PAGE_HEAD_REST: LazyLock<String> = LazyLock::new(|| {
    format!(
        r#"</title>
{notice}<style>
{}
{}
{}
</style>
<script>{}</script>
<script>{}</script>
</head>
<body>
{}
<div class="wrap">
  <header>
    "#,
        css::TOOLBAR_CSS,
        css::THEME_CSS.as_str(),
        css::CONTENT_CSS,
        js::OS_DETECT_JS,
        js::THEME_BOOT_JS,
        TOOLBAR_HTML,
        notice = FONT_NOTICE
    )
});

static PAGE_TAIL: LazyLock<String> = LazyLock::new(|| {
    format!(
        r#"
  </main>
</div>
<script>{}</script>
<script>{}</script>
<script>{}</script>
<script>{}</script>
</body>
</html>"#,
        js::THEME_ENGINE_JS,
        js::LINK_STATE_JS,
        js::MENUBAR_JS,
        js::INIT_JS
    )
});

pub fn build_page(
    title: &str,
    heading: Option<&str>,
    lede: &str,
    body_html: &str,
    kicker: Option<&str>,
) -> String {
    let title = escape_html(title);
    let kicker_html = kicker
        .filter(|k| !k.is_empty())
        .map(|k| format!("<p class=\"kicker\">{}</p>\n", escape_html(k)))
        .unwrap_or_default();
    let lede_html = if lede.is_empty() {
        String::new()
    } else {
        format!("<p class=\"lede\">{}</p>\n", escape_html(lede))
    };
    let heading_html = heading
        .map(|h| {
            let anchor = escape_html(&crate::parser::markdown::heading_anchor(h));
            format!("<h1 id=\"{anchor}\">{}</h1>\n", inline(h))
        })
        .unwrap_or_default();

    let header_html = format!("{}{}{}", kicker_html, lede_html, heading_html);

    let mut page = String::with_capacity(
        PAGE_PRE.len()
            + title.len()
            + PAGE_HEAD_REST.len()
            + header_html.len()
            + PAGE_MID.len()
            + body_html.len()
            + PAGE_TAIL.len(),
    );
    page.push_str(PAGE_PRE);
    page.push_str(&title);
    page.push_str(&PAGE_HEAD_REST);
    page.push_str(&header_html);
    page.push_str(PAGE_MID);
    page.push_str(body_html);
    page.push_str(&PAGE_TAIL);
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_tag_and_kicker_are_escaped() {
        let page = build_page("a&b<title>", None, "", "", Some("k<i>cker & co"));
        assert!(page.contains("<title>a&amp;b&lt;title&gt;</title>"));
        assert!(page.contains("<p class=\"kicker\">k&lt;i&gt;cker &amp; co</p>"));
    }

    #[test]
    fn heading_is_rendered_inline_and_escaped() {
        let page = build_page("T", Some("a <b> **bold**"), "", "", None);
        assert!(page.contains("<h1 id=\"a--bold\">a &lt;b&gt; <strong>bold</strong></h1>"));
    }

    #[test]
    fn empty_kicker_and_lede_are_omitted() {
        let page = build_page("T", None, "", "<p>x</p>", None);
        assert!(!page.contains("class=\"kicker\""));
        assert!(!page.contains("class=\"lede\""));
        let page = build_page("T", None, "", "<p>x</p>", Some(""));
        assert!(!page.contains("class=\"kicker\""));
    }

    #[test]
    fn no_heading_is_injected_from_the_file_name() {
        let page = build_page("file-name", None, "", "<h1>Mine</h1>", Some("K"));
        assert_eq!(page.matches("<h1>").count(), 1);
        assert!(page.contains("<h1>Mine</h1>"));
        assert!(!page.contains("file-name</h1>"));
    }

    #[test]
    fn page_carries_theme_query_state() {
        let page = build_page("T", None, "", "", None);
        assert!(page.contains("var p=/[?&]mode=(dark|light)"));
        assert!(page.contains("function readParams"));
        assert!(page.contains("function syncLinks"));
        assert!(page.contains("path+pickQuery(state)+'&via=1'+hash"));
        assert!(page.contains("'&bold='+state.bold+'&size='+state.size"));
        assert!(js::MENUBAR_JS.contains("if(opts.manual)manual=true"));
    }

    #[test]
    fn page_carries_embedded_geist_fonts_and_concise_ofl_notice() {
        let page = build_page("T", None, "", "", None);
        assert!(page.contains(FONT_NOTICE));
        assert!(page.contains("SIL Open Font License 1.1"));
        assert!(page.contains(
            "@font-face{\n  font-family:\"Geist\";\n  src:url(\"data:font/woff2;base64,"
        ));
        assert!(page.contains(
            "@font-face{\n  font-family:\"Geist Mono\";\n  src:url(\"data:font/woff2;base64,"
        ));
        assert_eq!(page.matches("data:font/woff2;base64,").count(), 2);
        assert!(!page.contains("fonts.googleapis.com"));
        assert!(page.contains("--font-ui:\"Geist\",ui-sans-serif,system-ui,sans-serif;"));
        assert!(page.contains("border-top:3px solid var(--accent)"));
        assert!(page.contains("height:21px;padding:0 8px;"));
        assert!(page.contains("id=\"theme-menu\""));
        assert!(page.contains("id=\"adjust-panel\""));
        assert!(page.contains("id=\"print\" type=\"button\" role=\"menuitemradio\" aria-checked=\"false\" data-mode=\"light\" data-name=\"print\""));
    }

    #[test]
    fn page_opts_out_of_forced_dark_plugins() {
        let page = build_page("T", None, "", "", None);
        assert!(page.contains("<meta name=\"color-scheme\" content=\"light dark\">"));
        assert!(page.contains("<meta name=\"darkreader-lock\" content=\"\">"));
    }

    #[test]
    fn page_has_no_data_print_or_forcing_print_palette() {
        let page = build_page("T", None, "", "", None);
        assert!(!page.contains("data-print"));
        assert!(!page.contains("--print-bg"));
        assert!(!page.contains("print-color-adjust"));
        assert!(page.contains("@media print{\n  @page{margin:12mm}\n  #tb{display:none}\n  .wrap{max-width:none!important;padding:0!important}"));
        assert!(page.contains("break-inside:avoid"));
    }

    #[test]
    fn page_has_no_line_over_seven_hundred_columns() {
        let page = build_page("T", None, "", "", None);
        assert!(page.lines().all(|line| line.chars().count() < 700));
    }

    #[test]
    fn tail_order_carries_query_before_menubar_and_init_last() {
        let page = build_page("T", None, "", "", None);
        let engine = page.find("const ThemeEngine=(function()").unwrap();
        let link = page.find("const LinkState=(function()").unwrap();
        let menu = page.find("const MenuBar=(function()").unwrap();
        let init = page.find("var params=LinkState.readParams()").unwrap();
        assert!(engine < link && link < menu && menu < init);
        assert_eq!(page.matches("<script>const MenuBar=").count(), 1);
        assert!(!page.contains("var weight=document.getElementById('mock-weight')"));
    }

    #[test]
    fn page_carries_back_button_and_history_state() {
        let page = build_page("T", None, "", "", None);
        assert!(page.contains("id=\"back\""));
        assert!(page.contains("path+pickQuery(state)+'&via=1'+hash"));
        assert!(page.contains("window.history.length>1"));
        assert!(page.contains("nav.canGoBack"));
        assert!(page.contains("window.history.back()"));
        assert!(page.contains("addEventListener('pageshow'"));
        assert!(page.contains("history.replaceState"));
        assert!(page.contains("LinkState.syncUrl(state)"));
        assert!(page.contains("MenuBar.isManual()"));
    }
}
