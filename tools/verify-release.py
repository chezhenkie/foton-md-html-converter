import hashlib, json, os, pathlib, subprocess, sys

# Usage: verify-release.py [directory] [tag]
# Defaults: directory releases/ at the repo root, tag = latest release.
directory = sys.argv[1] if len(sys.argv) > 1 else str(pathlib.Path(__file__).resolve().parent.parent / 'releases')
tag = sys.argv[2] if len(sys.argv) > 2 else None
cmd = ['gh', 'release', 'view', '--json', 'assets,isDraft,tagName']
if tag:
    cmd.insert(2, tag)
out = subprocess.run(cmd, capture_output=True, text=True)
if out.returncode != 0:
    print(out.stderr); sys.exit(1)
rel = json.loads(out.stdout)
print('tag:', rel['tagName'], 'isDraft:', rel['isDraft'], 'assets:', len(rel['assets']))
fails = []
for a in rel['assets']:
    p = os.path.join(directory, a['name'])
    if not os.path.exists(p):
        print('MISSING local', a['name']); fails.append(a['name']); continue
    data = open(p, 'rb').read()
    h = hashlib.sha256(data).hexdigest()
    remote = a['digest'].removeprefix('sha256:')
    ok = h == remote and len(data) == a['size']
    print('PASS' if ok else 'FAIL', a['name'], len(data), a['size'], 'hash_ok:', h == remote)
    if not ok:
        fails.append(a['name'])
print('RESULT', 'FAIL ' + str(fails) if fails else 'ALL PASS')
sys.exit(1 if fails else 0)
