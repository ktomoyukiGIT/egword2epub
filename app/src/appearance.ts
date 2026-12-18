// 表示の設定：エディタの書体・文字色・背景色、プレビューの倍率（SoraEPUB の appearance にならう）。
// 読みにくい色の組み合わせ（明るさの比が 4.5 未満）なら、文字色を黒か白に直す
import { el } from './dom';

export interface Appearance { font: string; family: string; ink: string; paper: string; zoom: number }

export const FONTS: [string, string, string][] = [
  ['', '標準（ゴシック）', ''],
  ['mincho', '明朝', '"Hiragino Mincho ProN", "Yu Mincho", "YuMincho", "Noto Serif JP", serif'],
  ['gothic', 'ゴシック（太め）', '"Hiragino Kaku Gothic ProN", "Yu Gothic", "Noto Sans JP", sans-serif'],
  ['mono', '等幅', 'ui-monospace, "Osaka-Mono", "MS Gothic", "Noto Sans Mono CJK JP", monospace'],
];

export const DEFAULT_APPEARANCE: Appearance = { font: '', family: '', ink: '', paper: '', zoom: 100 };

/** CSS の書体の指定（入っている書体を選んでいれば、それを先に） */
export function fontStack(a: Appearance): string {
  const base = FONTS.find((f) => f[0] === a.font)?.[2] ?? '';
  const fam = a.family.trim().replace(/["\\;{}]/g, '');
  if (!fam) return base;
  return `"${fam}", ${base || 'var(--font)'}`;
}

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
  ed.style.setProperty('--ed-font', fontStack(a) || 'var(--font)');
  if (a.ink) ed.style.setProperty('--ed-ink', a.ink); else ed.style.removeProperty('--ed-ink');
  if (a.paper) ed.style.setProperty('--ed-paper', a.paper); else ed.style.removeProperty('--ed-paper');
}

export function loadAppearance(raw: string | null): Appearance {
  try {
    const a = { ...DEFAULT_APPEARANCE, ...(JSON.parse(raw || '{}') as Partial<Appearance>) };
    return { ...a, family: String(a.family ?? ''), zoom: Math.max(50, Math.min(300, Number(a.zoom) || 100)) };
  } catch { return { ...DEFAULT_APPEARANCE }; }
}

/** 設定の窓。変えるたびに onChange を呼び（その場で見える）、閉じたら最後の設定を返す */
export function openAppearance(cur: Appearance, onChange: (a: Appearance) => void,
  size?: { px: number; set: (px: number) => void }, listFonts?: () => Promise<string[]>): Promise<Appearance> {
  return new Promise((resolve) => {
    const before = { ...cur };
    let a = { ...cur };
    const d = el('dialog', { class: 'dlg' });
    d.append(el('h2', {}, '表示の設定'));
    const font = el('select', { 'aria-label': '書体' });
    for (const [k, label] of FONTS) font.append(el('option', { value: k }, label));
    font.value = a.font;
    // 入っている書体から選ぶ（名前を書いてもよい）。空なら上の書体
    const famList = el('datalist', { id: 'ap-fonts' });
    const family = el('input', { type: 'text', list: 'ap-fonts', placeholder: '使わない（上の書体）', 'aria-label': '入っている書体' });
    family.value = a.family;
    const famBtn = el('button', { type: 'button', class: 'small' }, '一覧を読む');
    const famNote = el('small', {});
    const loadFonts = async () => {
      if (!listFonts) return;
      famBtn.disabled = true;
      const names = await listFonts();
      famList.replaceChildren(...names.map((n) => el('option', { value: n })));
      famNote.textContent = names.length ? `${names.length} 書体。名前の一部を書くと絞れます` : 'このブラウザでは一覧を読めません。書体の名前を書いてください';
      famBtn.disabled = false;
    };
    const startSize = size?.px ?? 16;
    const sizeIn = el('input', { type: 'range', min: '9', max: '48', step: '1', 'aria-label': 'エディタの文字の大きさ' });
    sizeIn.value = String(startSize);
    const sizeLabel = el('span', {}, `${startSize}px`);
    sizeIn.addEventListener('input', () => { sizeLabel.textContent = `${sizeIn.value}px`; size?.set(parseInt(sizeIn.value, 10)); });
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
    const zoom = el('input', { type: 'range', min: '50', max: '300', step: '10', 'aria-label': 'プレビューの倍率' });
    zoom.value = String(a.zoom);
    const zoomLabel = el('span', {}, `${a.zoom}%`);
    const sample = el('div', { class: 'ap-sample' }, '吾輩《わがはい》は猫である。［＃「猫」に傍点］');
    const status = el('p', { class: 'note' });
    d.append(
      el('label', { class: 'field' }, el('span', {}, 'エディタの書体'), font),
      el('div', { class: 'field' }, el('span', {}, '入っている書体を使う'), el('div', { class: 'cfg-line' }, family, famBtn), famList, famNote),
      ...(size ? [el('label', { class: 'field' }, el('span', {}, 'エディタの文字の大きさ'), el('div', { class: 'cfg-line' }, sizeIn, sizeLabel))] : []),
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
    const finish = (v: Appearance, cancelled = false) => {
      if (done) return; done = true;
      if (cancelled && size) size.set(startSize);
      if (!cancelled && v === DEFAULT_APPEARANCE && size) size.set(16);
      onChange(v); d.close(); d.remove(); resolve(v);
    };
    function update() {
      const [fixed, changed] = fixContrast(a);
      status.textContent = changed ? '文字色と背景色が近く読みにくいので、文字色を自動で直しています。' : '';
      status.classList.toggle('bad', changed);
      sample.style.fontFamily = fontStack(fixed) || 'var(--font)';
      sample.style.color = fixed.ink || 'var(--ink)';
      sample.style.background = fixed.paper || 'var(--panel)';
      zoomLabel.textContent = `${a.zoom}%`;
      onChange(fixed);
    }
    font.addEventListener('change', () => { a.font = font.value; update(); });
    family.addEventListener('input', () => { a.family = family.value; update(); });
    famBtn.addEventListener('click', loadFonts);
    // デスクトップ版はすぐ読める（ブラウザは許可を求めるので、ボタンを押したときに）
    if (listFonts && (window as any).__TAURI__) loadFonts();
    zoom.addEventListener('input', () => { a.zoom = parseInt(zoom.value, 10) || 100; update(); });
    reset.addEventListener('click', () => { finish(DEFAULT_APPEARANCE); });
    cancel.addEventListener('click', () => finish(before, true));
    ok.addEventListener('click', () => finish(fixContrast(a)[0]));
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(before, true); });
    document.body.appendChild(d);
    d.showModal();
    update();
    font.focus();
  });
}
