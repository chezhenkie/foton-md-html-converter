pub const TOOLBAR_CSS: &str = r#"#tb{
  position:fixed;top:0;left:0;right:0;height:24px;z-index:10;
  display:flex;align-items:center;justify-content:flex-end;gap:7px;
  padding:0 28px;background:var(--page-bg);color:var(--tb-ink);
  font:10px/1 var(--font-ui);
  user-select:none;transition:background .25s,color .25s;
}
#tb .tb-btn{
  display:inline-flex;align-items:center;justify-content:center;gap:4px;
  height:21px;padding:0 8px;cursor:pointer;
  font-size:11px;font-weight:600;
  color:inherit;background:transparent;
  border:1px solid var(--tb-line);border-radius:2px;
  white-space:nowrap;
}
#tb .tb-btn svg{width:13px;height:13px}
#tb .tb-btn:disabled{opacity:.4;cursor:default}
#tb .tb-btn.back{font-weight:300;letter-spacing:.2px;margin-right:auto}
#tb .tb-btn.back svg{transform:translateY(1px)}
#tb .brk{display:none}
#tb .tb-btn.fold{min-width:74px}
#tb .tb-btn.fold::after{
  content:"";width:0;height:0;margin-left:4px;
  border-left:3px solid transparent;border-right:3px solid transparent;
  border-top:4px solid currentColor;
}
#tb .group{position:relative;display:inline-flex}
#tb .menu{
  display:none;position:absolute;top:23px;right:0;z-index:20;
  flex-direction:column;min-width:100%;padding:2px;
  background:var(--page-bg);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .menu.open{display:flex}
#tb .menu button{
  display:flex;align-items:center;gap:6px;
  height:18px;padding:0 8px;cursor:pointer;text-align:left;
  font:inherit;font-size:11px;color:inherit;background:transparent;border:0;border-radius:1px;
  white-space:nowrap;
}
#tb .menu .menu-sep{height:1px;margin:3px 0;background:var(--tb-line)}
#tb .menu-ico{display:inline-flex;align-items:center;justify-content:center;width:13px;height:13px;flex:none}
#tb .menu-ico svg{width:13px;height:13px;display:block}
#tb .menu button:hover:not([aria-checked="true"]),#tb .menu button:focus-visible:not([aria-checked="true"]){background:color-mix(in srgb,var(--accent) 20%,var(--page-bg));color:var(--page-ink)}
#tb .menu button[aria-checked="true"]{background:var(--accent);color:var(--pick-ink)}
#tb .toggle{
  position:relative;width:44px;height:20px;padding:0;cursor:pointer;
  background:transparent;border:0;color:inherit;
}
#tb .toggle-thumb{
  position:absolute;top:2px;left:5px;width:16px;height:16px;
  border-radius:2px;background:var(--thumb);border:1px solid var(--thumb-line);
  transition:transform .25s cubic-bezier(.4,0,.2,1),background .25s,border-color .25s;
}
#tb .toggle.on .toggle-thumb{transform:translateX(17px)}
#tb .toggle svg{
  position:absolute;top:50%;width:12px;height:12px;
  transform:translateY(-50%);pointer-events:none;
  transition:opacity .25s;
}
#tb .toggle .ico-l{left:7px;opacity:1}
#tb .toggle .ico-r{right:8px;opacity:.45}
#tb .toggle.on .ico-l{opacity:.45}
#tb .toggle.on .ico-r{opacity:1}
#tb .sl{display:inline-flex;align-items:center;gap:4px}
#tb .sl svg{width:10px;height:10px;flex-shrink:0}
#tb .sl input[type=range]{
  -webkit-appearance:none;appearance:none;width:48px;height:3px;
  padding:0;margin:0;cursor:pointer;outline:none;
  background:var(--tb-line);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .sl input[type=range]::-webkit-slider-thumb{
  -webkit-appearance:none;appearance:none;width:16px;height:16px;
  background:var(--page-bg);border:1px solid var(--tb-ink);border-radius:2px;
  cursor:pointer;
}
#tb .sl input[type=range]::-moz-range-thumb{
  width:16px;height:16px;background:var(--page-bg);
  border:1px solid var(--tb-ink);border-radius:2px;cursor:pointer;
}
#tb .sl .v{min-width:14px;text-align:center;font-variant-numeric:tabular-nums}
#tb .slider-panel{
  display:none;position:absolute;top:23px;right:0;z-index:20;
  flex-direction:column;gap:10px;width:366px;padding:10px 8px;
  background:var(--page-bg);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .slider-panel.open{display:flex}
#tb .slider-panel .sl{display:flex;align-items:center;gap:6px;min-height:16px}
#tb .slider-panel .sl svg{width:15px;height:15px}
#tb .slider-panel label{flex:none;width:42px;color:inherit;font-size:11px;font-weight:700}
#tb .slider-panel .sl input[type=range]{flex:1 1 auto;width:auto;min-width:0}
#tb .slider-panel .sl .v{flex:none;min-width:48px;font-size:10px;text-align:right;font-variant-numeric:tabular-nums}
#tb .tb-btn:focus-visible,#tb .toggle:focus-visible,#tb .sl input:focus-visible,#tb .menu button:focus-visible{
  outline:2px solid var(--tb-ink);outline-offset:1px;
}
@media(max-width:780px){
  #tb{height:auto;min-height:44px;flex-wrap:wrap;justify-content:flex-start;padding:3px 10px;gap:4px}
  #tb .tb-btn span{display:none}
  #tb .tb-btn.back{margin-right:0}
  #tb .brk{display:block;flex-basis:100%;height:0}
  #tb .menu{position:fixed;top:62px;right:10px;left:auto;min-width:0}
  #tb .slider-panel{position:fixed;top:62px;right:10px;left:auto;width:min(366px,calc(100vw - 20px))}
  #tb .slider-panel .sl input[type=range]{width:auto;flex:1 1 auto;min-width:0}
}
@media(prefers-reduced-motion:reduce){
  #tb *{transition:none!important}
}"#;

#[cfg(test)]
mod tests {
    use super::TOOLBAR_CSS;

    #[test]
    fn toolbar_has_no_dividers_and_uses_tuned_control_sizes() {
        assert!(!TOOLBAR_CSS.contains(".tb-btn.on"));
        assert!(!TOOLBAR_CSS.contains(".s{"));
        assert!(TOOLBAR_CSS.contains("height:21px;padding:0 8px;"));
        assert!(TOOLBAR_CSS.contains("font-size:11px;font-weight:600;"));
        assert!(TOOLBAR_CSS.contains("#tb .tb-btn.back{font-weight:300;"));
        assert!(TOOLBAR_CSS.contains("#tb .tb-btn.fold{min-width:74px}"));
        assert!(TOOLBAR_CSS.contains("width:44px;height:20px"));
        assert!(TOOLBAR_CSS.contains("width:16px;height:16px"));
        assert!(TOOLBAR_CSS.contains("::-webkit-slider-thumb{\n  -webkit-appearance:none;appearance:none;width:16px;height:16px;"));
        assert!(TOOLBAR_CSS.contains("::-moz-range-thumb{\n  width:16px;height:16px;"));
        assert!(TOOLBAR_CSS.contains("width:48px;height:3px;"));
    }

    #[test]
    fn menus_and_adjust_panel_carry_prototype_rules() {
        assert!(TOOLBAR_CSS.contains("top:23px;right:0;z-index:20;"));
        assert!(TOOLBAR_CSS.contains("min-width:100%;padding:2px;"));
        assert!(TOOLBAR_CSS.contains("height:18px;padding:0 8px;"));
        assert!(TOOLBAR_CSS.contains("font-size:11px;"));
        assert!(TOOLBAR_CSS.contains("gap:6px;"));
        assert!(
            TOOLBAR_CSS
                .contains("#tb .menu .menu-sep{height:1px;margin:3px 0;background:var(--tb-line)}")
        );
        assert!(TOOLBAR_CSS.contains("#tb .menu-ico{display:inline-flex;align-items:center;justify-content:center;width:13px;height:13px;flex:none}"));
        assert!(TOOLBAR_CSS.contains("#tb .slider-panel{\n  display:none;position:absolute;top:23px;right:0;z-index:20;\n  flex-direction:column;gap:10px;width:366px;padding:10px 8px;"));
        assert!(TOOLBAR_CSS.contains(
            "#tb .slider-panel .sl{display:flex;align-items:center;gap:6px;min-height:16px}"
        ));
        assert!(TOOLBAR_CSS.contains("#tb .slider-panel .sl svg{width:15px;height:15px}"));
        assert!(TOOLBAR_CSS.contains("#tb .slider-panel label{flex:none;width:42px;color:inherit;font-size:11px;font-weight:700}"));
        assert!(TOOLBAR_CSS.contains("#tb .slider-panel .sl .v{flex:none;min-width:48px;font-size:10px;text-align:right;font-variant-numeric:tabular-nums}"));
    }

    #[test]
    fn hover_keeps_accent_tint_in_both_modes_and_checked_row_keeps_accent_fill() {
        assert!(TOOLBAR_CSS.contains(
            "#tb .menu button:hover:not([aria-checked=\"true\"]),#tb .menu button:focus-visible:not([aria-checked=\"true\"]){background:color-mix(in srgb,var(--accent) 20%,var(--page-bg));color:var(--page-ink)}"
        ));
        assert!(!TOOLBAR_CSS.contains("html[data-theme=\"dark\"] #tb .menu button:hover"));
        assert!(!TOOLBAR_CSS.contains(
            "#tb .menu button:hover,#tb .menu button:focus-visible{background:var(--tb-line)}"
        ));
        assert!(TOOLBAR_CSS.contains("#tb .menu button[aria-checked=\"true\"]{background:var(--accent);color:var(--pick-ink)}"));
    }

    #[test]
    fn mobile_rules_wrap_and_fix_flyouts_below_the_bar() {
        assert!(TOOLBAR_CSS.contains("@media(max-width:780px){"));
        assert!(TOOLBAR_CSS.contains("#tb .brk{display:block;flex-basis:100%;height:0}"));
        assert!(
            TOOLBAR_CSS
                .contains("#tb .menu{position:fixed;top:62px;right:10px;left:auto;min-width:0}")
        );
        assert!(TOOLBAR_CSS.contains("#tb .slider-panel{position:fixed;top:62px;right:10px;left:auto;width:min(366px,calc(100vw - 20px))}"));
    }
}
