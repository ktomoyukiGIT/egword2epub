// 右クリックのメニュー（tomBinder にならう）。Shift を押しながらなら、いつものメニューを出す

export interface MenuEntry { label?: string; run?: () => unknown; disabled?: boolean; sep?: boolean; hint?: string }

let open: HTMLElement | null = null;

export function closeContextMenu() {
  open?.remove();
  open = null;
}

export function showContextMenu(x: number, y: number, entries: MenuEntry[]) {
  closeContextMenu();
  const m = document.createElement('div');
  m.className = 'ctxmenu';
  m.setAttribute('role', 'menu');
  const buttons: HTMLButtonElement[] = [];
  for (const e of entries) {
    if (e.sep) { m.appendChild(Object.assign(document.createElement('div'), { className: 'sep' })); continue; }
    const b = document.createElement('button');
    b.type = 'button';
    b.setAttribute('role', 'menuitem');
    b.textContent = e.label ?? '';
    if (e.hint) b.title = e.hint;
    b.disabled = !!e.disabled;
    b.addEventListener('click', () => { closeContextMenu(); e.run?.(); });
    m.appendChild(b);
    buttons.push(b);
  }
  document.body.appendChild(m);
  open = m;
  // 窓の外にはみ出さないように
  const r = m.getBoundingClientRect();
  m.style.left = `${Math.max(4, Math.min(x, window.innerWidth - r.width - 4))}px`;
  m.style.top = `${Math.max(4, Math.min(y, window.innerHeight - r.height - 4))}px`;
  const enabled = buttons.filter((b) => !b.disabled);
  enabled[0]?.focus();
  m.addEventListener('keydown', (e) => {
    const i = enabled.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape') { e.preventDefault(); closeContextMenu(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); enabled[(i + 1) % enabled.length]?.focus(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); enabled[(i - 1 + enabled.length) % enabled.length]?.focus(); }
  });
}

window.addEventListener('mousedown', (e) => { if (open && !open.contains(e.target as Node)) closeContextMenu(); }, true);
window.addEventListener('blur', closeContextMenu);
window.addEventListener('resize', closeContextMenu);
