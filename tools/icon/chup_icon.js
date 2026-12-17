// Chụp PNG và favicon.ico từ SVG do logo_qlaw.py sinh, nền trong suốt; dựng ảnh xem trước cũ / mới / QHome.
// Chạy từ gốc repo, sau `python3 tools/icon/logo_qlaw.py`:
//
//   node tools/icon/chup_icon.js [icon-cu-512.png] [icon-qhome-512.png]
//
// Cần Playwright (Chromium) cài sẵn trên máy; công cụ chỉ dùng khi đổi icon, máy chủ web không cần.
// Hai tham số tùy chọn chỉ dùng cho ảnh xem trước (docs/anh/icon-qlaw-xem-truoc.png).
'use strict';
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const GOC = path.resolve(__dirname, '..', '..');
const NGUON = path.join(__dirname, 'nguon');
const ICONS = path.join(GOC, 'src', 'web', 'icons');

// [file nguồn, cạnh px, file đích]
const VIEC = [
  ['o-nho.svg', 16, 'favicon-16.png'],
  ['o-nho.svg', 32, 'favicon-32.png'],
  ['o-nho.svg', 48, 'favicon-48.png'],
  ['o.svg', 180, 'apple-touch-icon.png'],
  ['o.svg', 192, 'icon-192.png'],
  ['o.svg', 512, 'icon-512.png'],
  ['maskable.svg', 512, 'icon-maskable-512.png'],
];

function dataUrl(file) {
  const ext = path.extname(file).toLowerCase();
  const mime = ext === '.svg' ? 'image/svg+xml' : 'image/png';
  return `data:${mime};base64,${fs.readFileSync(file).toString('base64')}`;
}

// Vẽ SVG lên canvas đúng cỡ đích rồi lấy PNG: trình duyệt tự khử răng cưa, nền trong suốt.
async function chup(page, svgFile, canh) {
  const b64 = await page.evaluate(
    async ([src, n]) => {
      const img = new Image();
      img.src = src;
      await img.decode();
      const c = document.createElement('canvas');
      c.width = c.height = n;
      c.getContext('2d').drawImage(img, 0, 0, n, n);
      return c.toDataURL('image/png').split(',')[1];
    },
    [dataUrl(svgFile), canh],
  );
  return Buffer.from(b64, 'base64');
}

// ICO chứa thẳng các PNG (Windows Vista trở lên, mọi trình duyệt hiện nay đều đọc được).
function ico(pngs) {
  const head = Buffer.alloc(6);
  head.writeUInt16LE(0, 0);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pngs.length, 4);
  const dirs = [];
  let off = 6 + 16 * pngs.length;
  for (const [n, buf] of pngs) {
    const d = Buffer.alloc(16);
    d.writeUInt8(n >= 256 ? 0 : n, 0);
    d.writeUInt8(n >= 256 ? 0 : n, 1);
    d.writeUInt16LE(1, 4); // planes
    d.writeUInt16LE(32, 6); // bit màu
    d.writeUInt32LE(buf.length, 8);
    d.writeUInt32LE(off, 12);
    off += buf.length;
    dirs.push(d);
  }
  return Buffer.concat([head, ...dirs, ...pngs.map(([, b]) => b)]);
}

async function xemTruoc(page, cu, qhome) {
  const moi = dataUrl(path.join(ICONS, 'icon-512.png'));
  const nho = dataUrl(path.join(ICONS, 'favicon-32.png'));
  const nho16 = dataUrl(path.join(ICONS, 'favicon-16.png'));
  const hang = (ten, src, src32, src16) => `<div class="h"><b>${ten}</b>${[256, 64]
    .map((n) => `<img src="${src}" width="${n}" height="${n}">`)
    .join('')}<img src="${src32 || src}" width="32" height="32"><img src="${src16 || src}" width="16" height="16"></div>`;
  const khoi = (nen, chu) => `<section style="background:${nen};color:${chu}">${[
    cu && hang('Cũ', dataUrl(cu)),
    hang('Mới · QLaw', moi, nho, nho16),
    qhome && hang('QHome', dataUrl(qhome)),
  ]
    .filter(Boolean)
    .join('')}</section>`;
  await page.setContent(`<style>body{margin:0;width:max-content;font:600 15px system-ui,sans-serif;display:flex}
section{padding:24px 28px;display:flex;flex-direction:column;gap:18px}
.h{display:flex;align-items:center;gap:22px}.h b{width:96px}</style>${khoi('#17171a', '#eee')}${khoi('#f4f1ec', '#222')}`);
  await page.waitForTimeout(200);
  const el = await page.$('body');
  const out = path.join(GOC, 'docs', 'anh', 'icon-qlaw-xem-truoc.png');
  await el.screenshot({ path: out });
  return out;
}

(async () => {
  const [cu, qhome] = process.argv.slice(2);
  const browser = await chromium.launch();
  const page = await browser.newPage({ deviceScaleFactor: 1, viewport: { width: 1200, height: 860 } });
  try {
    const ra = {};
    for (const [src, n, dst] of VIEC) {
      const buf = await chup(page, path.join(NGUON, src), n);
      fs.writeFileSync(path.join(ICONS, dst), buf);
      ra[dst] = buf;
      console.log(`${dst} ${n}x${n} ${buf.length} B`);
    }
    const icoBuf = ico([
      [16, ra['favicon-16.png']],
      [32, ra['favicon-32.png']],
      [48, ra['favicon-48.png']],
    ]);
    fs.writeFileSync(path.join(ICONS, 'favicon.ico'), icoBuf);
    console.log(`favicon.ico 16/32/48 ${icoBuf.length} B`);
    console.log('xem trước:', path.relative(GOC, await xemTruoc(page, cu, qhome)));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
