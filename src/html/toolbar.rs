pub const TOOLBAR_HTML: &str = r##"<div id="tb" role="group" aria-label="Page controls">
  <button class="tb-btn back" id="back" type="button" disabled aria-label="Go back" title="Go back">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M20 12H5M11 6l-6 6 6 6"/>
    </svg>
    <span>go back</span>
  </button>
  <button class="toggle on" id="mode" type="button" role="switch" aria-checked="true" aria-label="Light mode" title="Light or dark mode">
    <span class="toggle-thumb" aria-hidden="true"></span>
    <svg class="ico-l" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>
    </svg>
    <svg class="ico-r" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
      <circle cx="12" cy="12" r="5"/>
      <line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/>
      <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/>
      <line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/>
      <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/>
    </svg>
  </button>
  <button class="toggle on" id="font" type="button" role="switch" aria-checked="true" aria-label="Sans-serif" title="Serif or sans-serif">
    <span class="toggle-thumb" aria-hidden="true"></span>
    <svg class="ico-l" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.2" aria-hidden="true">
      <line x1="3" y1="3" x2="11" y2="3"/>
      <line x1="7" y1="3" x2="7" y2="11"/>
      <line x1="3" y1="11" x2="11" y2="11"/>
    </svg>
    <svg class="ico-r" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.2" aria-hidden="true">
      <line x1="7" y1="3" x2="7" y2="11"/>
    </svg>
  </button>
  <div class="group">
    <button class="tb-btn fold" id="theme-btn" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="theme-menu" title="Dark and light themes">theme</button>
    <div class="menu" id="theme-menu" role="menu" aria-label="Theme">
      <button id="print" type="button" role="menuitemradio" aria-checked="false" data-mode="light" data-name="print" title="Print friendly">
        <span class="menu-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M6 9V3h12v6"/>
            <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/>
            <rect x="6" y="14" width="12" height="8" rx="1"/>
          </svg>
        </span>
        <span>print friendly</span>
      </button>
      <div class="menu-sep" role="separator"></div>
    </div>
  </div>
  <span class="brk" aria-hidden="true"></span>
  <div class="sl">
    <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" aria-hidden="true">
      <rect x="1" y="1" width="10" height="10"/>
      <polygon points="1,1 11,1 1,11" fill="currentColor"/>
    </svg>
    <input type="range" id="brightness" min="-3" max="3" step="1" value="0" aria-label="Brightness">
    <span class="v" id="brightness-value" aria-hidden="true">0</span>
  </div>
  <div class="group" id="adjust-group">
    <button class="tb-btn fold" id="adjust-btn" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="adjust-panel" title="Saturation, boldness and size">adjust</button>
    <div class="slider-panel" id="adjust-panel" role="group" aria-label="Saturation, boldness and size">
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true">
          <circle cx="6" cy="3" r="1.8"/>
          <circle cx="3.5" cy="7.5" r="1.8"/>
          <circle cx="8.5" cy="7.5" r="1.8"/>
        </svg>
        <label for="saturation">sat</label>
        <input type="range" id="saturation" min="-3" max="3" step="1" value="0" aria-label="Saturation">
        <span class="v" id="saturation-value" aria-hidden="true">0</span>
      </div>
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true">
          <path fill-rule="evenodd" clip-rule="evenodd" d="M2.5 1.5H6.4C8.2 1.5 9.4 2.4 9.4 3.8C9.4 4.8 8.9 5.4 8.1 5.8C9.2 6.2 9.9 7.1 9.9 8.3C9.9 9.7 8.6 10.5 6.8 10.5H2.5V1.5ZM4.5 3.1V5.5H6.1C6.8 5.5 7.3 5.2 7.3 4.4C7.3 3.6 6.8 3.1 6 3.1H4.5ZM4.5 6.9V8.9H6.3C7.1 8.9 7.6 8.5 7.6 7.9C7.6 7.2 7.1 6.9 6.3 6.9H4.5Z"/>
        </svg>
        <label for="mock-weight">bold</label>
        <input type="range" id="mock-weight" min="200" max="700" step="10" value="400" aria-label="Boldness, font weight from 200 to 700">
        <output class="v" id="mock-weight-val" for="mock-weight">400</output>
      </div>
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M1 10 2.3 6l1.3 4M1.4 8.7h1.8"/>
          <path d="M5.6 10 8 2.5 10.4 10M6.4 7.8h3.2"/>
        </svg>
        <label for="mock-size">size</label>
        <input type="range" id="mock-size" min="12.25" max="20" step="0.25" value="16" aria-label="Base text size from 12.25 to 20 pixels">
        <output class="v" id="mock-size-val" for="mock-size">16.00</output>
      </div>
    </div>
  </div>
</div>"##;

#[cfg(test)]
mod tests {
    use super::TOOLBAR_HTML;

    #[test]
    fn toolbar_carries_every_control() {
        for id in [
            "id=\"back\"",
            "id=\"mode\"",
            "id=\"font\"",
            "id=\"theme-btn\"",
            "id=\"theme-menu\"",
            "id=\"print\"",
            "id=\"brightness\"",
            "id=\"brightness-value\"",
            "id=\"saturation\"",
            "id=\"saturation-value\"",
            "id=\"adjust-btn\"",
            "id=\"adjust-panel\"",
            "id=\"adjust-group\"",
            "id=\"mock-weight\"",
            "id=\"mock-weight-val\"",
            "id=\"mock-size\"",
            "id=\"mock-size-val\"",
        ] {
            assert!(TOOLBAR_HTML.contains(id), "missing {id}");
        }
        assert!(!TOOLBAR_HTML.contains("id=\"dark-theme\""));
        assert!(!TOOLBAR_HTML.contains("id=\"light-theme\""));
        assert!(!TOOLBAR_HTML.contains("class=\"s\""));
        assert!(!TOOLBAR_HTML.contains("aria-pressed"));
        assert!(!TOOLBAR_HTML.contains("menuitemcheckbox"));
    }

    #[test]
    fn back_button_comes_first_and_starts_disabled() {
        assert!(TOOLBAR_HTML.contains("class=\"tb-btn back\" id=\"back\""));
        assert!(TOOLBAR_HTML.contains("type=\"button\" disabled aria-label=\"Go back\""));
        assert!(TOOLBAR_HTML.contains("stroke-width=\"1.4\""));
        assert!(TOOLBAR_HTML.contains("<path d=\"M20 12H5M11 6l-6 6 6 6\"/>"));
        assert!(TOOLBAR_HTML.contains("<span>go back</span>"));
        let back = TOOLBAR_HTML.find("id=\"back\"").unwrap();
        let mode = TOOLBAR_HTML.find("id=\"mode\"").unwrap();
        let font = TOOLBAR_HTML.find("id=\"font\"").unwrap();
        let theme = TOOLBAR_HTML.find("id=\"theme-btn\"").unwrap();
        let brk = TOOLBAR_HTML.find("class=\"brk\"").unwrap();
        let brightness = TOOLBAR_HTML.find("id=\"brightness\"").unwrap();
        let adjust = TOOLBAR_HTML.find("id=\"adjust-btn\"").unwrap();
        assert!(
            back < mode
                && mode < font
                && font < theme
                && theme < brk
                && brk < brightness
                && brightness < adjust
        );
    }

    #[test]
    fn print_friendly_is_a_normal_theme_row_with_icon_and_separator() {
        let menu = TOOLBAR_HTML.find("id=\"theme-menu\"").unwrap();
        let print = TOOLBAR_HTML.find("id=\"print\"").unwrap();
        let sep = TOOLBAR_HTML.find("class=\"menu-sep\"").unwrap();
        let theme_group_end = TOOLBAR_HTML.find("class=\"brk\"").unwrap();
        assert!(menu < print && print < sep && sep < theme_group_end);
        assert!(TOOLBAR_HTML.contains("id=\"theme-btn\" type=\"button\" aria-expanded=\"false\" aria-haspopup=\"true\" aria-controls=\"theme-menu\" title=\"Dark and light themes\">theme</button>"));
        assert!(TOOLBAR_HTML.contains("<button id=\"print\" type=\"button\" role=\"menuitemradio\" aria-checked=\"false\" data-mode=\"light\" data-name=\"print\" title=\"Print friendly\">"));
        assert!(TOOLBAR_HTML.contains("<span class=\"menu-ico\" aria-hidden=\"true\">"));
        assert!(TOOLBAR_HTML.contains("<span>print friendly</span>"));
        assert!(TOOLBAR_HTML.contains("<div class=\"menu-sep\" role=\"separator\"></div>"));
    }

    #[test]
    fn adjust_foldout_carries_sat_bold_and_size_rows() {
        assert!(TOOLBAR_HTML.contains("id=\"adjust-btn\" type=\"button\" aria-expanded=\"false\" aria-haspopup=\"true\" aria-controls=\"adjust-panel\" title=\"Saturation, boldness and size\">adjust</button>"));
        assert!(TOOLBAR_HTML.contains("<div class=\"slider-panel\" id=\"adjust-panel\" role=\"group\" aria-label=\"Saturation, boldness and size\">"));
        assert!(TOOLBAR_HTML.contains("<label for=\"saturation\">sat</label>"));
        assert!(TOOLBAR_HTML.contains("<input type=\"range\" id=\"saturation\" min=\"-3\" max=\"3\" step=\"1\" value=\"0\" aria-label=\"Saturation\">"));
        assert!(
            TOOLBAR_HTML.contains(
                "<span class=\"v\" id=\"saturation-value\" aria-hidden=\"true\">0</span>"
            )
        );
        assert!(TOOLBAR_HTML.contains("<label for=\"mock-weight\">bold</label>"));
        assert!(TOOLBAR_HTML.contains("<input type=\"range\" id=\"mock-weight\" min=\"200\" max=\"700\" step=\"10\" value=\"400\" aria-label=\"Boldness, font weight from 200 to 700\">"));
        assert!(TOOLBAR_HTML.contains(
            "<output class=\"v\" id=\"mock-weight-val\" for=\"mock-weight\">400</output>"
        ));
        assert!(TOOLBAR_HTML.contains("fill-rule=\"evenodd\" clip-rule=\"evenodd\""));
        assert!(TOOLBAR_HTML.contains("<label for=\"mock-size\">size</label>"));
        assert!(TOOLBAR_HTML.contains("<input type=\"range\" id=\"mock-size\" min=\"12.25\" max=\"20\" step=\"0.25\" value=\"16\" aria-label=\"Base text size from 12.25 to 20 pixels\">"));
        assert!(
            TOOLBAR_HTML.contains(
                "<output class=\"v\" id=\"mock-size-val\" for=\"mock-size\">16.00</output>"
            )
        );
    }

    #[test]
    fn brightness_stays_standalone_in_the_bar() {
        let brightness = TOOLBAR_HTML.find("id=\"brightness\"").unwrap();
        let adjust = TOOLBAR_HTML.find("id=\"adjust-btn\"").unwrap();
        let sat = TOOLBAR_HTML.find("id=\"saturation\"").unwrap();
        assert!(brightness < adjust && adjust < sat);
        assert!(TOOLBAR_HTML.contains("<input type=\"range\" id=\"brightness\" min=\"-3\" max=\"3\" step=\"1\" value=\"0\" aria-label=\"Brightness\">"));
        assert!(
            TOOLBAR_HTML.contains(
                "<span class=\"v\" id=\"brightness-value\" aria-hidden=\"true\">0</span>"
            )
        );
    }
}
