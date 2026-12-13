// Phần tăng cường cho trang tra cứu. Không có file này trang vẫn dùng được:
// tìm, lọc, mục lục, liên kết nguồn đều là HTML thuần.
(() => {
  const d = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  d.classList.add('js');

  /* Sáng tối theo giờ máy người xem: sáng từ 06:00, tối từ 18:00. Nút đổi vòng: theo giờ, sáng, tối. */
  const MODE = { auto: 'Theo giờ', light: 'Sáng', dark: 'Tối' };
  const byHour = () => { const h = new Date().getHours(); return h >= 6 && h < 18 ? 'light' : 'dark'; };
  let pref = d.dataset.pref in MODE ? d.dataset.pref : 'auto';
  const btn = $('#modeBtn'), txt = $('#modeTxt');
  function apply(anim) {
    const m = pref === 'auto' ? byHour() : pref;
    const set = () => { d.dataset.mode = m; d.dataset.pref = pref; };
    if (anim && m !== d.dataset.mode && document.startViewTransition && !still.matches) {
      d.classList.add('wipe');
      document.startViewTransition(set).finished.finally(() => d.classList.remove('wipe'));
    } else set();
    if (txt) txt.textContent = MODE[pref];
    if (btn) btn.title = 'Chế độ màu: ' + MODE[pref] + '. Bấm để đổi.';
  }
  if (btn) {
    btn.hidden = false;
    btn.addEventListener('click', () => {
      pref = { auto: 'light', light: 'dark', dark: 'auto' }[pref];
      try { localStorage.setItem('luat-mode', pref); } catch (e) { /* không lưu được thì vẫn đổi trong phiên */ }
      apply(true);
    });
  }
  apply(false);
  setInterval(() => { if (pref === 'auto') apply(true); }, 60000);
  addEventListener('storage', e => { if (e.key === 'luat-mode' && e.newValue in MODE) { pref = e.newValue; apply(false); } });

  /* Chiều cao thanh đầu trang, để mục lục dính và điểm nhảy không bị che */
  const top = $('.top');
  if (top && 'ResizeObserver' in window) {
    new ResizeObserver(() => d.style.setProperty('--topH', top.offsetHeight + 'px')).observe(top);
  }

  /* Ánh bóng sơn mài chạy theo con trỏ */
  const hero = $('.hero');
  if (hero) hero.addEventListener('pointermove', e => {
    const r = hero.getBoundingClientRect();
    hero.style.setProperty('--mx', e.clientX - r.left + 'px');
    hero.style.setProperty('--my', e.clientY - r.top + 'px');
  });

  /* Ánh sáng trên tấm kính đi theo con trỏ (gộp theo khung hình để nhẹ máy) */
  const GLASS = '.hit,.box,.toc,.filters,.empty,.facts>div,.chip,.pager a';
  let glEl = null, glX = 0, glY = 0, glRaf = 0;
  if (matchMedia('(hover:hover)').matches) document.addEventListener('pointermove', e => {
    const el = e.target.closest && e.target.closest(GLASS);
    if (glEl && glEl !== el) { glEl.style.removeProperty('--px'); glEl.style.removeProperty('--py'); }
    glEl = el; glX = e.clientX; glY = e.clientY;
    if (el && !glRaf) glRaf = requestAnimationFrame(() => {
      glRaf = 0; if (!glEl) return;
      const r = glEl.getBoundingClientRect();
      glEl.style.setProperty('--px', glX - r.left + 'px'); glEl.style.setProperty('--py', glY - r.top + 'px');
    });
  }, { passive: true });

  /* Hiện dần khi cuộn tới: vạch vàng dưới tiêu đề mục, thẻ số liệu, nhãn loại văn bản */
  const rv = $$('h2.sec,.facts,.chips');
  for (const c of $$('.chips')) $$('.chip', c).forEach((x, i) => x.style.setProperty('--i', i));
  if ('IntersectionObserver' in window) {
    const ro = new IntersectionObserver(es => { for (const e of es) if (e.isIntersecting) { e.target.classList.add('seen'); ro.unobserve(e.target); } }, { rootMargin: '0px 0px -8% 0px' });
    for (const el of rv) ro.observe(el);
  } else for (const el of rv) el.classList.add('seen');

  /* Nút lên đầu trang */
  const up = $('.totop');
  if (up) {
    up.hidden = false;
    const tog = () => up.classList.toggle('show', scrollY > 600);
    addEventListener('scroll', tog, { passive: true }); tog();
    up.addEventListener('click', e => { e.preventDefault(); scrollTo({ top: 0, behavior: still.matches ? 'auto' : 'smooth' }); });
  }

  /* Nút tìm báo đang gửi */
  for (const f of $$('form.q')) f.addEventListener('submit', () => { const b = $('.btn', f); if (b) b.classList.add('busy'); });
  addEventListener('pageshow', () => { for (const b of $$('.btn.busy')) b.classList.remove('busy'); });

  /* Kết quả vào lần lượt */
  for (const r of $$('.res')) r.classList.add('in');

  /* Mục lục: vạch đỏ trượt tới Điều đang đọc */
  const toc = $('.toc');
  if (toc) {
    const nav = $('nav', toc), links = new Map($$('a.lv3', toc).map(a => [a.getAttribute('href').slice(1), a]));
    if (matchMedia('(max-width:1080px)').matches) toc.open = false;
    let cur = null;
    const mark = id => {
      const a = links.get(id); if (!a || a === cur) return;
      if (cur) cur.classList.remove('on');
      cur = a; a.classList.add('on');
      nav.style.setProperty('--y', a.offsetTop + 'px'); nav.style.setProperty('--h', a.offsetHeight + 'px');
      const t = a.offsetTop - nav.clientHeight / 2;
      if (toc.open && (a.offsetTop < nav.scrollTop || a.offsetTop > nav.scrollTop + nav.clientHeight - 40)) nav.scrollTo({ top: t, behavior: still.matches ? 'auto' : 'smooth' });
    };
    if ('IntersectionObserver' in window) {
      const spy = new IntersectionObserver(es => { for (const e of es) if (e.isIntersecting) mark(e.target.id); }, { rootMargin: '-20% 0px -65% 0px' });
      for (const el of $$('.art[id]')) spy.observe(el);
    }
    toc.addEventListener('toggle', () => { if (cur) { nav.style.setProperty('--y', cur.offsetTop + 'px'); nav.style.setProperty('--h', cur.offsetHeight + 'px'); } });
    if (location.hash) mark(decodeURIComponent(location.hash.slice(1)));
  }
  /* Nhảy tới Điều trong cùng trang: nháy nền một nhịp */
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href^="#"]'); if (!a) return;
    const el = document.getElementById(decodeURIComponent(a.getAttribute('href').slice(1)));
    if (!el || !el.classList.contains('art')) return;
    el.classList.remove('flash'); void el.offsetWidth; el.classList.add('flash');
  });

  /* Chép trích dẫn: nội dung Điều kèm dòng nguồn */
  let tt;
  const toast = m => {
    let t = $('#toast');
    if (!t) { t = document.createElement('div'); t.id = 'toast'; t.className = 'toast'; t.setAttribute('role', 'status'); document.body.append(t); void t.offsetWidth; }
    t.textContent = m; t.classList.add('show'); clearTimeout(tt); tt = setTimeout(() => t.classList.remove('show'), 2200);
  };
  const cite = $('[data-cite]');
  for (const c of $$('.copy')) {
    c.hidden = false;
    const label = $('span', c), idle = label.textContent;
    c.addEventListener('click', async () => {
      const art = c.closest('.art'), head = $('h4', art).firstChild.textContent + ' ' + $('h4 .t', art).textContent;
      const body = $$('p,tr', art).map(p => p.innerText).join('\n');
      const text = head.trim() + '\n' + body + '\n\n' + head.trim() + ', ' + (cite ? cite.dataset.cite : '');
      try {
        await navigator.clipboard.writeText(text);
        c.classList.add('done'); label.textContent = 'Đã chép'; toast('Đã chép ' + $('h4', art).firstChild.textContent.replace(/\.$/, '') + ' kèm nguồn');
      } catch (e) { toast('Trình duyệt không cho chép. Hãy bôi đen để chép tay.'); }
      setTimeout(() => { c.classList.remove('done'); label.textContent = idle; }, 1800);
    });
  }

  /* Con ấn nện xuống khi phiếu nguồn hiện ra, phiếu rung một nhịp */
  const st = $('.stamp'), box = $('.box');
  if (st && box && 'IntersectionObserver' in window && !still.matches) {
    st.style.opacity = 0;
    const io = new IntersectionObserver(es => {
      if (!es[0].isIntersecting) return;
      io.disconnect(); st.style.opacity = ''; st.classList.add('go');
      setTimeout(() => box.classList.add('thud'), 150);
    }, { threshold: .6 });
    io.observe(box);
  }
})();
