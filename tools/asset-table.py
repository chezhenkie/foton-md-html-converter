import hashlib, os, sys
d = sys.argv[1]
names = [
    'foton-md-html-converter-x64.exe',
    'foton-md-html-converter-arm64.exe',
    'foton-md-html-converter-linux-x64',
    'foton-md-html-converter-linux-arm64',
    'foton-md-html-converter-macos-arm64',
    'foton-md-html-converter-windows-x86_64-setup.exe',
    'foton-md-html-converter-windows-aarch64-setup.exe',
]
for n in names:
    p = os.path.join(d, n)
    if not os.path.exists(p):
        print('MISSING', n)
        continue
    data = open(p, 'rb').read()
    print(f'| {n} | {len(data)/1e6:.2f} MB | {hashlib.sha256(data).hexdigest().upper()} |')
