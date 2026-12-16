import hashlib, pathlib, urllib.request
ROOT = str(pathlib.Path(__file__).resolve().parent.parent) + '/'
BASE = 'https://chezhenkie.github.io/foton-md-html-converter/'
files = ['demo.html', 'index.html', 'about.html',
         'readme-hero.png', 'readme-menu-dark.png', 'readme-sliders.png',
         'readme-bar-dark.png', 'demo-print.png']
allok = True
for f in files:
    local = open(ROOT + 'docs/' + f, 'rb').read()
    try:
        with urllib.request.urlopen(BASE + f, timeout=30) as r:
            live = r.read()
    except Exception as e:
        print('FAIL fetch', f, e); allok = False; continue
    ok = hashlib.sha256(local).hexdigest() == hashlib.sha256(live).hexdigest()
    print('PASS' if ok else 'FAIL', f, len(local), len(live))
    allok = allok and ok
print('RESULT', 'ALL PASS' if allok else 'DIFFERS')
