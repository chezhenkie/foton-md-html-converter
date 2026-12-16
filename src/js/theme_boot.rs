pub const THEME_BOOT_JS: &str = r#"(function(){
  var p=/[?&]mode=(dark|light)\b/.exec(window.location.search||'');
  var mq=window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)');
  var root=document.documentElement;
  var mode=p?p[1]:(mq&&mq.matches?'dark':'light');
  root.setAttribute('data-theme',mode);
  var scheme=document.querySelector('meta[name="color-scheme"]');
  if(scheme)scheme.setAttribute('content',mode==='dark'?'only dark':'only light');
  root.setAttribute('data-font','sans-serif');
  var s=window.location.search||'';
  var bm=/[?&]bold=(\d+)\b/.exec(s);
  var bold=bm?Number(bm[1]):400;
  if(!(bold>=200&&bold<=700&&bold%10===0))bold=400;
  var zm=/[?&]size=(\d+(?:\.\d+)?)\b/.exec(s);
  var size=zm?Number(zm[1]):16;
  var q=(size-12.25)*4;
  if(!(size>=12.25&&size<=20)||Math.abs(q-Math.round(q))>1e-9)size=16;
  root.style.setProperty('--mock-weight',String(bold));
  root.style.setProperty('--mock-weight-strong',String(Math.min(900,bold+200)));
  root.style.setProperty('--mock-scale',String(size/16));
})();"#;

#[cfg(test)]
mod tests {
    use super::THEME_BOOT_JS;

    #[test]
    fn boot_sets_theme_and_typography_before_paint_without_print_state() {
        assert!(THEME_BOOT_JS.contains("var mode=p?p[1]:(mq&&mq.matches?'dark':'light');"));
        assert!(THEME_BOOT_JS.contains("root.setAttribute('data-theme',mode);"));
        assert!(
            THEME_BOOT_JS
                .contains("var scheme=document.querySelector('meta[name=\"color-scheme\"]');")
        );
        assert!(THEME_BOOT_JS.contains(
            "if(scheme)scheme.setAttribute('content',mode==='dark'?'only dark':'only light');"
        ));
        assert!(THEME_BOOT_JS.contains("root.setAttribute('data-font','sans-serif');"));
        assert!(!THEME_BOOT_JS.contains("data-print"));
        assert!(THEME_BOOT_JS.contains("var bm=/[?&]bold=(\\d+)\\b/.exec(s);"));
        assert!(THEME_BOOT_JS.contains("if(!(bold>=200&&bold<=700&&bold%10===0))bold=400;"));
        assert!(THEME_BOOT_JS.contains("var zm=/[?&]size=(\\d+(?:\\.\\d+)?)\\b/.exec(s);"));
        assert!(
            THEME_BOOT_JS
                .contains("if(!(size>=12.25&&size<=20)||Math.abs(q-Math.round(q))>1e-9)size=16;")
        );
        assert!(THEME_BOOT_JS.contains("root.style.setProperty('--mock-weight',String(bold));"));
        assert!(THEME_BOOT_JS.contains(
            "root.style.setProperty('--mock-weight-strong',String(Math.min(900,bold+200)));"
        ));
        assert!(THEME_BOOT_JS.contains("root.style.setProperty('--mock-scale',String(size/16));"));
    }
}
