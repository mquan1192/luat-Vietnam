// Phần tăng cường cho trang tra cứu. Không có file này trang vẫn dùng được:
// tìm, lọc, mục lục, liên kết nguồn đều là HTML thuần.
// Chữ hiện ra đi qua T(): bản tiếng Anh, tiếng Nhật nạp /static/dich-*.js trước file này. Câu mới thì
// thêm một mục vào src/web/dich/js.txt.
const T = (s, ...a) => ((window.QLAW_DICH || {})[s] || s).replace(/\{(\d)\}/g, (_, i) => a[i - 1]);
const LOC = { en: 'en-GB', ja: 'ja-JP' }[document.documentElement.lang] || 'vi-VN';
(() => {
  const d = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  d.classList.add('js');

  /* Sáng tối và chữ to. Lựa chọn nằm ở cookie `qhome_ui`, chung cho mọi trang QHome (qhome/qhome-ui.js); vẫn ghi
     thêm localStorage để khi trình duyệt chặn cookie thì trang này còn nhớ. Chỉ ghi khi người dùng bấm.
     Nấc auto: sáng từ lúc mặt trời mọc tới lúc lặn, qlawTroi ở đầu trang; trình duyệt hoặc Dark Reader ép nền
     tối cũng không đổi. Nút có hai bản: bày sẵn và trong Cài đặt. */
  const tuDong = () => (window.qlawTroi(Date.now()) ? 'light' : 'dark');
  const CHON = ['auto', 'light', 'dark'];
  let pref = CHON.includes(d.dataset.pref) ? d.dataset.pref : 'auto';
  const chuTo = () => d.dataset.chuTo === '1';
  function apply(anim) {
    const m = pref === 'auto' ? tuDong() : pref;
    const set = () => { d.dataset.mode = m; d.dataset.pref = pref; };
    for (const x of $$(`.modebtn input[value=${pref}]`)) x.checked = true;
    for (const x of $$('button[data-chu-to]')) x.setAttribute('aria-pressed', chuTo());
    if (anim && m !== d.dataset.mode && document.startViewTransition && !still.matches) {
      d.classList.add('wipe');
      const vt = document.startViewTransition(set);
      vt.ready.catch(() => {}); /* đổi liên tiếp: lần trước bị bỏ hiệu ứng, màu vẫn đổi đúng */
      vt.finished.catch(() => {}).finally(() => d.classList.remove('wipe'));
    } else set();
  }
  const datTo = bat => { if (bat) d.dataset.chuTo = '1'; else delete d.dataset.chuTo; };
  const ghi = () => {
    window.qhomeUi.write({ theme: pref, big: chuTo() });
    try {
      localStorage.setItem('luat-mode', pref);
      if (chuTo()) localStorage.setItem('luat-chu-to', '1'); else localStorage.removeItem('luat-chu-to');
    } catch (e) { /* không lưu được thì vẫn đổi trong phiên */ }
  };
  for (const b of $$('.modebtn')) b.addEventListener('change', e => { pref = e.target.value; ghi(); apply(true); });
  for (const b of $$('button[data-chu-to]')) b.addEventListener('click', () => { datTo(!chuTo()); ghi(); apply(false); });
  apply(false);
  setInterval(() => { if (pref === 'auto') apply(true); }, 60000);
  /* Đổi ở trang QHome khác hoặc ở thẻ khác: quay lại thẻ này thì theo */
  const doc = () => {
    const u = window.qhomeUi.read();
    if (document.visibilityState !== 'visible' || !u || (u.theme === pref && u.big === chuTo())) return;
    pref = u.theme; datTo(u.big); apply(false);
  };
  document.addEventListener('visibilitychange', doc);
  addEventListener('pageshow', doc);

  /* Chiều cao thanh đầu trang, để mục lục dính và điểm nhảy không bị che */
  const top = $('.top');
  if (top) d.style.setProperty('--topH', top.offsetHeight + 'px');
  if (top && 'ResizeObserver' in window) {
    new ResizeObserver(() => d.style.setProperty('--topH', top.offsetHeight + 'px')).observe(top);
  }

  /* Menu đầu trang do qhome/menu.js lo. Bấm một liên kết trong menu thì đóng menu: nhiều liên kết trỏ tới mục ngay
     trên trang đang mở, không đóng thì bảng che mất chỗ vừa nhảy tới. menu.js đóng mọi menu khi nhận phím Esc. */
  const dongMenu = () => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
  document.addEventListener('click', e => { if (e.target.closest('.top .qh-bang a') && !e.ctrlKey && !e.metaKey && !e.shiftKey) dongMenu(); });

  /* Hiện dần khi cuộn tới: vạch vàng dưới tiêu đề mục, thẻ số liệu, nhãn loại văn bản */
  const rv = $$('h2.sec,.facts,.chips,.ve-do');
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

  /* Màn hẹp: thu phần "Cách xem, sắp xếp" để kết quả lên sớm; màn rộng luôn mở */
  const hep = matchMedia('(max-width:760px)');
  const thuGon = () => { for (const d of $$('.cxem')) d.open = !hep.matches || 'mo' in d.dataset; };
  if (hep.matches) thuGon();
  hep.addEventListener('change', thuGon);

  /* Màn 2K: phần ví dụ của thẻ trả lời đứng ở cột phải nên mở sẵn */
  if (matchMedia('(min-width:2200px)').matches) for (const x of $$('.srr>.soan>.kd-n>details')) x.open = true;

  /* Trang liệt kê các câu trả lời: mở đúng thẻ mà địa chỉ trỏ tới */
  if ($('.kd-dai')) {
    const moThe = () => {
      const el = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
      if (el && el.matches('details.kd-dai')) { el.open = true; el.scrollIntoView(); }
    };
    addEventListener('hashchange', moThe); moThe();
    document.addEventListener('click', e => {
      const a = e.target.closest('.soan-ml a');
      if (a && a.getAttribute('href') === location.hash) moThe();
    });
  }

  /* Robot chờ "AI chọn": cuộn khuất thì dừng */
  if ('IntersectionObserver' in window) for (const rb of $$('.rb')) {
    new IntersectionObserver(es => { for (const e of es) rb.classList.toggle('nghi', !e.isIntersecting); }).observe(rb);
  }

  /* Bảng rộng hơn khung: vào được bằng bàn phím để cuộn ngang */
  const bangCuon = () => {
    for (const el of $$('.tblw,main table')) {
      const cuon = el.scrollWidth > el.clientWidth + 1;
      if (cuon && !el.hasAttribute('tabindex')) {
        el.tabIndex = 0;
        if (el.tagName !== 'TABLE') el.setAttribute('role', 'region');
        if (!el.hasAttribute('aria-label')) el.setAttribute('aria-label', T('Bảng cuộn ngang được'));
      } else if (!cuon) el.removeAttribute('tabindex');
    }
  };
  bangCuon();
  /* Bề rộng bảng đổi khi nạp xong phông hoặc xoay máy. */
  const doRong = new ResizeObserver(bangCuon);
  for (const el of $$('.tblw,main table')) { doRong.observe(el); if (el.firstElementChild) doRong.observe(el.firstElementChild); }

  /* Kết quả vào lần lượt */
  for (const r of $$('.res')) r.classList.add('in');

  /* Khối "AI chọn": trang đã có kết quả nhanh, khối này gọi máy chủ chấm lại rồi điền vào khung giữ chỗ */
  $$('.aichon[data-ai]').forEach(box => {
    const xong = html => { box.innerHTML = html; box.removeAttribute('aria-busy'); };
    const cho = $('.aichon-cho', box), het = Date.now() + 300000;
    const bao = t => { if (cho && t && cho.textContent !== t) cho.textContent = t; };
    /* 202 = còn chờ (thân là câu trạng thái), hỏi lại sau Retry-After giây để giữ chỗ. Máy đông, đang khởi động lại
       hoặc rớt mạng thì tự thử lại, tối đa 5 phút. */
    const hoi = async () => {
      let ma = 0, chu = '', lai = 0;
      try {
        const r = await fetch(box.dataset.ai, { signal: AbortSignal.timeout(15000) });
        ma = r.status; lai = +r.headers.get('Retry-After') || 0; chu = await r.text();
      } catch (e) { ma = 0; }
      if (ma === 200) { xong(chu); box.classList.add('aichon-co'); return; }
      if (Date.now() < het && [0, 202, 429, 502, 503, 504].includes(ma)) {
        /* 202 kèm Retry-After lớn hơn 0 = còn đứng sau người khác: khung đứng yên cho tới lượt */
        box.classList.toggle('aichon-xep', ma === 202 && lai > 0);
        bao(ma === 202 ? chu : ma ? T('Máy chủ đang đông, trang sẽ tự thử lại…') : T('Mất kết nối, trang đang tự nối lại…'));
        setTimeout(hoi, ma === 202 ? Math.max(400, lai * 1000) : 3000 + Math.random() * 2000);
        return;
      }
      box.classList.add('aichon-loi');
      $('.kd-p', box)?.remove();
      $('.kd-n', box).innerHTML = `<p class="aichon-k"><span>${T('AI chưa trả lời được câu này. Các kết quả bên dưới vẫn đủ.')}</span></p>`;
      box.removeAttribute('aria-busy');
    };
    if (!('xong' in box.dataset)) hoi();
    box.addEventListener('click', e => {
      const nut = e.target.closest('.aichon-sai');
      if (nut && nut.getAttribute('aria-disabled') !== 'true') moBaoSai(box, nut);
    });
  });

  /* Dòng cách tìm và từng ô ở công cụ tính: rê chuột vào chữ i thì mở ô ghi chú, bấm hoặc chạm thì ghim lại; Esc, bấm ra ngoài hoặc rời ô thì đóng.
     Tắt JavaScript thì CSS tự mở khi rê chuột hoặc đưa tiêu điểm vào. */
  document.querySelectorAll('.ctim,.ct-i').forEach(ct => {
    const nut = $('button', ct);
    let ghim = false, hen = 0;
    const mo = v => { clearTimeout(hen); ct.classList.toggle('mo', v); nut.setAttribute('aria-expanded', v); if (!v) ghim = false; };
    ct.addEventListener('pointerover', e => { if (e.pointerType === 'mouse' && e.target.closest('button,.ctim-n,.ct-in')) mo(true); });
    ct.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse' && !ghim) hen = setTimeout(mo, 180, false); });
    nut.addEventListener('click', () => { const g = !ghim; mo(g); ghim = g; });
    nut.addEventListener('focus', () => { if (nut.matches(':focus-visible')) mo(true); });
    ct.addEventListener('focusout', e => { if (!ct.contains(e.relatedTarget)) mo(false); });
    addEventListener('pointerdown', e => { if (!ct.contains(e.target)) mo(false); });
    addEventListener('keydown', e => { if (e.key === 'Escape') mo(false); });
  });

  /* Hộp báo kết quả sai: phải viết góp ý rồi kéo thanh từ trái sang phải mới gửi, để không gửi nhầm.
     Thanh kéo là <input type=range> trong suốt phủ lên hình vẽ, nên bàn phím và trình đọc màn hình dùng được. */
  function moBaoSai(box, nut) {
    if (box.hopBaoSai) { box.hopBaoSai.showModal(); return; }
    const IT = 10, NHIEU = 500; /* trùng GOP_Y_IT_NHAT, GOP_Y_NHIEU_NHAT ở nhat_ky.rs */
    const [goc, cau] = box.dataset.ai.split('/tim/ai?');
    const hop = document.createElement('dialog');
    hop.className = 'baosai';
    hop.setAttribute('aria-labelledby', 'bsT');
    hop.setAttribute('aria-describedby', 'bsM');
    hop.innerHTML = `<h2 id="bsT">${T('Báo kết quả sai')}</h2>
<p id="bsM">${T('Góp ý được gửi cho người phụ trách trang để đọc lại điều luật. Kết quả không tự đổi.')}</p>
<p class="bs-q"><span>${T('Câu tìm')}</span> <b translate="no"></b></p>
<label for="bsN">${T('Sai ở chỗ nào? (bắt buộc)')}</label>
<textarea id="bsN" rows="4" maxlength="${NHIEU}" aria-describedby="bsG" placeholder="${T('Ví dụ: điều này đã hết hiệu lực, hoặc phải là Luật Đất đai 2024')}"></textarea>
<p class="bs-g" id="bsG"><span>${T('Không ghi số điện thoại, thư điện tử, liên kết.')}</span><span class="num bs-n"></span></p>
<p class="bs-loi" role="alert"></p>
<div class="keo"><span class="keo-chu" aria-hidden="true"></span><i aria-hidden="true"></i><input type="range" min="0" max="100" value="0" aria-label="${T('Kéo sang phải để gửi')}"></div>
<button type="button" class="bs-huy">${T('Không gửi, đóng lại')}</button>`;
    $('.bs-q b', hop).textContent = new URLSearchParams(cau).get('q') || '';
    const o = $('textarea', hop), keo = $('.keo', hop), thanh = $('input', hop), chu = $('.keo-chu', hop);
    const loi = $('.bs-loi', hop), dem = $('.bs-n', hop);
    let dangGui = false, chuot = null; /* chuot: null = không có ngón tay hay chuột; true = nắm đúng núm */
    const dat = v => { thanh.value = v; keo.style.setProperty('--v', v / 100); };
    const xem = () => {
      const n = o.value.replace(/\s/g, '').length, du = n >= IT;
      thanh.disabled = !du || dangGui;
      keo.classList.toggle('keo-khoa', !du);
      if (!du) dat(0);
      dem.textContent = du ? o.value.length + '/' + NHIEU : T('Cần thêm {1} ký tự', IT - n);
      chu.textContent = dangGui ? T('Đang gửi…') : du ? T('Kéo sang phải để gửi') : T('Viết góp ý trước, rồi kéo để gửi');
    };
    const gui = async () => {
      if (dangGui) return;
      dangGui = true; loi.textContent = ''; dat(100); xem();
      let ma = 0;
      try {
        /* Gửi cả bộ lọc: máy chủ chỉ nhận câu mà nó vừa trả khối AI. 409 = khối này đã cũ. */
        const than = new URLSearchParams(cau);
        than.set('noi_dung', o.value);
        ma = (await fetch(goc + '/phan-hoi', { method: 'POST', body: than, signal: AbortSignal.timeout(15000) })).status;
      } catch (e) { ma = 0; }
      dangGui = false;
      if (ma === 204) {
        /* Không dùng disabled: đóng hộp thì con trỏ bàn phím về lại nút này. */
        nut.setAttribute('aria-disabled', 'true');
        nut.textContent = T('Đã gửi góp ý, cảm ơn anh chị');
        hop.close(); hop.remove();
        return;
      }
      dat(0); xem();
      loi.textContent = ma === 409 ? T('Kết quả này đã cũ. Chép lại góp ý, tải lại trang rồi gửi.')
        : ma === 422 ? T('Góp ý quá ngắn, hoặc có số điện thoại, thư điện tử, liên kết. Sửa lại rồi kéo.')
          : ma === 429 ? T('Đang có nhiều người gửi. Chờ một phút rồi kéo lại.')
            : T('Chưa gửi được. Kiểm tra mạng rồi kéo lại.');
      thanh.focus();
    };
    o.addEventListener('input', () => { loi.textContent = ''; xem(); });
    /* Chạm vào giữa thanh làm núm nhảy tới đó: chỉ nhận khi nắm đúng núm (rộng 56px). */
    thanh.addEventListener('pointerdown', e => {
      const r = thanh.getBoundingClientRect(), x = e.clientX - r.left - thanh.value / 100 * (r.width - 56);
      chuot = x >= 0 && x <= 56;
      keo.classList.toggle('keo-nam', chuot);
    });
    thanh.addEventListener('input', () => dat(chuot === false ? 0 : +thanh.value));
    const tha = () => {
      if (chuot === null) return;
      const du = chuot && +thanh.value >= 97;
      chuot = null; keo.classList.remove('keo-nam');
      if (du) gui(); else if (!dangGui) dat(0);
    };
    /* Đợi trình duyệt cập nhật giá trị cuối rồi mới xét. */
    for (const t of ['pointerup', 'pointercancel']) addEventListener(t, () => setTimeout(tha));
    /* Trình đọc màn hình trên điện thoại tăng thanh bằng cử chỉ, không có pointer. */
    thanh.addEventListener('change', () => { if (chuot === null && +thanh.value >= 100) gui(); });
    /* Bàn phím: mỗi lần bấm mũi tên đi 10%, phím End không nhảy thẳng tới cuối. */
    thanh.addEventListener('keydown', e => {
      const b = { ArrowRight: 10, ArrowUp: 10, PageUp: 10, End: 10, ArrowLeft: -10, ArrowDown: -10, PageDown: -10, Home: -100 }[e.key];
      if (!b) return;
      e.preventDefault();
      dat(Math.max(0, Math.min(100, +thanh.value + b)));
      if (+thanh.value === 100) gui();
    });
    thanh.addEventListener('blur', () => { if (!dangGui) dat(0); });
    $('.bs-huy', hop).addEventListener('click', () => hop.close());
    /* Đóng rồi mở lại thì chữ đã viết còn nguyên. */
    hop.addEventListener('close', () => { if (!dangGui) dat(0); nut.focus(); });
    document.body.append(hop);
    box.hopBaoSai = hop;
    xem();
    hop.showModal();
    o.focus();
  }

  /* Mục lục: vạch đỏ trượt tới Điều đang đọc */
  const toc = $('.toc');
  let toDang = () => {}; /* tô lại mục đang đọc; `den` gọi khi cuộn xong */
  if (toc) {
    const nav = $('nav', toc), links = new Map($$('a.lv3', toc).map(a => [a.getAttribute('href').slice(1), a]));
    if (matchMedia('(max-width:1080px)').matches) toc.open = false;
    let cur = null;
    /* Văn bản dài nhiều chương: mục lục chỉ mở chương đang đọc, các chương khác thu lại một dòng.
       Bấm tên chương để mở chương đó; khi đang lọc bằng ô tìm trong văn bản thì hiện hết. */
    const chuong = $$('a.lv1', nav), cua = new Map();
    let moC = null;
    const moChuong = g => {
      if (!toc.classList.contains('thu') || g === moC) return;
      moC = g;
      for (const h of chuong) h.setAttribute('aria-expanded', h === g);
      for (const [a, h] of cua) a.classList.toggle('tc', h !== g);
    };
    if (chuong.length > 2 && links.size > 30) {
      toc.classList.add('thu');
      let g = null;
      for (const a of $$('a', nav)) { if (a.classList.contains('lv1')) g = a; else if (g) cua.set(a, g); }
      for (const h of chuong) h.addEventListener('click', () => moChuong(h));
      moChuong(chuong[0]);
    }
    const mark = id => {
      const a = links.get(id); if (!a || a === cur) return;
      if (cur) cur.classList.remove('on');
      cur = a; a.classList.add('on');
      if (cua.has(a)) moChuong(cua.get(a));
      nav.style.setProperty('--y', a.offsetTop + 'px'); nav.style.setProperty('--h', a.offsetHeight + 'px');
      const t = a.offsetTop - nav.clientHeight / 2;
      if (toc.open && (a.offsetTop < nav.scrollTop || a.offsetTop > nav.scrollTop + nav.clientHeight - 40)) nav.scrollTo({ top: t, behavior: still.matches ? 'auto' : 'smooth' });
    };
    if ('IntersectionObserver' in window) {
      /* Vùng đọc thường chạm hai điều cùng lúc, mỗi trình duyệt báo theo thứ tự khác nhau (Firefox tô nhầm điều
         trước): lấy điều cuối cùng đã bắt đầu ở phía trên vùng đọc. */
      const arts = $$('.art[id]'), thay = new Set();
      toDang = () => {
        const ds = arts.filter(a => thay.has(a)), moc = Math.max(innerHeight * .2, pad() + 8);
        const el = ds.filter(a => a.getBoundingClientRect().top <= moc).pop() || ds[0];
        if (el) mark(el.id);
      };
      const spy = new IntersectionObserver(es => {
        for (const e of es) { if (e.isIntersecting) thay.add(e.target); else thay.delete(e.target); }
        toDang();
      }, { rootMargin: '-20% 0px -65% 0px' });
      for (const el of arts) spy.observe(el);
    }
    toc.addEventListener('toggle', () => { if (cur) { nav.style.setProperty('--y', cur.offsetTop + 'px'); nav.style.setProperty('--h', cur.offsetHeight + 'px'); } });
    if (location.hash) mark(decodeURIComponent(location.hash.slice(1)));
  }
  /* Nhảy tới Điều trong cùng trang: nháy nền một nhịp */
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href^="#"]'); if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return;
    const id = decodeURIComponent(a.getAttribute('href').slice(1));
    const el = id && document.getElementById(id); if (!el) return;
    // Tự cuộn (đúng chỗ dù content-visibility đổi chiều cao), vẫn ghi neo lên thanh địa chỉ.
    // Gồm cả đích nằm sau phần nội dung dài (vd. nút Phiếu nguồn trên màn hẹp).
    if (el.closest('.body') || el.closest('.doc')) {
      e.preventDefault();
      /* Nhớ điều đang đọc để nút Quay lại về đúng chỗ. */
      const dang = $$('.body .art[id]').find(x => x.getBoundingClientRect().bottom > pad());
      history.replaceState(dang ? { cho: [dang.id, dang.getBoundingClientRect().top] } : null, '');
      history.pushState(null, '', '#' + id);
      den(el, pad());
    }
    if (!el.classList.contains('art')) return;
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
        c.classList.add('done'); label.textContent = T('Đã chép'); toast(T('Đã chép {1} kèm nguồn', $('h4', art).firstChild.textContent.replace(/\.$/, '')));
      } catch (e) { toast(T('Trình duyệt không cho chép. Hãy bôi đen để chép tay.')); }
      setTimeout(() => { c.classList.remove('done'); label.textContent = idle; }, 1800);
    });
  }

  /* In: nút ở mỗi điều chỉ in điều đó (kèm tên văn bản và Phiếu nguồn); nút đầu trang in cả văn bản */
  for (const b of $$('.inb')) {
    b.hidden = false;
    b.addEventListener('click', () => {
      const art = b.closest('.art');
      if (art) { document.body.classList.add('in1'); art.classList.add('in-nay'); }
      print();
    });
  }
  addEventListener('afterprint', () => {
    document.body.classList.remove('in1');
    for (const a of $$('.in-nay')) a.classList.remove('in-nay');
  });

  /* Cỡ chữ nội dung văn bản: 5 mức, nhớ trong trình duyệt (đầu trang đã đặt sẵn để không giật) */
  const co = $('.cochu');
  if (co) {
    co.hidden = false;
    const de = document.documentElement, [nho, lon] = $$('button', co);
    const ve = () => { const c = +(de.dataset.co || 2); nho.disabled = c <= 1; lon.disabled = c >= 5; };
    for (const b of [nho, lon]) b.addEventListener('click', () => {
      const c = Math.min(5, Math.max(1, +(de.dataset.co || 2) + +b.dataset.c));
      if (c === 2) delete de.dataset.co; else de.dataset.co = c;
      try { if (c === 2) localStorage.removeItem('luat-co'); else localStorage.setItem('luat-co', c); } catch (_) { /* chế độ riêng tư */ }
      ve();
    });
    ve();
  }

  /* Gợi ý khi gõ: thẻ trả lời, công cụ, câu hỏi có sẵn đáp án, số hiệu, tên luật. Bấm là mở thẳng.
     Ô vẫn là ô tìm thường: không chọn gợi ý thì Enter tìm đúng chữ đã gõ. */
  $$('input[data-gy]').forEach((inp, so) => {
    const url = inp.form.getAttribute('action').replace(/\/tim$/, '') + '/goi-y?q=';
    const o = inp.closest('.field') || inp.form, nho = new Map();
    const hop = document.createElement('div');
    hop.className = 'gyl'; hop.id = 'gy' + so; hop.hidden = true;
    hop.setAttribute('role', 'listbox'); hop.setAttribute('aria-label', T('Gợi ý'));
    /* Đặt ở cuối trang vì mảng tìm ở trang chủ cắt phần tràn ra ngoài. */
    document.body.append(hop);
    for (const [k, v] of [['role', 'combobox'], ['aria-autocomplete', 'list'], ['aria-expanded', 'false'], ['aria-controls', hop.id]]) inp.setAttribute(k, v);
    let tm, dang = -1;
    const dat = () => {
      if (hop.hidden) return;
      const r = o.getBoundingClientRect(), vv = window.visualViewport;
      const day = vv ? vv.offsetTop + vv.height : innerHeight;
      if (r.bottom < 0 || r.top > day) { dong(); return; }
      hop.style.left = r.left + 'px'; hop.style.top = r.bottom + 6 + 'px'; hop.style.width = r.width + 'px';
      hop.style.maxHeight = Math.max(120, day - r.bottom - 14) + 'px';
    };
    const chon = i => {
      dang = i;
      [...hop.children].forEach((a, k) => a.setAttribute('aria-selected', k === i));
      if (i < 0) inp.removeAttribute('aria-activedescendant');
      else { inp.setAttribute('aria-activedescendant', hop.children[i].id); hop.children[i].scrollIntoView({ block: 'nearest' }); }
    };
    const dong = () => { clearTimeout(tm); hop.hidden = true; inp.setAttribute('aria-expanded', 'false'); chon(-1); };
    const ve = list => {
      hop.replaceChildren(...list.filter(x => x[2] && x[2].startsWith('/')).map(([v, l, u], i) => {
        const a = document.createElement('a'), b = document.createElement('b'), n = document.createElement('small');
        a.id = hop.id + '-' + i; a.href = u; a.tabIndex = -1; a.setAttribute('role', 'option');
        b.textContent = v; n.textContent = l; a.append(b, n);
        return a;
      }));
      if (!hop.children.length || document.activeElement !== inp) { dong(); return; }
      hop.hidden = false; inp.setAttribute('aria-expanded', 'true'); chon(-1); dat();
    };
    const lay = async () => {
      const q = inp.value.trimStart();
      if (q.trim().length < 2) { dong(); return; }
      if (!nho.has(q)) {
        try {
          const r = await fetch(url + encodeURIComponent(q), { signal: AbortSignal.timeout(5000) });
          if (!r.ok) return;
          nho.set(q, await r.json());
        } catch (_) { return; /* mất mạng: bỏ qua gợi ý */ }
      }
      if (inp.value.trimStart() === q) ve(nho.get(q));
    };
    inp.addEventListener('input', () => { clearTimeout(tm); if (inp.value.trim().length < 2) dong(); else tm = setTimeout(lay, 140); });
    inp.addEventListener('keydown', e => {
      /* Đang gõ dở bằng bộ gõ (tiếng Nhật, một số bộ gõ tiếng Việt): phím là của bộ gõ. */
      if (e.isComposing) return;
      const n = hop.children.length;
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        if (hop.hidden) { if (e.key === 'ArrowDown') { e.preventDefault(); lay(); } return; }
        e.preventDefault();
        /* Đi hết danh sách thì về lại chữ đang gõ (-1). */
        chon((dang + 1 + (e.key === 'ArrowDown' ? 1 : n)) % (n + 1) - 1);
      } else if (e.key === 'Enter') {
        if (!hop.hidden && dang >= 0) { e.preventDefault(); hop.children[dang].click(); } else dong();
      } else if (e.key === 'Escape' && !hop.hidden) { e.preventDefault(); dong(); }
    });
    inp.addEventListener('blur', dong);
    /* Bấm vào gợi ý không làm ô tìm mất con trỏ, để danh sách còn đó tới khi bấm xong. */
    hop.addEventListener('mousedown', e => e.preventDefault());
    hop.addEventListener('click', () => setTimeout(dong));
    addEventListener('scroll', dat, { passive: true }); addEventListener('resize', dat);
    window.visualViewport?.addEventListener('resize', dat);
  });

  /* Bấm số khoản, điểm: chép đúng khoản / điểm kèm trích dẫn và nguồn (vẫn nhảy tới neo như liên kết thường) */
  document.addEventListener('click', async e => {
    const a = e.target.closest('a.kn'); if (!a) return;
    const p = a.parentElement, art = p.closest('.art'); if (!art) return;
    const dieu = $('h4', art).firstChild.textContent.replace(/\.$/, '').trim();
    const m = p.id.match(/-k(\d+)(?:-(.+))?$|-([a-zđ])$/) || [];
    const ps = [p]; let ten = dieu, n = p.nextElementSibling;
    if (p.classList.contains('k')) {
      ten = T('khoản {1} {2}', m[1], dieu);
      while (n && n.matches('p.d,p.g')) { ps.push(n); n = n.nextElementSibling; }
    } else {
      ten = m[1] ? T('điểm {1} khoản {2} {3}', m[2] || m[3], m[1], dieu) : T('điểm {1} {2}', m[2] || m[3], dieu);
      while (n && n.matches('p.gd')) { ps.push(n); n = n.nextElementSibling; }
    }
    const text = ps.map(x => x.innerText).join('\n') + '\n\n' + ten + ', ' + (cite ? cite.dataset.cite : '') + '\n' + location.origin + location.pathname + '#' + p.id;
    try { await navigator.clipboard.writeText(text); toast(T('Đã chép {1} kèm nguồn', ten)); } catch (_) { /* trình duyệt chặn: vẫn nhảy tới neo */ }
  });

  /* Cuộn cửa sổ để `el` nằm cách mép trên `off` px. Nội dung dài dùng content-visibility: các khối
     phía trên được dựng thật khi cuộn qua và đổi chiều cao, nên kiểm lại tới khi đứng yên bốn nhịp
     liền (Safari không tự neo cuộn, đúng chỗ rồi vẫn có thể trôi). Người đọc cuộn, bấm hay gõ phím
     thì thôi. Không dùng scrollIntoView vì nó cuộn cả khối cha. */
  const pad = () => parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) || 80;
  let henDen;
  const den = (el, off) => {
    clearTimeout(henDen);
    let n = 0, yen = 0;
    const fix = () => {
      const t = el.getBoundingClientRect().top;
      if (Math.abs(t - off) > 2) { yen = 0; scrollTo({ top: t + scrollY - off, behavior: 'instant' }); }
      else if (++yen > 3) { toDang(); return; }
      if (n++ < 14) henDen = setTimeout(fix, 90);
    };
    fix();
  };
  for (const t of ['wheel', 'touchstart', 'pointerdown', 'keydown']) addEventListener(t, () => clearTimeout(henDen), { capture: true, passive: true });
  /* Quay lại, đi tới, hoặc sửa neo trên thanh địa chỉ: trình duyệt tự cuộn theo chiều cao ước lượng
     nên lệch cả nghìn px ở văn bản dài. */
  addEventListener('popstate', e => {
    const [id, off] = (e.state && e.state.cho) || [decodeURIComponent(location.hash.slice(1)), pad()];
    const el = id && document.getElementById(id);
    if (el && el.closest('.doc')) requestAnimationFrame(() => den(el, off));
  });

  /* Rê chuột hoặc focus vào "khoản 2 Điều 5": xem trước nội dung chỗ được trỏ tới */
  const peek = e => {
    const a = e.target.closest && e.target.closest('a.xr[href^="#"]'); if (!a || a.title) return;
    const el = document.getElementById(decodeURIComponent(a.getAttribute('href').slice(1))); if (!el) return;
    const t = [T('Thêm vào sổ'), T('Chép trích dẫn'), '§'].reduce((x, c) => x.replaceAll(c, ' '), el.innerText).replace(/\s+/g, ' ').trim();
    a.title = t.length > 420 ? t.slice(0, 420) + '…' : t;
  };
  document.addEventListener('mouseover', peek);
  document.addEventListener('focusin', peek);

  /* Mở từ kết quả tìm (?hl=): tô các từ đã tìm trong điều được trỏ tới (gõ không dấu vẫn tô) */
  const hl = new URLSearchParams(location.search).get('hl');
  if (hl) {
    const fold = x => x.normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[đĐ]/g, 'd').toLowerCase();
    const want = new Set(hl.split(/[\s"()]+/).filter(w => w.length > 1).map(fold));
    const tgt = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    const root = (tgt && tgt.closest('.art')) || $('.body .art');
    if (want.size && root) {
      const nodes = [], tw = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      while (tw.nextNode()) if (!tw.currentNode.parentElement.closest('h4,button,a.kn')) nodes.push(tw.currentNode);
      let left = 200;
      for (const t of nodes) {
        if (left <= 0) break;
        const parts = t.data.split(/([\p{L}\p{N}]+)/u);
        // Truy vấn nhiều từ: chỉ tô âm tiết nằm trong cụm khớp (có âm tiết khớp kề bên), tránh tô lẻ tẻ.
        const hit = parts.map((x, i) => i % 2 === 1 && want.has(fold(x)));
        const keep = hit.map((h, i) => h && (want.size < 2 || (hit[i - 2] && /^\s+$/.test(parts[i - 1])) || (hit[i + 2] && /^\s+$/.test(parts[i + 1]))));
        if (!keep.some(Boolean)) continue;
        const f = document.createDocumentFragment();
        parts.forEach((x, i) => {
          if (keep[i] && left > 0) { const mk = document.createElement('mark'); mk.className = 'hl'; mk.textContent = x; f.append(mk); left--; }
          else if (x) f.append(x);
        });
        t.replaceWith(f);
      }
    }
  }
  /* Nội dung dài dùng content-visibility: chiều cao ước lượng làm lệch vị trí neo lúc mới mở.
     Cuộn lại tới neo sau khi trang dựng xong. */
  if (location.hash) {
    const el = document.getElementById(decodeURIComponent(location.hash.slice(1)));
    if (el) requestAnimationFrame(() => den(el, pad()));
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

  /* Tìm trong văn bản này: lọc mục lục theo điều khớp, ↑ ↓ / Enter nhảy giữa các điều khớp, phím / mở nhanh */
  const tvb = $('.tvb');
  if (tvb) {
    tvb.hidden = false;
    const inp = $('#tvbQ', tvb), out = $('#tvbN', tvb), arts = $$('.body .art');
    const fold = x => x.normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[đĐ]/g, 'd').toLowerCase();
    const txt = new Map(), tocA = new Map($$('.toc a.lv3').map(a => [a.getAttribute('href').slice(1), a]));
    let hits = [], at = -1, tm;
    const run = () => {
      const w = fold(inp.value).split(/\s+/).filter(Boolean);
      for (const a of arts) a.classList.remove('tvb-on');
      hits = [];
      if (w.length) for (const a of arts) {
        if (!txt.has(a)) txt.set(a, fold(a.textContent));
        if (w.every(x => txt.get(a).includes(x))) hits.push(a);
      }
      const ids = new Set(hits.map(h => h.id));
      for (const [id, l] of tocA) l.classList.toggle('tvb-an', w.length > 0 && !ids.has(id));
      if (toc) toc.classList.toggle('loc', w.length > 0);
      for (const h of hits) h.classList.add('tvb-on');
      at = -1;
      out.textContent = !w.length ? '' : hits.length ? T('{1} điều khớp. Enter hoặc ↓ để tới điều kế tiếp.', hits.length) : T('Không có điều nào chứa đủ các từ này.');
    };
    const go = d => {
      if (!hits.length) return;
      at = (at + d + hits.length) % hits.length;
      const el = hits[at];
      // Cuộn cửa sổ (không dùng scrollIntoView: nó cuộn cả khối cha), chừa chỗ cho thanh đầu trang
      // và ô tìm đang dính; lặp vài nhịp vì content-visibility đổi chiều cao các khối phía trên.
      den(el, pad());
      el.classList.remove('flash'); void el.offsetWidth; el.classList.add('flash');
      out.textContent = T('Điều khớp {1}/{2} ({3}).', at + 1, hits.length, $('h4', el).firstChild.textContent.replace(/\.$/, ''));
    };
    inp.addEventListener('input', () => { clearTimeout(tm); tm = setTimeout(run, 180); });
    inp.addEventListener('keydown', e => {
      if (e.key === 'Enter' || e.key === 'ArrowDown') {
        e.preventDefault(); clearTimeout(tm);
        if (!hits.length) run();
        go(e.shiftKey ? -1 : 1);
      } else if (e.key === 'ArrowUp') { e.preventDefault(); go(-1); }
      else if (e.key === 'Escape') { inp.value = ''; run(); }
    });
    $('#tvbX', tvb).addEventListener('click', () => go(1));
    $('#tvbP', tvb).addEventListener('click', () => go(-1));
    addEventListener('keydown', e => {
      if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey) return;
      const t = e.target;
      if (t.closest && t.closest('input,textarea,select,[contenteditable]')) return;
      e.preventDefault(); inp.focus(); inp.select();
    });
  }

  /* Hướng dẫn nhanh: nút ? mở hộp thoại; không có JavaScript thì là liên kết tới trang /huong-dan */
  const hb = $('#helpBtn'), hd = $('#helpDlg');
  if (hb && hd && hd.showModal) {
    hb.addEventListener('click', e => { e.preventDefault(); hd.showModal(); });
    $('#helpClose').addEventListener('click', () => hd.close());
    hd.addEventListener('click', e => { if (e.target === hd) hd.close(); });
    hd.addEventListener('close', () => hb.focus());
  }

  /* Sổ ghi. Khách: lưu trên máy này (localStorage). Người đã đăng nhập (chỉ khi máy chủ bật tài khoản, drawer có
     data-tk): lưu theo tài khoản qua /api/so-ghi, không ghi gì của tài khoản xuống máy. Xuất Markdown hoặc câu lệnh cho AI. */
  const KEY = 'luat-so-ghi', KEY_HOI = 'luat-so-ghi-hoi';
  const load = () => {
    try { const a = JSON.parse(localStorage.getItem(KEY) || '[]'); return Array.isArray(a) ? a.filter(m => m && typeof m.url === 'string') : []; } catch (e) { return []; }
  };
  const storeMay = ds => { try { localStorage.setItem(KEY, JSON.stringify(ds)); } catch (e) { /* chế độ riêng tư: giữ trong phiên */ } };
  const store = () => storeMay(memo);
  let memo = load(), kieu = 'md';
  let tk = null; /* người đang đăng nhập; null = khách */
  const loc = new Set(); let tu = ''; /* bộ lọc cờ và ô tìm trong sổ, chỉ dùng khi đăng nhập */
  const soBtn = $('#soBtn'), drawer = $('#soDrawer');
  const CO = [['quan-trong', T('Quan trọng')], ['doc-lai', T('Cần đọc lại')], ['ap-dung', T('Đang áp dụng')]];
  const NGON = { en: '/en', ja: '/ja' }[d.lang] || '';
  const abs = u => location.origin + u;
  const cut = m => (m.snip || '').replace(/\s+/g, ' ').trim();
  const ten = m => (m.dieu ? T('Điều {1}', m.dieu) + '. ' : '') + m.title;
  const head = (m, i) => '### ' + (i + 1) + '. ' + ten(m);
  const boDau = s => s.normalize('NFD').replace(/\p{M}/gu, '').replace(/đ/gi, 'd').toLowerCase();
  const hien = () => {
    if (!tk) return memo;
    const w = boDau(tu).split(/\s+/).filter(Boolean);
    return memo.filter(m => [...loc].every(c => m.co.includes(c)) && (!w.length || (h => w.every(x => h.includes(x)))(boDau(m.note + ' ' + ten(m) + ' ' + m.vb))));
  };
  const out = () => {
    const ds = hien();
    if (!ds.length) return '';
    const items = ds.map((m, i) => [head(m, i), '- ' + T('Văn bản') + ': ' + m.vb]
      .concat(m.q ? ['- ' + T('Tìm bằng') + ': "' + m.q + '"'] : [], cut(m) ? ['- ' + T('Trích') + ': "' + cut(m) + '"'] : [],
        m.url ? ['- ' + T('Đường dẫn') + ': ' + abs(m.url)] : [],
        tk && m.co.length ? ['- ' + T('Cờ') + ': ' + CO.filter(c => m.co.includes(c[0])).map(c => c[1]).join(', ')] : [],
        m.note ? ['- ' + T('Ghi chú của tôi') + ': ' + m.note.replace(/\n+/g, ' ')] : []).join('\n')).join('\n\n');
    if (kieu === 'md') return items;
    const day = new Date().toLocaleDateString(LOC);
    return T('Bạn là trợ lý pháp lý. Chỉ dựa vào các điều luật tôi cung cấp dưới đây, không tự thêm điều luật khác. Nếu thông tin chưa đủ để kết luận, hãy nói rõ còn thiếu gì. Khi trả lời, dẫn số điều và số hiệu văn bản.')
      + '\n\n' + T('Câu hỏi của tôi: [viết câu hỏi vào đây]') + '\n\n' + T('Các điều luật tôi đã tra ({1}):', day) + '\n\n' + items;
  };
  const el = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  const nut = (chu, viec, cls = 'pill') => { const b = el('button', { type: 'button', className: cls, textContent: chu }); b.addEventListener('click', viec); return b; };
  /* Nút xóa bấm hai lần: lần đầu đổi chữ để hỏi, sau 4 giây tự trở lại */
  const haiLan = (b, hoi, viec) => {
    if (b.dataset.hoi) { delete b.dataset.hoi; b.textContent = b.dataset.cu; viec(); return; }
    b.dataset.cu = b.textContent; b.dataset.hoi = 1; b.textContent = hoi;
    setTimeout(() => { if (b.dataset.hoi) { delete b.dataset.hoi; b.textContent = b.dataset.cu; } }, 4000);
  };

  /* ----- Phần theo tài khoản ----- */
  const goi = (cach, duong, than, them) => fetch('/api/so-ghi' + duong, {
    method: cach, cache: 'no-store', headers: than ? { 'content-type': 'application/json' } : {}, body: than && JSON.stringify(than), ...them
  }).catch(() => null);
  const oCua = m => $$('.gn[data-k="' + m.khoa + '"]');
  const bao = (m, chu, hong) => { m.tt = chu; m.hong = !!hong; for (const o of oCua(m)) { const p = $('.gtt', o); p.textContent = chu; p.classList.toggle('hong', m.hong); } };
  const viSao = r => !r ? T('Chưa lưu được: mất kết nối. Trang sẽ thử lại.')
    : r.status === 401 ? T('Chưa lưu được: phiên đăng nhập đã hết. Đăng nhập lại ở thẻ khác rồi quay về đây.')
      : r.status === 413 ? T('Chưa lưu được: ghi chú dài quá 10.000 chữ.')
        : r.status === 507 ? T('Chưa lưu được: sổ đã đầy.') : T('Chưa lưu được. Trang sẽ thử lại.');
  /* Nhận danh sách từ máy chủ; mục đang sửa dở trên trang này thì giữ nguyên chữ đang gõ */
  const nhan = ds => {
    const cu = new Map(memo.filter(m => m.khoa).map(m => [m.khoa, m]));
    memo = ds.map(n => { const m = cu.get(n.khoa); return !m ? n : m.sua || m.dang || m.lech ? Object.assign(m, { url: n.url }) : Object.assign(m, n); });
    for (const m of cu.values()) if (m.sua && !memo.includes(m)) { m.lech = 'xoa'; memo.push(m); }
  };
  async function luu(m, them) {
    clearTimeout(m.hen);
    if (m.dang || !m.sua || m.lech) return;
    m.dang = true; m.sua = false;
    const r = await goi('PUT', '/' + m.khoa, { ban: m.ban, note: m.note, co: m.co }, them);
    const tra = r && (r.ok || r.status === 409) ? await r.json().catch(() => null) : null;
    m.dang = false;
    if (tra && r.ok) {
      m.ban = tra.ban;
      if (m.sua) luu(m); else bao(m, T('Đã lưu'));
    } else if (tra) {
      m.sua = true; m.lech = tra.muc || 'xoa';
      for (const o of oCua(m)) o.replaceWith(oGhi(m));
    } else { m.sua = true; bao(m, viSao(r), true); }
  }
  const sua = (m, doi, tru) => {
    Object.assign(m, doi); m.sua = true;
    for (const o of oCua(m)) {
      const ta = $('textarea', o);
      if (ta !== tru) ta.value = m.note;
      for (const b of $$('.gco button', o)) b.setAttribute('aria-pressed', m.co.includes(b.dataset.co));
    }
    bao(m, T('Đang lưu…'));
    clearTimeout(m.hen); m.hen = setTimeout(() => luu(m), doi.co ? 0 : 700);
  };
  async function themVao(ds) {
    const r = await goi('POST', '', { muc: ds.map(({ url, dieu, title, vb, q, snip, note }) => ({ url, dieu, title, vb, q, snip, note })) });
    if (!r || !r.ok) { toast(viSao(r)); return null; }
    const j = await r.json(); nhan(j.muc); veHet();
    return j.loi;
  }
  async function boMuc(m) {
    clearTimeout(m.hen);
    const r = m.lech === 'xoa' ? { ok: true } : await goi('DELETE', '/' + m.khoa + '?ban=' + (m.lech ? m.lech.ban : m.ban));
    if (r && r.ok) { memo = memo.filter(x => x !== m); veHet(); return; }
    toast(r && r.status === 409 ? T('Mục này vừa được sửa ở máy khác nên chưa bỏ. Xem lại rồi bấm Bỏ lần nữa.') : viSao(r));
    if (r && r.status === 409) taiLai();
  }
  /* Ghi chú và cờ của một mục; dùng chung cho ngăn sổ và chỗ cạnh điều luật */
  function oGhi(m) {
    const o = el('div', { className: 'gn' }); o.dataset.k = m.khoa;
    const co = el('div', { className: 'gco' }); co.setAttribute('role', 'group'); co.setAttribute('aria-label', T('Cờ'));
    for (const [k, chu] of CO) {
      const b = nut(chu, () => sua(m, { co: m.co.includes(k) ? m.co.filter(x => x !== k) : [...m.co, k] }));
      b.dataset.co = k; b.setAttribute('aria-pressed', m.co.includes(k)); co.append(b);
    }
    const ta = el('textarea', { placeholder: T('Ghi chú riêng cho mục này'), value: m.note, maxLength: 10000 });
    ta.setAttribute('aria-label', T('Ghi chú cho {1}', m.dieu ? T('Điều {1}', m.dieu) : m.title));
    ta.addEventListener('input', () => { sua(m, { note: ta.value }, ta); if (drawer.classList.contains('open')) paint(false); });
    ta.addEventListener('blur', () => luu(m));
    const tt = el('p', { className: 'gtt' + (m.hong ? ' hong' : ''), textContent: m.tt || '' }); tt.setAttribute('role', 'status');
    o.append(co, ta, tt);
    if (m.lech) {
      const kia = m.lech, xong = doi => { delete m.lech; Object.assign(m, doi); veHet(); };
      tt.textContent = '';
      o.append(el('div', { className: 'glech' }, ...(kia === 'xoa'
        ? [el('p', { textContent: T('Mục này đã bị bỏ ở máy khác. Phần đang viết ở đây chưa được lưu.') }),
          nut(T('Thêm lại'), async () => {
            const { url, dieu, title, vb, q, snip, note, co } = m;
            if (!url) { toast(T('Không tìm thấy điều này nữa')); return; }
            memo = memo.filter(x => x !== m);
            const loi = await themVao([{ url, dieu, title, vb, q, snip, note }]);
            if (!loi || loi.length) { memo.push(m); veHet(); return; }
            const moi = memo.find(x => x.url === url); if (moi && co.length) sua(moi, { co });
          }), nut(T('Bỏ luôn'), () => { m.sua = false; boMuc(m); })]
        : [el('p', { textContent: T('Mục này vừa được sửa ở máy khác. Ghi chú bên đó:') }), el('blockquote', { textContent: kia.note || T('(trống)') }),
          nut(T('Giữ cả hai'), () => {
            const a = kia.note.trim(), b = m.note.trim();
            xong({ ban: kia.ban });
            sua(m, { note: a.includes(b) ? a : b.includes(a) ? b : a + '\n\n---\n\n' + b, co: [...new Set([...kia.co, ...m.co])] });
          }), nut(T('Lấy bản của máy kia'), () => { m.sua = false; m.tt = ''; xong(kia); })])));
    }
    return o;
  }
  /* Cờ và ghi chú cạnh đúng điều đang đọc */
  function veTaiCho() {
    $$('.gtc').forEach(x => x.remove());
    if (!tk) return;
    for (const b of $$('article button.so-add')) {
      const m = memo.find(x => x.url === b.dataset.url), cho = b.closest('.art');
      if (!m) continue;
      const o = el('div', { className: 'gtc' }, el('b', { textContent: T('Ghi chú của tôi') }), oGhi(m));
      if (cho) $('h4', cho).after(o); else b.closest('article').querySelector('.sub').after(o);
    }
  }
  const veHet = () => { paintBtns(); veTaiCho(); paint(); };
  async function taiLai() {
    const r = await goi('GET', '');
    if (!r || !r.ok) return false;
    nhan((await r.json()).muc); veHet(); return true;
  }
  /* Sổ của khách còn trên máy: mời đưa lên tài khoản, không tự đưa */
  function moiDua() {
    const may = load();
    if (!may.length) return [];
    const daHoi = localStorage.getItem(KEY_HOI);
    return [el('div', { className: 'gmoi' },
      el('p', { textContent: T('Máy này còn {1} mục ghi lúc chưa đăng nhập. Đưa lên tài khoản {2}?', may.length, tk.email) }),
      nut(T('Đưa lên tài khoản'), async e => {
        e.target.disabled = true;
        const loi = await themVao(may);
        if (!loi) { e.target.disabled = false; return; }
        storeMay(loi.map(([i]) => may[i])); paint();
        toast(loi.length ? T('Đã đưa lên {1} mục. {2} mục chưa đưa lên được, vẫn còn trên máy.', may.length - loi.length, loi.length) : T('Đã đưa lên {1} mục', may.length));
      }),
      ...(daHoi ? [] : [nut(T('Để lại trên máy'), () => { localStorage.setItem(KEY_HOI, '1'); paint(); })]))];
  }
  function dauSo() {
    const o = $('#soLoc');
    if (!tk || o) return;
    const inp = el('input', { type: 'search', placeholder: T('Tìm trong sổ'), autocomplete: 'off' });
    inp.setAttribute('aria-label', T('Tìm trong sổ'));
    inp.addEventListener('input', () => { tu = inp.value; paint(); });
    const h = el('div', { id: 'soLoc', className: 'gloc' }, inp);
    for (const [k, chu] of CO) {
      const b = nut(chu, () => { loc.has(k) ? loc.delete(k) : loc.add(k); b.setAttribute('aria-pressed', loc.has(k)); paint(); });
      b.setAttribute('aria-pressed', false); h.append(b);
    }
    $('#soList').before(h);
    const tai = el('a', { className: 'pill', href: '/api/so-ghi/tai-ve', textContent: T('Tải dữ liệu về') }); tai.setAttribute('download', '');
    $('footer', drawer).append(el('details', { className: 'gtk' }, el('summary', { textContent: T('Tài khoản {1}', tk.email) }),
      el('div', { className: 'row' }, tai),
      el('p', { textContent: T('Sổ này nằm trên máy chủ của QLaw; người vận hành trang đọc được. Xóa hết thì mất ngay khỏi sổ, bản chép hằng ngày tự xóa sau 7 ngày.') })));
    $('h2', drawer).textContent = T('Sổ của tôi');
    $('span', soBtn).textContent = T('Sổ của tôi');
  }
  /* Nút ngoài cùng của đầu trang: khách thấy Đăng nhập, người đã đăng nhập thấy chữ cái đầu của tên.
     `luat-tk` chỉ nhớ "lần trước có đăng nhập" để lần mở sau giữ đúng chỗ cho nút, không chứa tên hay email. */
  function nutTaiKhoan(nguoi) {
    const dn = $('#dnBtn'), m = $('#tkM'), vao = !!nguoi.signed_in;
    try { if (vao) localStorage.setItem('luat-tk', '1'); else localStorage.removeItem('luat-tk'); } catch (e) { /* chế độ riêng tư */ }
    if (vao) d.dataset.tk = ''; else delete d.dataset.tk;
    if (dn) {
      dn.hidden = vao;
      dn.href = '/auth/login?next=' + encodeURIComponent(location.pathname + location.search + location.hash);
    }
    m.hidden = !vao;
    if (!vao) return;
    const ten = (nguoi.name || '').trim() || nguoi.email, b = $('.tkbtn', m);
    b.textContent = [...ten][0].toUpperCase();
    b.setAttribute('aria-label', T('Tài khoản {1}', ten));
    $('p b', m).textContent = ten;
    $('p small', m).textContent = ten === nguoi.email ? '' : nguoi.email;
  }
  /* Đăng xuất: lưu nốt ghi chú đang viết dở trước khi đi */
  $('#tkM form')?.addEventListener('submit', async e => {
    const f = e.currentTarget, do_ = () => memo.filter(m => m.sua || m.dang);
    if (!tk || !do_().length) return;
    e.preventDefault();
    await Promise.all(do_().map(m => luu(m)));
    if (do_().length) toast(T('Còn ghi chú chưa lưu nên chưa đăng xuất.')); else f.submit();
  });
  $('#tkSo')?.addEventListener('click', () => { dongMenu(); soBtn.click(); });
  /* qid.js báo người xem là ai qua `window.qid` và sự kiện `qid:change`. Lượt hỏi ngầm có thể mất vài giây mà trang
     không tải lại, nên khách đổi thành người đã đăng nhập ngay trên trang đang đọc. */
  let ai = null;
  async function doiNguoi(nguoi) {
    const moi = nguoi.signed_in ? nguoi.email : '', cu = ai;
    if (moi === cu) return;
    ai = moi;
    /* Hết đăng nhập hoặc đổi người: tải lại để không sót sổ của người trước */
    if (cu) { location.reload(); return; }
    nutTaiKhoan(nguoi);
    $('.gvao', drawer)?.remove();
    if (!nguoi.signed_in) {
      const dn = $('#dnBtn');
      if (dn) $('footer', drawer).append(el('p', { className: 'gvao' }, el('a', { href: dn.href, textContent: T('Đăng nhập') }), ' ' + T('để mở được sổ này trên mọi máy.')));
      return;
    }
    const r = await goi('GET', '');
    if (!r || !r.ok) { toast(T('Chưa mở được sổ theo tài khoản. Tải lại trang để thử lại.')); return; }
    const ds = (await r.json()).muc;
    /* Ghi chú chèn vào làm trang dài ra: giữ điều đang mở theo #, trừ khi người đọc đã cuộn đi chỗ khác */
    const x = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    const y = x ? x.getBoundingClientRect().top : -1, dangXem = scrollY && y >= 0 && y < innerHeight;
    memo = []; tk = nguoi; nhan(ds); dauSo(); veHet();
    if (dangXem && $('.gtc')) x.scrollIntoView();
    let hoi = true; try { hoi = !localStorage.getItem(KEY_HOI); } catch (e) { hoi = false; }
    const oGo = document.activeElement;
    if (hoi && load().length && !drawer.classList.contains('open') && !(oGo && oGo.value)) soBtn.click();
    const lai = async () => {
      if (document.visibilityState !== 'visible') return;
      await Promise.all(memo.filter(m => m.sua).map(m => luu(m)));
      if (!(document.activeElement && document.activeElement.closest('.gn'))) taiLai();
    };
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'visible') lai(); else for (const m of memo) luu(m, { keepalive: true });
    });
    addEventListener('online', lai);
    addEventListener('beforeunload', e => { if (memo.some(m => m.sua && (m.hong || m.lech))) e.preventDefault(); });
  }
  if (drawer && drawer.dataset.tk !== undefined) {
    document.addEventListener('qid:change', e => doiNguoi(e.detail));
    /* Sự kiện có thể đã phát trước khi file này chạy. qid.js không nạp được thì coi là khách: vẫn phải có nút Đăng nhập */
    (window.qid || Promise.resolve({ signed_in: false })).then(doiNguoi);
  }

  function paintBtns() {
    for (const b of $$('button.so-add')) {
      const on = memo.some(m => m.url === b.dataset.url);
      b.setAttribute('aria-pressed', on);
      $('span', b).textContent = on ? T('Đã có trong sổ') : T('Thêm vào sổ');
    }
  }
  function paint(list) {
    const n = memo.length, c = $('#soN'), ds = hien();
    if (c) { c.textContent = n; c.dataset.n = n; }
    $('#soCount').textContent = !n ? '' : ds.length < n ? T('{1}/{2} mục', ds.length, n) : T('{1} mục', n);
    $('#soOut').textContent = out() || T('Chưa có gì để xuất.');
    $('#soCopy').disabled = !ds.length; $('#soClear').disabled = !n;
    if (list === false || tk && !drawer.classList.contains('open')) return;
    const trong = n ? T('Không có mục nào khớp bộ lọc.') : T('Sổ đang trống. Bấm "Thêm vào sổ" ở các điều cần giữ lại.');
    $('#soList').replaceChildren(...(tk ? moiDua() : []), ...(ds.length ? ds.map((m, i) => {
      const x = el('button', { className: 'x', type: 'button', textContent: T('Bỏ') });
      x.setAttribute('aria-label', T('Bỏ khỏi sổ: {1}', head(m, i).replace(/^### /, '')));
      x.addEventListener('click', () => {
        if (tk) { if (m.note) haiLan(x, T('Bỏ cả ghi chú?'), () => boMuc(m)); else boMuc(m); return; }
        memo.splice(i, 1); store(); paintBtns(); paint();
      });
      const small = el('small', { textContent: m.vb + (m.q ? ' · ' + T('tìm bằng "{1}"', m.q) : '') });
      if (tk) {
        const h = m.url ? el('a', { href: NGON + m.url, textContent: ten(m) }) : ten(m);
        return el('div', { className: 'mi' }, x, el('h3', {}, h), small, ...(m.url ? [] : [el('p', { className: 'gmat', textContent: T('Không tìm thấy điều này nữa') })]), oGhi(m));
      }
      const ta = el('textarea', { placeholder: T('Ghi chú riêng cho mục này'), value: m.note || '' });
      ta.setAttribute('aria-label', T('Ghi chú cho {1}', m.dieu ? T('Điều {1}', m.dieu) : m.title));
      ta.addEventListener('input', () => { m.note = ta.value; store(); paint(false); });
      return el('div', { className: 'mi' }, x, el('h3', { textContent: ten(m) }), small, ta);
    }) : [el('p', { className: 'empty', textContent: trong })]));
  }
  if (soBtn && drawer) {
    soBtn.hidden = false; drawer.hidden = false;
    let opener = soBtn;
    const open = o => {
      drawer.classList.toggle('open', o); drawer.setAttribute('aria-hidden', !o);
      soBtn.setAttribute('aria-expanded', o);
      /* Safari không đưa tiêu điểm vào nút khi bấm chuột: khi đó activeElement là body. */
      const dang = document.activeElement;
      if (o) { opener = dang && dang !== document.body ? dang : soBtn; paint(); $('#soClose').focus(); } else opener.focus();
    };
    soBtn.addEventListener('click', () => open(true));
    $('#soClose').addEventListener('click', () => open(false));
    addEventListener('keydown', e => { if (e.key === 'Escape' && drawer.classList.contains('open')) open(false); });
    const setFmt = f => { kieu = f; $('#soMd').setAttribute('aria-pressed', f === 'md'); $('#soPr').setAttribute('aria-pressed', f === 'pr'); paint(false); };
    $('#soMd').addEventListener('click', () => setFmt('md'));
    $('#soPr').addEventListener('click', () => setFmt('pr'));
    $('#soClear').addEventListener('click', () => {
      if (tk) {
        haiLan($('#soClear'), T('Bấm lần nữa để xóa cả {1} mục', memo.length), async () => {
          memo.forEach(m => clearTimeout(m.hen));
          const r = await goi('DELETE', '');
          if (r && r.ok) { memo = []; veHet(); toast(T('Đã xóa hết sổ của tài khoản')); } else toast(viSao(r));
        });
        return;
      }
      memo = []; store(); paintBtns(); paint();
    });
    $('#soCopy').addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(out()); toast(T('Đã chép {1} mục', hien().length)); }
      catch (e) {
        const r = document.createRange(); r.selectNodeContents($('#soOut')); const s = getSelection(); s.removeAllRanges(); s.addRange(r);
        toast(T('Đã bôi đen, bấm Ctrl+C để chép'));
      }
    });
    for (const b of $$('button.so-add')) {
      b.hidden = false;
      b.addEventListener('click', async () => {
        const i = memo.findIndex(m => m.url === b.dataset.url), dd = b.dataset, n = $('#soN');
        const them = { url: dd.url, dieu: dd.dieu || '', title: dd.title, vb: dd.vb, q: dd.q || '', snip: (dd.snip || '').slice(0, 300), note: '' };
        if (tk) {
          const m = memo[i];
          /* Đã có ghi chú hoặc cờ thì nút này không bỏ mục, chỉ mở sổ: tránh mất chữ vì một cú bấm */
          if (m) { if (m.note || m.co.length) soBtn.click(); else boMuc(m); return; }
          b.disabled = true; const loi = await themVao([them]); b.disabled = false;
          if (!loi) return;
          if (loi.length) { toast(loi[0][1] === 'day' ? T('Chưa lưu được: sổ đã đầy.') : T('Chưa thêm được mục này.')); return; }
        } else if (i >= 0) memo.splice(i, 1);
        else memo.push(them);
        if (i < 0) {
          n.classList.remove('pop'); void n.offsetWidth; n.classList.add('pop');
          toast(dd.dieu ? T('Đã thêm vào sổ: {1}', T('Điều {1}', dd.dieu)) : T('Đã thêm vào sổ'));
        }
        if (!tk) { store(); paintBtns(); paint(); }
      });
    }
    addEventListener('storage', e => { if (e.key === KEY && !tk) { memo = load(); paintBtns(); paint(); } });
    paintBtns(); paint();
  }
})();

/* ---------- Trang chủ: bốn thẻ dưới ô tìm, phím mũi tên đổi thẻ ---------- */
(() => {
  const tb = [...document.querySelectorAll('.nh-tab [role=tab]')];
  const chon = (b, tieuDiem) => {
    for (const x of tb) {
      const s = x === b;
      x.setAttribute('aria-selected', s); x.tabIndex = s ? 0 : -1;
      document.getElementById(x.getAttribute('aria-controls')).classList.toggle('mo', s);
    }
    b.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    if (tieuDiem) b.focus();
  };
  tb.forEach((b, i) => {
    b.addEventListener('click', () => chon(b));
    b.addEventListener('keydown', e => {
      const n = { ArrowRight: i + 1, ArrowLeft: i - 1 + tb.length, Home: 0, End: tb.length - 1 }[e.key];
      if (n !== undefined) { e.preventDefault(); chon(tb[n % tb.length], true); }
    });
  });
})();

/* ---------- Tổng quan ở trang Tổng hợp: số đếm lên, cột năm, nhóm văn bản mới ---------- */
(() => {
  const ov = document.querySelector('.ov');
  if (!ov) return;
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const fmt = n => n.toLocaleString(LOC);
  const count = (el, to, ms = 900) => {
    if (calm) return;
    const s = performance.now();
    (function f(t) {
      const k = Math.min(1, (t - s) / ms);
      el.textContent = fmt(Math.round(to * (1 - Math.pow(1 - k, 3))));
      if (k < 1) requestAnimationFrame(f);
    })(s);
  };

  /* Mỗi khối hiện dần khi cuộn tới; số trong khối đếm lên */
  if ('IntersectionObserver' in window) {
    const io = new IntersectionObserver(es => {
      for (const e of es) if (e.isIntersecting) {
        const b = e.target; b.classList.add('seen'); io.unobserve(b);
        for (const d of $$('[data-count]', b)) count(d, +d.dataset.count, 1000);
      }
    }, { rootMargin: '0px 0px -10% 0px' });
    $$('.blk', ov).forEach(b => io.observe(b));
  } else $$('.blk', ov).forEach(b => b.classList.add('seen'));

  /* Văn bản mới: nút nhóm chỉ để lại thẻ của nhóm đang chọn (kèm thêm văn bản), "Tất cả" hiện lại mọi nhóm */
  const nmf = ov.querySelector('.nmf'), nmg = ov.querySelector('.nmg');
  if (nmf && nmg) {
    nmf.hidden = false;
    nmf.addEventListener('click', e => {
      const b = e.target.closest('button[data-n]');
      if (!b) return;
      for (const x of $$('button', nmf)) x.setAttribute('aria-pressed', x === b);
      for (const c of $$('.nmc', nmg)) c.hidden = !!b.dataset.n && c.dataset.n !== b.dataset.n;
      nmg.classList.toggle('chon', !!b.dataset.n);
      b.scrollIntoView({ block: 'nearest', inline: 'center', behavior: calm ? 'auto' : 'smooth' });
    });
  }

  /* Dòng thời gian: rê hoặc đưa tiêu điểm vào cột nào thì đọc số của năm đó */
  const ny = document.getElementById('nam-y'), nn = document.getElementById('nam-n'), nam = ov.querySelector('.nam');
  if (ny && nn && nam) {
    // Cột rộng tối thiểu 24px nên dòng thời gian có thể cuộn ngang: luôn mở sẵn sao cho năm nay
    // nằm sát mép phải khung (cả khi đổi cỡ cửa sổ, khi phông chữ tải xong). Hai nút ‹ › cuộn
    // từng đoạn; mép trái mờ dần khi còn năm cũ hơn ở bên trái.
    const nay = nam.querySelector('a.nay') || $$('a', nam).pop();
    const ve = () => { if (nay) nam.scrollLeft = nay.offsetLeft + nay.offsetWidth - nam.clientWidth + 8; };
    const bt = $$('.namb', nam.parentElement);
    const mep = () => {
      const l = nam.scrollLeft > 4, r = nam.scrollLeft + nam.clientWidth < nam.scrollWidth - 4;
      nam.classList.toggle('ml', l); nam.classList.toggle('mr', r);
      for (const b of bt) { b.hidden = !(l || r); b.disabled = b.dataset.d < 0 ? !l : !r; }
    };
    for (const b of bt) b.addEventListener('click', () => nam.scrollBy({ left: b.dataset.d * nam.clientWidth * 0.8, behavior: calm ? 'auto' : 'smooth' }));
    nam.addEventListener('scroll', mep, { passive: true });
    let tay = false;
    nam.addEventListener('pointerdown', () => { tay = true; }, { once: true });
    const lai = () => { if (!tay) ve(); mep(); };
    lai(); addEventListener('resize', lai); if (document.fonts) document.fonts.ready.then(lai);
    const y0 = ny.textContent, n0 = nn.textContent;
    const off = () => { $$('a.on', nam).forEach(x => x.classList.remove('on')); ny.textContent = y0; nn.textContent = n0; };
    for (const a of $$('a', nam)) {
      const on = () => {
        $$('a.on', nam).forEach(x => x.classList.remove('on')); a.classList.add('on');
        ny.textContent = T('Năm {1}', a.dataset.y); nn.textContent = T('{1} văn bản ban hành trong năm', fmt(+a.dataset.n));
      };
      a.addEventListener('pointerenter', on); a.addEventListener('focus', on); a.addEventListener('blur', off);
    }
    nam.addEventListener('pointerleave', off);
  }
})();

/* ---------- Mới từ lần xem trước ----------
   Trình duyệt giữ mã các văn bản đã thấy ở khối "Văn bản mới 3 tháng": `cu` là danh sách của lần xem trước, `nay` của
   lần này, `luc` là lúc mở trang gần nhất, `truoc` là ngày của lần xem trước. Mở lại trong 30 phút vẫn tính là một lần
   xem, nên tải lại trang không làm mất dấu. Không gửi gì lên máy chủ. */
(() => {
  const KEY = 'luat-da-xem', NGHI = 30 * 60e3;
  const doc = () => {
    try {
      const v = JSON.parse(localStorage.getItem(KEY));
      return v && Array.isArray(v.cu) && Array.isArray(v.nay) && v.luc > 0 ? v : null;
    } catch { return null; }
  };
  const ghi = v => { try { localStorage.setItem(KEY, JSON.stringify(v)); } catch { /* chặn lưu trữ: bỏ qua */ } };
  const dau = chu => Object.assign(document.createElement('i'), { className: 'nml nml-moi', textContent: chu });

  const khoi = document.getElementById('vb-moi');
  if (khoi) {
    const the = [...khoi.querySelectorAll('.nmc[data-ids]')];
    if (!the.length) return;
    const nay = [...new Set(the.flatMap(c => c.dataset.ids.split(' ')))], luc = Date.now();
    let v = doc();
    if (!v) { ghi({ cu: nay, nay, luc, truoc: 0 }); return; }
    v = luc - v.luc > NGHI ? { cu: v.nay, nay, luc, truoc: v.luc } : { ...v, nay, luc };
    ghi(v);
    if (!v.truoc) return;
    const cu = new Set(v.cu), moi = new Set(nay.filter(x => !cu.has(x)));
    const o = khoi.querySelector('.nmm'), p = o.querySelector('p'), nut = o.querySelector('button');
    const ngay = new Date(v.truoc).toLocaleDateString(LOC, { day: '2-digit', month: '2-digit', year: 'numeric' });
    o.hidden = false;
    nut.hidden = !moi.size;
    p.textContent = moi.size
      ? T('{1} văn bản mới có thêm từ lần xem trước ({2}).', moi.size.toLocaleString(LOC), ngay)
      : T('Chưa có văn bản nào thêm từ lần xem trước ({1}).', ngay);
    for (const c of the) {
      const n = c.dataset.ids.split(' ').filter(x => moi.has(x)).length;
      if (n) c.querySelector('h3 b').before(dau(T('{1} mới thêm', n)));
      for (const li of c.querySelectorAll('li[data-id]')) if (moi.has(li.dataset.id)) li.querySelector('.nmt').append(dau(T('Mới thêm')));
    }
    nut.addEventListener('click', () => {
      ghi({ cu: nay, nay, luc: Date.now(), truoc: Date.now() });
      khoi.querySelectorAll('.nml-moi').forEach(x => x.remove());
      p.textContent = T('Đã đánh dấu xem hết.');
      p.tabIndex = -1; p.focus(); nut.hidden = true;
    });
    return;
  }

  /* Danh mục lọc "3 tháng gần đây": cùng dấu đó, so với cùng danh sách */
  if (new URLSearchParams(location.search).get('gan') !== '3t') return;
  const v = doc();
  if (!v || !v.truoc) return;
  const cu = new Set(v.cu);
  for (const a of document.querySelectorAll('.res h3>a[href*="/van-ban/"],.tbl td>a[href*="/van-ban/"]')) {
    if (!cu.has(decodeURIComponent(a.pathname.split('/').pop()))) a.after(dau(T('Mới thêm')));
  }
})();

/* ---------- Kính lỏng (liquid glass) cho lớp nổi ----------
   Lấy từ Q Kit 3.1.0, skill q-design:liquid-glass, đường A (liquid-glass.js, mã gốc của bộ skill, không gói ngoài).
   Chỉ Chromium bẻ cong viền; trình duyệt khác giữ kính mờ trong style.css. */
/* Optional refraction for liquid-glass.css (skill q-design:liquid-glass, path A). Original code, no package, no network.
   Not affiliated with Apple. Without this file the glass is frosted; nothing else changes.
   For each .lg it draws a displacement map of the element's own size (a rounded box whose edge pushes the picture
   inwards), puts it in an inline SVG filter and sets --lg-filter. Only Chromium applies an SVG filter in
   backdrop-filter; other engines keep the frosted look. Stops for reduced transparency, more contrast, forced
   colours and <html data-lg-solid>. Call LiquidGlass.start() after the elements exist; stop() undoes everything. */
(function (root) {
  "use strict";
  var NS = "http://www.w3.org/2000/svg";
  var QUERIES = ["(prefers-reduced-transparency: reduce)", "(prefers-contrast: more)", "(forced-colors: active)"];
  var MAX_SURFACES = 3, MAX_SIDE = 1200;
  var state = null, serial = 0;

  function chromium() {
    var data = root.navigator && root.navigator.userAgentData;
    return !!(data && data.brands && data.brands.some(function (b) { return b.brand === "Chromium"; })) &&
      !!(root.CSS && root.CSS.supports("backdrop-filter", "url(#a) blur(1px)"));
  }
  function allowed() {
    return !document.documentElement.hasAttribute("data-lg-solid") &&
      !QUERIES.some(function (q) { return root.matchMedia(q).matches; });
  }
  /* red = shift in x, green = shift in y, 128 = none; the shift grows over the last "edge" px before the border */
  function map(w, h, radius, edge) {
    var canvas = document.createElement("canvas");
    canvas.width = w; canvas.height = h;
    var ctx = canvas.getContext("2d");
    if (!ctx) return null;
    var image = ctx.createImageData(w, h), px = image.data;
    var r = Math.min(radius, w / 2, h / 2);
    for (var y = 0; y < h; y++) {
      for (var x = 0; x < w; x++) {
        var dx = x + 0.5 - w / 2, dy = y + 0.5 - h / 2;
        var qx = Math.abs(dx) - (w / 2 - r), qy = Math.abs(dy) - (h / 2 - r);
        var ox = Math.max(qx, 0), oy = Math.max(qy, 0), len = Math.hypot(ox, oy);
        var inside = r - len - Math.min(Math.max(qx, qy), 0);          /* distance to the border, px */
        var t = Math.max(0, Math.min(1, 1 - inside / edge)), push = t * t * t;
        var nx = len ? ox / len : (qx > qy ? 1 : 0), ny = len ? oy / len : (qx > qy ? 0 : 1);
        var i = (y * w + x) * 4;
        px[i] = 128 - Math.sign(dx) * nx * push * 127;
        px[i + 1] = 128 - Math.sign(dy) * ny * push * 127;
        px[i + 2] = 128; px[i + 3] = 255;
      }
    }
    ctx.putImageData(image, 0, 0);
    return canvas.toDataURL();
  }
  function node(name, attributes, parent) {
    var el = document.createElementNS(NS, name);
    Object.keys(attributes).forEach(function (k) { el.setAttribute(k, attributes[k]); });
    parent.appendChild(el);
    return el;
  }
  function clear(el) { el.style.removeProperty("--lg-filter"); el.removeAttribute("data-lg"); }
  function draw(item) {
    var w = Math.round(item.el.offsetWidth), h = Math.round(item.el.offsetHeight);
    if (!w || !h || w > MAX_SIDE || h > MAX_SIDE) { clear(item.el); return; }
    if (item.w === w && item.h === h && item.el.hasAttribute("data-lg")) return;
    var radius = parseFloat(root.getComputedStyle(item.el).borderTopLeftRadius) || 0;
    if (/%/.test(root.getComputedStyle(item.el).borderTopLeftRadius)) radius = Math.min(w, h) / 2;
    var url = map(w, h, radius, Math.max(10, Math.min(w, h) * 0.35));
    if (!url) { clear(item.el); return; }
    item.w = w; item.h = h;
    item.filter.textContent = "";
    item.filter.setAttribute("width", w); item.filter.setAttribute("height", h);   /* px: "100%" of a 0 x 0 svg is 0 */
    node("feImage", { href: url, x: 0, y: 0, width: w, height: h, result: "map", preserveAspectRatio: "none" }, item.filter);
    node("feDisplacementMap", { "in": "SourceGraphic", in2: "map", scale: state.scale, xChannelSelector: "R", yChannelSelector: "G" }, item.filter);
    item.el.style.setProperty("--lg-filter", "url(#" + item.filter.id + ") blur(" + state.blur + "px) saturate(1.6)");
    item.el.setAttribute("data-lg", "refract");
  }
  function refresh() {
    if (!state) return;
    var on = allowed();
    state.items.forEach(function (item) { if (on) draw(item); else clear(item.el); });
  }
  function start(options) {
    stop();
    if (!chromium()) return false;
    var o = options || {};
    var found = Array.prototype.slice.call(document.querySelectorAll(o.selector || ".lg"), 0, MAX_SURFACES)
      .filter(function (el) { return el.querySelector(":scope > .lg__lens"); });
    if (!found.length) return false;
    var svg = document.createElementNS(NS, "svg");
    svg.setAttribute("width", "0"); svg.setAttribute("height", "0"); svg.setAttribute("aria-hidden", "true");
    svg.style.position = "absolute";
    state = { svg: svg, scale: o.scale || 70, blur: o.blur === undefined ? 3 : o.blur, items: [], queries: [] };
    found.forEach(function (el) {
      serial += 1;
      state.items.push({ el: el, w: 0, h: 0, filter: node("filter", {
        id: "lg-refract-" + serial, filterUnits: "userSpaceOnUse", primitiveUnits: "userSpaceOnUse",
        x: 0, y: 0, width: 1, height: 1, "color-interpolation-filters": "sRGB" }, svg) });
    });
    document.body.appendChild(svg);
    state.resize = new ResizeObserver(refresh);
    found.forEach(function (el) { state.resize.observe(el); });
    state.attribute = new MutationObserver(refresh);
    state.attribute.observe(document.documentElement, { attributes: true, attributeFilter: ["data-lg-solid"] });
    QUERIES.forEach(function (q) { var m = root.matchMedia(q); m.addEventListener("change", refresh); state.queries.push(m); });
    refresh();
    return true;
  }
  function stop() {
    if (!state) return;
    state.resize.disconnect(); state.attribute.disconnect();
    state.queries.forEach(function (m) { m.removeEventListener("change", refresh); });
    state.items.forEach(function (item) { clear(item.el); });
    state.svg.remove();
    state = null;
  }
  root.LiquidGlass = { start: start, stop: stop, refresh: refresh };
})(window);

(() => {
  const d = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s);
  const still = matchMedia('(prefers-reduced-motion: reduce)');

  /* Ô "Tắt hiệu ứng kính" trong hộp Hướng dẫn: Safari không có truy vấn giảm trong suốt nên cần công tắc riêng */
  const kinh = $('#kinhDac');
  if (kinh) {
    kinh.closest('.kinh').hidden = false;
    kinh.checked = d.hasAttribute('data-lg-solid');
    kinh.addEventListener('change', () => {
      d.toggleAttribute('data-lg-solid', kinh.checked);
      try { if (kinh.checked) localStorage.setItem('luat-kinh', 'dac'); else localStorage.removeItem('luat-kinh'); } catch (e) { /* chế độ riêng tư */ }
    });
  }

  /* Thanh tác vụ nổi ở đáy màn hẹp (≤760px, CSS quyết định hiện): Tìm · Lọc hoặc Mục lục · Sổ ghi · Đầu trang */
  const ICO = {
    tim: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 5 5"/>',
    loc: '<path d="M4 6h16M7 12h10M10 18h4"/>',
    toc: '<path d="M7 3h8l4 4v14H7zM15 3v4h4M10 12h6M10 16h6"/>',
    so: '<path d="M6 3h12v18l-6-4-6 4z"/><path d="M9.5 8h5"/>',
    len: '<path d="M12 19V5M6 11l6-6 6 6"/>'
  };
  const svg = k => '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + ICO[k] + '</svg>';
  const nav = document.createElement('nav');
  nav.className = 'mbar lg';
  nav.setAttribute('aria-label', T('Tác vụ nhanh'));
  nav.innerHTML = '<span class="lg__lens" aria-hidden="true"></span>';
  const item = (k, label, act) => {
    const b = document.createElement('button');
    b.type = 'button'; b.className = 'lg__item';
    b.innerHTML = svg(k) + '<span>' + label + '</span>';
    b.addEventListener('click', act);
    nav.appendChild(b);
    return b;
  };
  const go = el => el.scrollIntoView({ behavior: still.matches ? 'auto' : 'smooth', block: 'start' });
  item('tim', T('Tìm'), () => {
    const i = $('.hq input[type=search]') || $('form.q input[type=search], form.q input[name=q]');
    if (!i) return;
    scrollTo({ top: 0, behavior: still.matches ? 'auto' : 'smooth' });
    i.focus({ preventScroll: true });
  });
  const loc = $('#loc'), toc = $('details.toc');
  if (loc) {
    const n = document.querySelector('.tolo b');
    const b = item('loc', T('Bộ lọc'), () => { go(loc); const a = loc.querySelector('a'); if (a) a.focus({ preventScroll: true }); });
    if (n) { const c = document.createElement('b'); c.className = 'num'; c.textContent = n.textContent.replace(/\D+/g, ''); b.appendChild(c); }
  } else if (toc) {
    item('toc', T('Mục lục'), () => { toc.open = true; go(toc); });
  }
  const soBtn = $('#soBtn'), soN = $('#soN');
  if (soBtn && !soBtn.hidden) {
    const b = item('so', T('Sổ ghi'), () => soBtn.click());
    if (soN) {
      const c = document.createElement('b'); c.className = 'num';
      const sync = () => { c.textContent = soN.textContent; c.hidden = soN.textContent === '0'; };
      new MutationObserver(sync).observe(soN, { childList: true, characterData: true, subtree: true }); sync();
      b.appendChild(c);
    }
  }
  item('len', T('Đầu trang'), () => scrollTo({ top: 0, behavior: still.matches ? 'auto' : 'smooth' }));
  document.body.appendChild(nav);
  d.classList.add('has-mbar');

  /* Bật khúc xạ: tối đa 3 lớp, chỉ những lớp đang hiện (ẩn bằng display:none thì kích thước 0, script tự bỏ qua) */
  if (window.LiquidGlass) {
    const run = () => LiquidGlass.start({ selector: '.tvb.lg, .totop.lg, .mbar.lg' });
    run();
    matchMedia('(max-width:760px)').addEventListener('change', run);
  }
})();

/* ---------- Công cụ tính ---------- */
(() => {
  /* Số tiền viết kiểu Việt Nam: dấu chấm ngăn hàng nghìn, thêm ngay lúc gõ; dấu phẩy là phần lẻ. Gõ chữ ("15,5 triệu",
     "15tr5") thì để yên và đổi ra số đồng khi rời ô. Cách đọc giống `doc_tien` ở src/web/tinh.rs. */
  const cham = n => String(n).replace(/\B(?=(\d{3})+$)/g, '.');
  const NHAN = { 'tỷ': 1e9, 'tỉ': 1e9, 'triệu': 1e6, 'trieu': 1e6, 'million': 1e6, 'tr': 1e6, 'nghìn': 1e3, 'nghin': 1e3, 'ngàn': 1e3, 'ngan': 1e3, 'k': 1e3 };
  /* Số viết đủ từng đồng; một, hai chữ số lẻ ở cuối thì làm tròn. */
  const docDong = s => {
    const m = s.match(/^(.*)([.,])(\d{1,2})$/);
    if (m && !m[1].includes(m[2])) {
      const n = docDong(m[1]);
      return n >= 1e4 ? n + (m[3][0] >= '5' ? 1 : 0) : NaN;
    }
    return /^\d{1,15}$|^\d{1,3}([., ]\d{3}){1,4}$/.test(s) ? +s.replace(/\D/g, '') : NaN;
  };
  /* Số đứng trước đơn vị: "1.500" vẫn là ngăn hàng nghìn, "15.5" và "15,5" là phần lẻ. */
  const soLe = (s, nhan) => {
    s = s.replace(/^\d{1,3}(\.\d{3})+(?=,|$)/, x => x.replace(/\./g, ''));
    const m = s.match(/^(\d{1,6})(?:[.,](\d{1,6}))?$/);
    return m ? +m[1] * nhan + Math.floor(+(m[2] || '').padEnd(6, '0') * nhan / 1e6) : NaN;
  };
  const doc = s => {
    s = s.normalize('NFC').toLowerCase().replace(/[\u00a0\u202f]/g, ' ').trim().replace(/\s*(đồng|vnd|vnđ|đ|₫)$/, '');
    if (!/\p{L}/u.test(s)) return docDong(s);
    let tong = 0, truoc = 0;
    while (s) {
      const m = s.match(/^([\d., ]+)(\p{L}*)\s*/u);
      if (!m) return NaN;
      const so = m[1].trim(), nhan = NHAN[m[2]];
      s = s.slice(m[0].length);
      if (!m[2] && !s && truoc) {
        const n = /^\d{1,3}$/.test(so) ? +so.padEnd(3, '0') * truoc / 1e3 : docDong(so);
        return n < truoc ? tong + n : NaN;
      }
      const n = nhan ? soLe(so, nhan) : NaN;
      if (truoc && !(nhan < truoc && n < truoc)) return NaN;
      tong += n; truoc = nhan;
    }
    return tong;
  };
  const chu = n => {
    const v = [[Math.floor(n / 1e9), 'tỷ'], [Math.floor(n / 1e6) % 1e3, 'triệu'], [Math.floor(n / 1e3) % 1e3, 'nghìn'], [n % 1e3, '']];
    return v.filter(x => x[0]).map(x => (x[1] === 'tỷ' ? cham(x[0]) : x[0]) + (x[1] && ' ' + x[1])).join(' ') + ' đồng';
  };
  /* Chỉ bản tiếng Việt đọc lại bằng chữ: "triệu", "tỷ" không có cách nói tương đương ở hai thứ tiếng kia. */
  const viet = document.documentElement.lang === 'vi';
  for (const o of document.querySelectorAll('[data-tien]')) {
    const hien = document.createElement('p');
    hien.className = 'ct-doc num';
    /* Gõ "15" hay "15,5" thường là số triệu: hỏi lại bằng một nút, không tự đổi. */
    const goiY = document.createElement('button');
    goiY.type = 'button'; goiY.className = 'ct-gy num'; goiY.hidden = true;
    o.parentElement.after(hien, goiY);
    /* Người gõ tự chấm: chờ tới khi đúng nhóm ba số rồi mới sửa, để "15.5 triệu" không thành "155 triệu". */
    let tuCham = false, cu = o.value, cho = 0;
    const hoi = () => {
      const n = /^\d{1,3}([.,]\d{1,2})?$/.test(o.value.trim()) ? soLe(o.value.trim(), 1e6) : 0;
      goiY.hidden = !n;
      goiY.value = n;
      goiY.textContent = n ? T('Đổi thành {1}', cham(n)) : '';
    };
    const doi = () => {
      const n = doc(o.value);
      hien.textContent = viet && n >= 1e4 && n <= 1e11 ? chu(n) : '';
      cu = o.value;
      clearTimeout(cho);
      if (!goiY.hidden) hoi();
    };
    goiY.addEventListener('click', () => { o.value = cham(goiY.value); doi(); o.focus(); });
    const viet_lai = (e, xong) => {
      let v = o.value, tro = o.selectionStart;
      if (e.data === '.') tuCham = true;
      /* Đã đủ nhóm ba số, ngăn bằng dấu nào cũng được: "15,000,000", "15 000 000". */
      const nhom = /^\d{1,3}([. ]\d{3})+$|^\d{1,3}(,\d{3}){2,}$/.test(v);
      if (!v.includes('.') || nhom) tuCham = false;
      /* Xóa trúng dấu chấm thì xóa luôn chữ số bên cạnh; nếu không, dấu chấm hiện lại và con trỏ đứng yên. */
      if (!tuCham && /^[\d.]+$/.test(v) && cu.length === v.length + 1 && cu.replace(/\./g, '') === v.replace(/\./g, '')) {
        if (e.inputType === 'deleteContentBackward' && tro) { tro--; v = v.slice(0, tro) + v.slice(tro + 1); }
        if (e.inputType === 'deleteContentForward') v = v.slice(0, tro) + v.slice(tro + 1);
      }
      if ((xong || !e.isComposing) && !tuCham && (nhom || /^[\d.]+(,\d*)?$/.test(v))) {
        const [a, b] = nhom ? [v] : v.split(',');
        const bo = x => (nhom ? x.replace(/\D/g, '') : x.replace(/\./g, '')).length;
        const truoc = bo(v.slice(0, tro));
        const moi = cham(a.replace(/\D/g, '').replace(/^0+(?=\d)/, '')) + (b === undefined ? '' : ',' + b);
        if (moi !== o.value) {
          o.value = moi;
          let k = 0;
          for (let so = 0; k < moi.length && so < truoc; k++) if (moi[k] !== '.') so++;
          o.setSelectionRange(k, k);
        }
      }
      doi();
      cho = setTimeout(hoi, 700);
    };
    o.addEventListener('input', e => viet_lai(e));
    /* Bộ gõ tiếng Việt, bàn phím Android gõ số ở dạng đang ghép chữ: ghép xong mới viết lại. */
    o.addEventListener('compositionend', e => viet_lai(e, true));
    o.addEventListener('blur', () => {
      const n = doc(o.value);
      if (n >= 0) o.value = cham(n);
      tuCham = false;
      doi();
    });
    doi(); hoi();
  }
  /* Số giờ: dấu chấm thành dấu phẩy ngay khi gõ. */
  for (const o of document.querySelectorAll('[data-le]')) {
    o.addEventListener('input', () => {
      if (!o.value.includes('.')) return;
      const k = o.selectionStart;
      o.value = o.value.replace(/\./g, ',');
      o.setSelectionRange(k, k);
    });
  }
  /* Nút bớt, thêm một cho ô đếm người. */
  for (const o of document.querySelectorAll('[data-dem]')) {
    const nut = (ten, dau, buoc) => {
      const b = document.createElement('button');
      b.type = 'button'; b.className = 'ct-bu'; b.textContent = dau;
      b.setAttribute('aria-label', ten);
      b.addEventListener('click', () => { o.value = Math.min(20, Math.max(0, (+o.value || 0) + buoc)); khoa(); });
      return b;
    };
    const bot = nut(T('Bớt một'), '−', -1), them = nut(T('Thêm một'), '+', 1);
    const khoa = () => { bot.disabled = !(+o.value > 0); them.disabled = +o.value >= 20; };
    o.before(bot); o.after(them);
    o.addEventListener('input', khoa);
    khoa();
  }
})();

/* ---------- Trang "Về QLaw": năm chặng thành thẻ, mục lục bên trái tô mục đang đọc ---------- */
(() => {
  const khung = document.querySelector('.ve-chang');
  if (!khung) return;
  const tabs = [...khung.querySelectorAll('.ve-tabs a')];
  const pane = t => document.getElementById(t.getAttribute('href').slice(1));
  const dung = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const ds = khung.querySelector('.ve-tabs');
  let tu = 0;
  /* Không có JavaScript thì năm chặng xếp nối nhau và các ô số là liên kết; ở đây đổi thành thẻ. */
  khung.classList.add('js');
  ds.setAttribute('role', 'tablist');
  const chon = (i, focus) => {
    tabs.forEach((t, k) => {
      t.setAttribute('aria-selected', k === i); t.tabIndex = k === i ? 0 : -1;
      pane(t).hidden = k !== i;
    });
    if (focus) tabs[i].focus();
  };
  const thoi = () => { clearInterval(tu); tu = 0; ds.classList.remove('tu'); };
  tabs.forEach((t, i) => {
    const p = pane(t);
    t.parentElement.setAttribute('role', 'presentation');
    t.setAttribute('role', 'tab'); t.id = 've-tab-' + (i + 1); t.setAttribute('aria-controls', p.id);
    p.setAttribute('role', 'tabpanel'); p.setAttribute('aria-labelledby', t.id);
    t.addEventListener('click', e => { e.preventDefault(); thoi(); chon(i); });
    t.addEventListener('keydown', e => {
      const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
      if (e.key === ' ') { e.preventDefault(); thoi(); chon(i); }
      if (!d) return;
      e.preventDefault(); thoi(); chon((i + d + tabs.length) % tabs.length, true);
    });
  });
  /* Địa chỉ trỏ thẳng vào một chặng (#chang-3) thì mở chặng đó. */
  const dau = Math.max(0, tabs.findIndex(t => t.getAttribute('href') === location.hash));
  chon(dau);
  if (!('IntersectionObserver' in window)) return;
  /* Cuộn tới lần đầu: tự đi qua năm chặng một lượt, bấm vào là dừng. */
  if (!dung && !dau) {
    const io = new IntersectionObserver(es => {
      if (!es.some(e => e.isIntersecting)) return;
      io.disconnect();
      let i = 0; ds.classList.add('tu');
      tu = setInterval(() => { i += 1; if (i >= tabs.length) { thoi(); return; } chon(i); }, 4200);
    }, { threshold: .6 });
    io.observe(khung);
  }
  const muc = new Map([...document.querySelectorAll('.ve-toc a')].map(a => [a.getAttribute('href').slice(1), a]));
  const spy = new IntersectionObserver(es => {
    for (const e of es) if (e.isIntersecting) for (const [id, a] of muc) a.classList.toggle('on', id === e.target.id);
  }, { rootMargin: '-25% 0px -60% 0px' });
  for (const id of muc.keys()) { const el = document.getElementById(id); if (el) spy.observe(el); }
})();
