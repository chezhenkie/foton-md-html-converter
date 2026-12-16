import os, pathlib, re, sys
# Usage: verify-docs.py [fresh-shell.html]
# Shell checks run only when a fresh converter shell is given (default tools/out/shell.html).
ROOT = str(pathlib.Path(__file__).resolve().parent.parent) + '/'
SHELL = sys.argv[1] if len(sys.argv) > 1 else ROOT + 'tools/out/shell.html'
fails = []

def read(p):
    with open(ROOT + p, 'rb') as f:
        return f.read().decode('utf-8')

def rust_const(path, name):
    text = read(path)
    m = re.search(name + r'[^=]*=\s*r(#+)"', text)
    start = m.end()
    return text[start:text.index('"' + m.group(1) + ';', start)]

spec = read('docs/html-style-css-specsheet.md')
def section(title):
    start = spec.index(title)
    nxt = spec.find('\n## Appendix', start + 1)
    return spec[start:] if nxt < 0 else spec[start:nxt]
def fences(text):
    return re.findall(r'```\w*\n(.*?)```', text, re.S)
def nf(f):
    return f[:-1] if f.endswith('\n') else f
def check(label, expected, actual):
    ok = expected == actual
    print('PASS' if ok else 'FAIL', label, len(expected), len(actual))
    if not ok:
        fails.append(label)

check('A toolbar html', rust_const('src/html/toolbar.rs', 'TOOLBAR_HTML'), nf(fences(section('## Appendix A.'))[0]))
check('B toolbar css', rust_const('src/css/toolbar.rs', 'TOOLBAR_CSS'), nf(fences(section('## Appendix B.'))[0]))
check('D content css', rust_const('src/css/content.rs', 'CONTENT_CSS'), nf(fences(section('## Appendix D.'))[0]))
c_fences = fences(section('## Appendix C.'))
for (name, path), f in zip([
    ('OS_DETECT_JS', 'src/js/os_detect.rs'), ('THEME_BOOT_JS', 'src/js/theme_boot.rs'),
    ('THEME_ENGINE_JS', 'src/js/theme_engine.rs'), ('LINK_STATE_JS', 'src/js/link_state.rs'),
    ('MENUBAR_JS', 'src/js/menubar.rs'), ('INIT_JS', 'src/js/init.rs')], c_fences):
    check('C ' + name, rust_const(path, name), nf(f))
e = nf(fences(section('## Appendix E.'))[0])
check('E tail THEME_BASE', rust_const('src/css/theme.rs', 'THEME_BASE'), e[e.index(':root{'):])

# shells equal fresh converter output (style prefix, head scripts, tail scripts, metas)
if not os.path.exists(SHELL):
    print('SKIP shell checks (no fresh shell at', SHELL + ')')
else:
    fresh = read(SHELL.replace(ROOT, '', 1)) if SHELL.startswith(ROOT) else open(SHELL, 'rb').read().decode('utf-8')
    MARKER = '@media(max-width:620px){.wrap{padding:66px 18px 72px}h1{font-size:calc(28px * var(--mock-scale))}}'
    fs0 = fresh.index('<style>\n') + 8; fs1 = fresh.index('\n</style>', fs0); fresh_style = fresh[fs0:fs1]
    fh0 = fresh.index('</style>') + 8; fh1 = fresh.index('</head>', fh0); fresh_head = fresh[fh0:fh1]
    ft0 = fresh.index('<script>const ThemeEngine='); ft1 = fresh.index('\n</body>', ft0); fresh_tail = fresh[ft0:ft1]
    for p in ['docs/demo.html', 'docs/index.html', 'docs/about.html', 'installer/about.html']:
        t = read(p)
        a0 = t.index('<style>\n') + 8; a1 = t.index('\n</style>', a0)
        ok_style = t[a0:a1][:len(fresh_style)] == fresh_style and MARKER in t[a0:a1]
        b0 = t.index('</style>') + 8; b1 = t.index('</head>', b0)
        ok_head = t[b0:b1] == fresh_head
        c0 = t.index('<script>const ThemeEngine='); c1 = t.index('\n</body>', c0)
        ok_tail = t[c0:c1] == fresh_tail
        ok_meta = '<meta name="color-scheme" content="light dark">' in t and '<meta name="darkreader-lock" content="">' in t
        print(p, 'style:', ok_style, 'head:', ok_head, 'tail:', ok_tail, 'metas:', ok_meta)
        if not (ok_style and ok_head and ok_tail and ok_meta):
            fails.append(p + ' shell')

# local refs
def check_refs(page, base):
    t = read(page)
    refs = [r.split('#')[0].split('?')[0] for r in re.findall(r'(?:src|href)="([^"]+)"', t)]
    local = [r for r in refs if r and not re.match(r'(https?:|mailto:|data:)', r)]
    missing = [r for r in local if not os.path.exists(os.path.normpath(os.path.join(ROOT, base, r)))]
    print(page, 'refs:', len(local), 'missing:', missing)
    if missing:
        fails.append(page + ' refs')
check_refs('docs/index.html', 'docs')
check_refs('docs/about.html', 'docs')
check_refs('installer/about.html', '')

# stale strings in current docs
current = ['README.md', 'CHANGELOG.md', 'docs/md-to-styled-html-converter-expanded-manual.md',
           'docs/foton-md-html-converter-user-manual.md', 'docs/html-style-css-specsheet.md',
           'docs/index.html', 'docs/about.html', 'installer/about.html', 'docs/demo.html']
bad = ['Light hover stays the line fill', 'html[data-theme="dark"] #tb .menu button:hover',
       '#tb .menu button:hover,#tb .menu button:focus-visible{background:var(--tb-line)}',
       'color-scheme:light;', 'color-scheme:dark;']
for p in current:
    t = read(p)
    hits = [b for b in bad if b in t]
    print(p, 'stale:', hits)
    if hits:
        fails.append(p + ' stale')

print('RESULT', 'FAIL ' + str(fails) if fails else 'ALL PASS')
sys.exit(1 if fails else 0)
