pub const MENUBAR_JS: &str = r#"const MenuBar=(function(){
  let modeBtn,fontBtn,bri,sat,briOut,satOut,weight,size,wv,sv,adjustBtn,adjustPanel;
  let state={mode:'light',dark:'harbor',light:'vercel',font:'sans-serif',brightness:0,saturation:0,bold:400,size:16};
  let onChange=null,manual=false,mq=null;

  function init(opts){
    opts=opts||{};
    onChange=opts.onChange||null;
    mq=window.matchMedia?window.matchMedia('(prefers-color-scheme: dark)'):null;

    state.mode=opts.mode==='dark'||opts.mode==='light'
      ?opts.mode
      :(mq&&mq.matches?'dark':'light');
    if(opts.dark&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.dark,opts.dark))state.dark=opts.dark;
    if(opts.light&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.light,opts.light))state.light=opts.light;
    if(opts.manual)manual=true;
    if(opts.font)state.font=opts.font;
    const bw=ThemeEngine.parseWeight(opts.bold);
    const sz=ThemeEngine.parseSize(opts.size);
    if(bw!==null)state.bold=bw;
    if(sz!==null)state.size=sz;

    modeBtn=document.getElementById('mode');
    fontBtn=document.getElementById('font');
    bri=document.getElementById('brightness');
    briOut=document.getElementById('brightness-value');
    sat=document.getElementById('saturation');
    satOut=document.getElementById('saturation-value');
    weight=document.getElementById('mock-weight');
    size=document.getElementById('mock-size');
    wv=document.getElementById('mock-weight-val');
    sv=document.getElementById('mock-size-val');
    adjustBtn=document.getElementById('adjust-btn');
    adjustPanel=document.getElementById('adjust-panel');

    modeBtn.addEventListener('click',()=>{
      manual=true;
      setMode(state.mode==='dark'?'light':'dark');
    });
    fontBtn.addEventListener('click',()=>setFont(state.font==='serif'?'sans-serif':'serif'));
    bri.addEventListener('input',()=>{syncSliders();emit();});
    sat.addEventListener('input',()=>{syncSliders();emit();});
    weight.addEventListener('input',()=>{state.bold=Number(weight.value);syncSliders();emit();});
    size.addEventListener('input',()=>{state.size=Number(size.value);syncSliders();emit();});
    adjustBtn.addEventListener('click',e=>{
      e.stopPropagation();
      const open=!adjustPanel.classList.contains('open');
      closeMenus();
      adjustPanel.classList.toggle('open',open);
      adjustBtn.setAttribute('aria-expanded',String(open));
    });

    buildMenu('theme-menu');
    document.getElementById('theme-btn').addEventListener('click',e=>{
      e.stopPropagation();
      closeAdjust();
      toggleMenu('theme-btn','theme-menu');
    });
    document.getElementById('theme-menu').addEventListener('keydown',menuKey);
    document.addEventListener('click',e=>{
      if(!e.target.closest||!e.target.closest('.group'))closeMenus();
      if(!e.target.closest||!e.target.closest('#adjust-group'))closeAdjust();
    });
    document.addEventListener('keydown',e=>{
      if(e.key!=='Escape')return;
      const menu=document.getElementById('theme-menu');
      const openBtn=menu.classList.contains('open')?document.getElementById('theme-btn'):null;
      const adjustOpen=adjustPanel.classList.contains('open');
      closeMenus();
      if(openBtn)openBtn.focus();
      if(adjustOpen){closeAdjust();adjustBtn.focus();}
    });

    if(mq){
      const follow=e=>{if(!manual)setMode(e.matches?'dark':'light');};
      if(mq.addEventListener)mq.addEventListener('change',follow);
      else if(mq.addListener)mq.addListener(follow);
    }

    bri.value='0';
    sat.value='0';
    syncUI();
    emit();
  }

  function syncSliders(){
    const b=stepOf(bri),s=stepOf(sat);
    bri.value=String(b);
    sat.value=String(s);
    briOut.textContent=String(b);
    satOut.textContent=String(s);
    weight.value=String(state.bold);
    size.value=String(state.size);
    wv.textContent=String(state.bold);
    sv.textContent=Number(state.size).toFixed(2);
  }

  function syncMenus(){
    const menu=document.getElementById('theme-menu');
    if(!menu)return;
    Array.prototype.forEach.call(menu.querySelectorAll('button'),row=>{
      if(!row.dataset.mode)return;
      const mode=row.dataset.mode;
      row.setAttribute('aria-checked',String(mode===state.mode&&row.dataset.name===state[mode]));
    });
  }

  function syncUI(){
    const light=state.mode==='light';
    const sans=state.font==='sans-serif';
    modeBtn.classList.toggle('on',light);
    modeBtn.setAttribute('aria-checked',String(light));
    modeBtn.setAttribute('aria-label',light?'Light mode':'Dark mode');
    fontBtn.classList.toggle('on',sans);
    fontBtn.setAttribute('aria-checked',String(sans));
    fontBtn.setAttribute('aria-label',sans?'Sans-serif':'Serif');
    syncSliders();
    syncMenus();
  }

  function stepOf(el){
    const n=parseInt(el.value,10);
    return isNaN(n)?0:Math.max(-3,Math.min(3,n));
  }

  function copy(){
    return{
      mode:state.mode,
      dark:state.dark,
      light:state.light,
      font:state.font,
      brightness:stepOf(bri),
      saturation:stepOf(sat),
      bold:state.bold,
      size:state.size
    };
  }

  function emit(){
    if(onChange)onChange(copy());
  }

  function setMode(mode){
    state.mode=mode==='dark'?'dark':'light';
    syncUI();
    emit();
  }

  function setTheme(mode,name){
    if((mode!=='dark'&&mode!=='light')||!Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES[mode],name))return;
    manual=true;
    state[mode]=name;
    state.mode=mode;
    syncUI();
    emit();
  }

  function setFont(font){
    state.font=font==='serif'?'serif':'sans-serif';
    syncUI();
    emit();
  }

  const DARK_ICON='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
  const LIGHT_ICON='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>';

  function buildMenu(id){
    const menu=document.getElementById(id);
    const printRow=document.getElementById('print');
    if(printRow){
      printRow.addEventListener('click',()=>{
        setTheme('light','print');
        closeMenus();
        document.getElementById('theme-btn').focus();
      });
    }
    ['dark','light'].forEach((mode,modeIndex)=>{
      if(modeIndex>0){
        const sep=document.createElement('div');
        sep.className='menu-sep';
        sep.setAttribute('role','separator');
        menu.appendChild(sep);
      }
      Object.keys(ThemeEngine.THEMES[mode]).forEach((name,index)=>{
        if(mode==='light'&&name==='print')return;
        const row=document.createElement('button');
        row.type='button';
        row.setAttribute('role','menuitemradio');
        row.dataset.mode=mode;
        row.dataset.name=name;
        row.setAttribute('aria-checked','false');
        const ico=document.createElement('span');
        ico.className='menu-ico';
        ico.setAttribute('aria-hidden','true');
        if(index===0)ico.innerHTML=mode==='dark'?DARK_ICON:LIGHT_ICON;
        row.appendChild(ico);
        const label=document.createElement('span');
        label.textContent=name;
        row.appendChild(label);
        row.addEventListener('click',()=>{
          setTheme(mode,name);
          closeMenus();
          document.getElementById('theme-btn').focus();
        });
        menu.appendChild(row);
      });
    });
  }

  function closeMenus(){
    const menu=document.getElementById('theme-menu');
    if(menu)menu.classList.remove('open');
    const btn=document.getElementById('theme-btn');
    if(btn)btn.setAttribute('aria-expanded','false');
  }

  function closeAdjust(){
    if(!adjustPanel)return;
    adjustPanel.classList.remove('open');
    adjustBtn.setAttribute('aria-expanded','false');
  }

  function toggleMenu(btnId,menuId){
    const btn=document.getElementById(btnId);
    const menu=document.getElementById(menuId);
    const open=!menu.classList.contains('open');
    closeMenus();
    if(open){
      menu.classList.add('open');
      btn.setAttribute('aria-expanded','true');
      const rows=Array.prototype.slice.call(menu.querySelectorAll('button'));
      const pick=rows.filter(row=>row.getAttribute('role')==='menuitemradio'&&row.getAttribute('aria-checked')==='true')[0]||rows[0];
      if(pick)pick.focus();
    }
  }

  function menuKey(e){
    const rows=Array.prototype.slice.call(this.querySelectorAll('button'));
    const n=rows.length;
    if(!n)return;
    const i=rows.indexOf(document.activeElement);
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){
      e.preventDefault();
      rows[(i+(e.key==='ArrowDown'?1:-1)+n)%n].focus();
    }else if(e.key==='Home'||e.key==='End'){
      e.preventDefault();
      rows[e.key==='Home'?0:n-1].focus();
    }
  }

  function getValues(){
    return copy();
  }

  function setValues(opts){
    opts=opts||{};
    if(opts.mode==='dark'||opts.mode==='light')state.mode=opts.mode;
    if(opts.dark&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.dark,opts.dark))state.dark=opts.dark;
    if(opts.light&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.light,opts.light))state.light=opts.light;
    if(opts.font)state.font=opts.font;
    if(opts.bold!==undefined){const w=ThemeEngine.parseWeight(opts.bold);if(w!==null)state.bold=w;}
    if(opts.size!==undefined){const s=ThemeEngine.parseSize(opts.size);if(s!==null)state.size=s;}
    if(opts.brightness!==undefined)bri.value=String(Math.max(-3,Math.min(3,Number(opts.brightness)||0)));
    if(opts.saturation!==undefined)sat.value=String(Math.max(-3,Math.min(3,Number(opts.saturation)||0)));
    syncUI();
    emit();
  }

  function isManual(){
    return manual;
  }

  return{init,getValues,setValues,setMode,setTheme,setFont,isManual};
})();"#;

#[cfg(test)]
mod tests {
    use super::MENUBAR_JS;

    #[test]
    fn toolbar_state_has_no_storage_or_print_flag() {
        assert!(!MENUBAR_JS.contains("localStorage"));
        assert!(!MENUBAR_JS.contains("sessionStorage"));
        assert!(!MENUBAR_JS.contains("document.cookie"));
        assert!(!MENUBAR_JS.contains("printBtn"));
        assert!(!MENUBAR_JS.contains("setPrint"));
        assert!(!MENUBAR_JS.contains("state.print"));
        assert!(!MENUBAR_JS.contains("data-print"));
        assert!(!MENUBAR_JS.contains("aria-pressed"));
    }

    #[test]
    fn one_theme_menu_lists_print_dark_and_light_with_icon_gutter_and_separator() {
        assert!(MENUBAR_JS.contains("buildMenu('theme-menu');"));
        assert!(MENUBAR_JS.contains("const printRow=document.getElementById('print');"));
        assert!(MENUBAR_JS.contains("setTheme('light','print');"));
        assert!(MENUBAR_JS.contains("['dark','light'].forEach((mode,modeIndex)=>{"));
        assert!(MENUBAR_JS.contains("if(modeIndex>0){"));
        assert!(MENUBAR_JS.contains("sep.className='menu-sep';"));
        assert!(MENUBAR_JS.contains("sep.setAttribute('role','separator');"));
        assert!(MENUBAR_JS.contains("row.dataset.mode=mode;"));
        assert!(MENUBAR_JS.contains("row.dataset.name=name;"));
        assert!(MENUBAR_JS.contains("ico.className='menu-ico';"));
        assert!(
            MENUBAR_JS.contains("if(index===0)ico.innerHTML=mode==='dark'?DARK_ICON:LIGHT_ICON;")
        );
        assert!(MENUBAR_JS.contains("row.appendChild(ico);"));
        assert!(MENUBAR_JS.contains("const label=document.createElement('span');"));
        assert!(MENUBAR_JS.contains("label.textContent=name;"));
        assert!(MENUBAR_JS.contains("if(mode==='light'&&name==='print')return;"));
        assert!(!MENUBAR_JS.contains("dark-menu") && !MENUBAR_JS.contains("light-menu"));
    }

    #[test]
    fn checked_state_marks_only_the_active_modes_selected_theme() {
        assert!(MENUBAR_JS.contains("if(!row.dataset.mode)return;"));
        assert!(MENUBAR_JS.contains("row.setAttribute('aria-checked',String(mode===state.mode&&row.dataset.name===state[mode]));"));
    }

    #[test]
    fn mode_and_theme_picks_set_manual_and_update_both_names() {
        let mode = MENUBAR_JS.find("modeBtn.addEventListener('click'").unwrap();
        assert!(MENUBAR_JS[mode..].starts_with("modeBtn.addEventListener('click',()=>{\n      manual=true;\n      setMode(state.mode==='dark'?'light':'dark');"));
        let theme = MENUBAR_JS.find("function setTheme(mode,name)").unwrap();
        assert!(MENUBAR_JS[theme..].starts_with("function setTheme(mode,name){\n    if((mode!=='dark'&&mode!=='light')||!Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES[mode],name))return;\n    manual=true;\n    state[mode]=name;\n    state.mode=mode;"));
        assert!(!MENUBAR_JS.contains("THEMES.dark[opts.dark]"));
        assert!(!MENUBAR_JS.contains("THEMES.light[opts.light]"));
        assert!(!MENUBAR_JS.contains("THEMES[mode][name]"));
    }

    #[test]
    fn menu_keys_skip_separators_by_querying_buttons() {
        assert!(
            MENUBAR_JS.contains(
                "const rows=Array.prototype.slice.call(this.querySelectorAll('button'));"
            )
        );
        assert!(MENUBAR_JS.contains("if(e.key==='ArrowDown'||e.key==='ArrowUp'){"));
        assert!(MENUBAR_JS.contains("rows[(i+(e.key==='ArrowDown'?1:-1)+n)%n].focus();"));
        assert!(MENUBAR_JS.contains("if(e.key==='Home'||e.key==='End')"));
        assert!(MENUBAR_JS.contains("if(e.key!=='Escape')return;"));
        assert!(MENUBAR_JS.contains("if(openBtn)openBtn.focus();"));
        assert!(
            MENUBAR_JS.contains("if(!e.target.closest||!e.target.closest('.group'))closeMenus();")
        );
    }

    #[test]
    fn opening_focuses_the_checked_theme_row() {
        assert!(
            MENUBAR_JS.contains(
                "const rows=Array.prototype.slice.call(menu.querySelectorAll('button'));"
            )
        );
        assert!(MENUBAR_JS.contains("const pick=rows.filter(row=>row.getAttribute('role')==='menuitemradio'&&row.getAttribute('aria-checked')==='true')[0]||rows[0];"));
        assert!(MENUBAR_JS.contains("if(pick)pick.focus();"));
    }

    #[test]
    fn values_include_theme_font_sliders_typography_but_no_print_state() {
        assert!(MENUBAR_JS.contains("function stepOf(el){"));
        assert!(MENUBAR_JS.contains("return isNaN(n)?0:Math.max(-3,Math.min(3,n));"));
        assert!(MENUBAR_JS.contains("mode:state.mode,"));
        assert!(MENUBAR_JS.contains("dark:state.dark,"));
        assert!(MENUBAR_JS.contains("light:state.light,"));
        assert!(MENUBAR_JS.contains("font:state.font,"));
        assert!(MENUBAR_JS.contains("brightness:stepOf(bri),"));
        assert!(MENUBAR_JS.contains("saturation:stepOf(sat),"));
        assert!(MENUBAR_JS.contains("bold:state.bold,"));
        assert!(MENUBAR_JS.contains("size:state.size"));
        assert!(MENUBAR_JS.contains("if(opts.bold!==undefined){const w=ThemeEngine.parseWeight(opts.bold);if(w!==null)state.bold=w;}"));
        assert!(MENUBAR_JS.contains("if(opts.size!==undefined){const s=ThemeEngine.parseSize(opts.size);if(s!==null)state.size=s;}"));
        assert!(
            MENUBAR_JS
                .contains("return{init,getValues,setValues,setMode,setTheme,setFont,isManual};")
        );
    }

    #[test]
    fn adjust_foldout_panel_is_owned_by_menubar() {
        assert!(MENUBAR_JS.contains("weight=document.getElementById('mock-weight');"));
        assert!(MENUBAR_JS.contains("size=document.getElementById('mock-size');"));
        assert!(MENUBAR_JS.contains("adjustBtn=document.getElementById('adjust-btn');"));
        assert!(MENUBAR_JS.contains("adjustPanel=document.getElementById('adjust-panel');"));
        assert!(MENUBAR_JS.contains("weight.addEventListener('input',()=>{state.bold=Number(weight.value);syncSliders();emit();});"));
        assert!(MENUBAR_JS.contains("size.addEventListener('input',()=>{state.size=Number(size.value);syncSliders();emit();});"));
        assert!(MENUBAR_JS.contains("adjustBtn.addEventListener('click',e=>{"));
        assert!(MENUBAR_JS.contains("const open=!adjustPanel.classList.contains('open');"));
        assert!(
            MENUBAR_JS.contains("closeMenus();\n      adjustPanel.classList.toggle('open',open);")
        );
        assert!(
            MENUBAR_JS.contains(
                "if(!e.target.closest||!e.target.closest('#adjust-group'))closeAdjust();"
            )
        );
        assert!(MENUBAR_JS.contains("if(adjustOpen){closeAdjust();adjustBtn.focus();}"));
        assert!(MENUBAR_JS.contains("function closeAdjust(){"));
        assert!(MENUBAR_JS.contains("if(!adjustPanel)return;"));
    }
}
