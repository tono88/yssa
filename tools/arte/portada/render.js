// uso: node render.js entrada.svg salida.png ancho alto
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
(async () => {
  const [,, inp, out, w, h] = process.argv;
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: +w, height: +h }, deviceScaleFactor: 1 });
  const svg = fs.readFileSync(inp, 'utf8');
  await p.setContent(`<html><body style="margin:0;background:transparent">${svg}</body></html>`, { waitUntil: 'load' });
  await p.evaluate(() => { const s = document.querySelector('svg'); s.setAttribute('width', innerWidth); s.setAttribute('height', innerHeight); s.style.display='block'; });
  await p.evaluate(() => document.fonts.ready);
  await p.waitForTimeout(300);
  await p.screenshot({ path: out, omitBackground: true, timeout: 600000 });
  await b.close();
})();
