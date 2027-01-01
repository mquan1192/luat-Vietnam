// Menu sổ xuống của header: rê chuột là mở; chạm và bàn phím vẫn mở được.
// Khuôn: <div class="qh-m"><button aria-expanded="false" aria-controls="x">…</button><div class="qh-bang" id="x">…</div></div>
// Chép nguyên file. Nạp bằng defer. Không có JavaScript thì CSS :focus-within vẫn mở được.
(() => {
  const OPEN_MS = 80;
  const CLOSE_MS = 250;
  const root = document.documentElement;
  const timers = new WeakMap();
  const pinned = new WeakSet();
  const all = () => document.querySelectorAll('.qh-m.qh-mo');
  const isOpen = (m) => m.classList.contains('qh-mo');
  const button = (m) => m.querySelector(':scope > button');
  const set = (m, open) => {
    clearTimeout(timers.get(m));
    if (open) for (const other of all()) if (other !== m && !other.contains(m)) set(other, false);
    if (!open) pinned.delete(m);
    m.classList.toggle('qh-mo', open);
    button(m).setAttribute('aria-expanded', String(open));
  };
  const later = (m, open, ms) => {
    clearTimeout(timers.get(m));
    timers.set(m, setTimeout(() => set(m, open), ms));
  };
  const crossed = (e) => {
    const m = e.pointerType === 'mouse' && e.target.closest('.qh-m');
    return m && !m.contains(e.relatedTarget) ? m : null;
  };
  root.classList.add('qh-js');
  document.addEventListener('pointerover', (e) => {
    const m = crossed(e);
    if (!m) return;
    clearTimeout(timers.get(m));
    if (!isOpen(m)) later(m, true, OPEN_MS);
  });
  document.addEventListener('pointerout', (e) => {
    const m = crossed(e);
    if (!m) return;
    clearTimeout(timers.get(m));
    if (isOpen(m) && !pinned.has(m)) later(m, false, CLOSE_MS);
  });
  document.addEventListener('click', (e) => {
    const m = e.target.closest('.qh-m');
    for (const other of all()) if (!other.contains(e.target)) set(other, false);
    if (!m || !button(m).contains(e.target)) return;
    // Chuột: rê đã mở rồi, bấm thêm chỉ ghim lại. detail = 0 là bấm bằng bàn phím.
    if (e.pointerType === 'mouse' && e.detail > 0) {
      set(m, true);
      pinned.add(m);
    } else {
      set(m, !isOpen(m));
    }
  });
  document.addEventListener('focusout', (e) => {
    const m = e.target.closest('.qh-m');
    if (m && isOpen(m) && e.relatedTarget && !m.contains(e.relatedTarget)) set(m, false);
  });
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    for (const m of all()) {
      const inside = m.contains(document.activeElement);
      set(m, false);
      if (inside) button(m).focus();
    }
  });
})();
