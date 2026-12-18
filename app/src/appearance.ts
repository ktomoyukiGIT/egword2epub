// 表示の設定：エディタの書体・文字色・背景色、プレビューの倍率（SoraEPUB の appearance にならう）。
// 読みにくい色の組み合わせ（明るさの比が 4.5 未満）なら、文字色を黒か白に直す

export interface Appearance { font: string; ink: string; paper: string; zoom: number }

export const FONTS: [string, string, string][] = [
  ['', '標準（ゴシック）', ''],
  ['mincho', '明朝', '"Hiragino Mincho ProN", "Yu Mincho", "YuMincho", "Noto Serif JP", serif'],
  ['gothic', 'ゴシック（太め）', '"Hiragino Kaku Gothic ProN", "Yu Gothic", "Noto Sans JP", sans-serif'],
  ['mono', '等幅', 'ui-monospace, "Osaka-Mono", "MS Gothic", "Noto Sans Mono CJK JP", monospace'],
];

export const DEFAULT_APPEARANCE: Appearance = { font: '', ink: '', paper: '', zoom: 100 };

function rgb(hex: string): [number, number, number] | null {
  const m = /^#([0-9a-f]{6})$/i.exec(hex);
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function luminance(hex: string): number | null {
  const c = rgb(hex);
  if (!c) return null;
  const [r, g, b] = c.map((v) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** 二つの色の明るさの比（1〜21）。読めない色なら null */
export function contrast(a: string, b: string): number | null {
  const la = luminance(a), lb = luminance(b);
  if (la === null || lb === null) return null;
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

/** 読みにくい組み合わせなら、文字色を黒か白（背景に合うほう）に直す。直したら [新しい設定, true] */
export function fixContrast(a: Appearance): [Appearance, boolean] {
  if (!a.ink || !a.paper) return [a, false];
  const c = contrast(a.ink, a.paper);
  if (c === null || c >= 4.5) return [a, false];
  const black = contrast('#1d2733', a.paper)!, white = contrast('#f4f4f0', a.paper)!;
  return [{ ...a, ink: black >= white ? '#1d2733' : '#f4f4f0' }, true];
}

export function applyAppearance(a: Appearance) {
  const ed = document.getElementById('editor')!;
  const font = FONTS.find((f) => f[0] === a.font)?.[2] ?? '';
  ed.style.setProperty('--ed-font', font || 'var(--font)');
  if (a.ink) ed.style.setProperty('--ed-ink', a.ink); else ed.style.removeProperty('--ed-ink');
  if (a.paper) ed.style.setProperty('--ed-paper', a.paper); else ed.style.removeProperty('--ed-paper');
}

export function loadAppearance(raw: string | null): Appearance {
  try { return { ...DEFAULT_APPEARANCE, ...(JSON.parse(raw || '{}') as Partial<Appearance>) }; } catch { return { ...DEFAULT_APPEARANCE }; }
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, attrs: Record<string, string> = {}, ...kids: (Node | string)[]): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  for (const k of kids) e.append(k);
  return e;
}

/** 設定の窓。変えるたびに onChange を呼び（その場で見える）、閉じたら最後の設定を返す */
export function openAppearance(cur: Appearance, onChange: (a: Appearance) => void): Promise<Appearance> {
  return new Promise((resolve) => {
    const before = { ...cur };
    let a = { ...cur };
    const d = el('dialog', { class: 'dlg' });
    d.append(el('h2', {}, '表示の設定'));
    const font = el('select', { 'aria-label': '書体' });
    for (const [k, label] of FONTS) font.append(el('option', { value: k }, label));
    font.value = a.font;
    const colorRow = (label: string, key: 'ink' | 'paper', fallback: string) => {
      const inp = el('input', { type: 'color', 'aria-label': label });
      inp.value = a[key] || fallback;
      const def = el('input', { type: 'checkbox' });
      def.checked = !a[key];
      inp.disabled = def.checked;
      inp.addEventListener('input', () => { a[key] = inp.value; update(); });
      def.addEventListener('change', () => { inp.disabled = def.checked; a[key] = def.checked ? '' : inp.value; update(); });
      return el('label', { class: 'field' }, el('span', {}, label),
        el('div', { class: 'cfg-line' }, inp, el('label', { class: 'check' }, def, '画面の色に合わせる')));
    };
    const zoom = el('input', { type: 'range', min: '60', max: '200', step: '10', 'aria-label': 'プレビューの倍率' });
    zoom.value = String(a.zoom);
    const zoomLabel = el('span', {}, `${a.zoom}%`);
    const sample = el('div', { class: 'ap-sample' }, '吾輩《わがはい》は猫である。［＃「猫」に傍点］');
    const status = el('p', { class: 'note' });
    d.append(
      el('label', { class: 'field' }, el('span', {}, 'エディタの書体'), font),
      colorRow('エディタの文字色', 'ink', '#1d2733'),
      colorRow('エディタの背景色', 'paper', '#ffffff'),
      el('label', { class: 'field' }, el('span', {}, 'プレビューの倍率'), el('div', { class: 'cfg-line' }, zoom, zoomLabel)),
      sample, status);
    const row = el('div', { class: 'buttons' });
    const reset = el('button', { type: 'button' }, 'すべて元に戻す');
    const cancel = el('button', { type: 'button' }, 'キャンセル');
    const ok = el('button', { type: 'button', class: 'primary' }, 'OK');
    row.append(reset, cancel, ok);
    d.append(row);
    let done = false;
    const finish = (v: Appearance) => { if (done) return; done = true; onChange(v); d.close(); d.remove(); resolve(v); };
    function update() {
      const [fixed, changed] = fixContrast(a);
      status.textContent = changed ? '文字色と背景色が近く読みにくいので、文字色を自動で直しています。' : '';
      status.classList.toggle('bad', changed);
      const f = FONTS.find((x) => x[0] === fixed.font)?.[2];
      sample.style.fontFamily = f || 'var(--font)';
      sample.style.color = fixed.ink || 'var(--ink)';
      sample.style.background = fixed.paper || 'var(--panel)';
      zoomLabel.textContent = `${a.zoom}%`;
      onChange(fixed);
    }
    font.addEventListener('change', () => { a.font = font.value; update(); });
    zoom.addEventListener('input', () => { a.zoom = parseInt(zoom.value, 10) || 100; update(); });
    reset.addEventListener('click', () => { finish({ ...DEFAULT_APPEARANCE }); });
    cancel.addEventListener('click', () => finish(before));
    ok.addEventListener('click', () => finish(fixContrast(a)[0]));
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(before); });
    document.body.appendChild(d);
    d.showModal();
    update();
    font.focus();
  });
}
