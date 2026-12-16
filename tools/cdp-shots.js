const fs = require('fs');
// Usage: node cdp-shots.js <page-url> <output-dir> [cdp-port]
// Needs a Chromium started with --remote-debugging-port=<port> (default 9333).
const URL = process.argv[2];
const OUT = process.argv[3] ? process.argv[3] + (process.argv[3].endsWith('/') ? '' : '/') : null;
const PORT = process.argv[4] || '9333';
if (!URL || !OUT) { console.error('usage: node cdp-shots.js <page-url> <output-dir> [cdp-port]'); process.exit(1); }
fs.mkdirSync(OUT, { recursive: true });
const sleep = ms => new Promise(r => setTimeout(r, ms));
(async () => {
  const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
  const page = list.find(t => t.type === 'page');
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  let id = 0; const pending = new Map();
  ws.onmessage = ev => { const m = JSON.parse(ev.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } };
  const send = (method, params = {}) => new Promise(res => { const mid = ++id; pending.set(mid, res); ws.send(JSON.stringify({ id: mid, method, params })); });
  const evalJs = async expr => { const r = await send('Runtime.evaluate', { expression: expr, returnByValue: true }); if (r.result.exceptionDetails) console.log('ERR', JSON.stringify(r.result.exceptionDetails).slice(0, 250)); return r.result.result.value; };

  async function shot(name, w, h, setup, clip) {
    await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    await send('Page.navigate', { url: URL });
    await sleep(1100);
    await evalJs(setup);
    await sleep(300);
    let params = { format: 'png' };
    if (clip) params.clip = clip;
    const s = await send('Page.captureScreenshot', params);
    fs.writeFileSync(OUT + name, Buffer.from(s.result.data, 'base64'));
    console.log('wrote', name, w, h, clip ? JSON.stringify(clip) : '');
  }

  const darkHarbor = `MenuBar.setValues({mode:'dark',dark:'harbor'});`;
  await shot('readme-harbor.png', 1200, 820, darkHarbor);
  await shot('demo-harbor.png', 1200, 1080, darkHarbor);
  await shot('readme-bar-dark.png', 1600, 500, darkHarbor, { x: 0, y: 0, width: 1600, height: 48, scale: 1 });

  // menu shot: probe rect first at 1200x500
  await send('Emulation.setDeviceMetricsOverride', { width: 1200, height: 500, deviceScaleFactor: 1, mobile: false });
  await send('Page.navigate', { url: URL });
  await sleep(1100);
  await evalJs(darkHarbor + `document.getElementById('theme-btn').click();`);
  await sleep(300);
  const rect = await evalJs(`(()=>{const r=document.getElementById('theme-menu').getBoundingClientRect();return{x:r.x,y:r.y,width:r.width,height:r.height};})()`);
  console.log('menu rect', JSON.stringify(rect));
  let cx = Math.round(rect.x - 270);
  cx = Math.max(0, Math.min(cx, 1200 - 880));
  const clip = { x: cx, y: 0, width: 880, height: 500, scale: 1 };
  const s = await send('Page.captureScreenshot', { format: 'png', clip });
  fs.writeFileSync(OUT + 'readme-menu-dark.png', Buffer.from(s.result.data, 'base64'));
  console.log('wrote readme-menu-dark.png clip', JSON.stringify(clip));
  ws.close();
  process.exit(0);
})().catch(e => { console.error(e); process.exit(1); });
