// 尋ねる窓（window.prompt はデスクトップ版で使えないことがあるので、自前の <dialog> で）
import { el } from './dom';

interface Field { label: string; value?: string; placeholder?: string; multiline?: boolean; hint?: string; check?: boolean; tabs?: boolean }

/** 窓に入れた値から、入る注記（と誤り）を作る。窓の下にその場で出す（SoraEPUB と同じ） */
export type Preview = (values: string[]) => { text: string; error?: string; table?: { header: boolean; rows: string[][] } };

/** いくつかの欄を尋ねる。キャンセルなら null */
export function ask(title: string, fields: Field[], okLabel = 'OK', preview?: Preview): Promise<string[] | null> {
  return new Promise((resolve) => {
    const d = el('dialog', { class: 'dlg' });
    const form = el('form', { method: 'dialog' });
    form.appendChild(el('h2', {}, title));
    const inputs: (HTMLInputElement | HTMLTextAreaElement)[] = [];
    const value = (i: HTMLInputElement | HTMLTextAreaElement) => (i instanceof HTMLInputElement && i.type === 'checkbox' ? (i.checked ? '1' : '') : i.value);
    for (const f of fields) {
      if (f.check) {
        const lab = el('label', { class: 'field check' });
        const cb = el('input', { type: 'checkbox' });
        cb.checked = !!f.value;
        lab.append(cb, el('span', {}, f.label));
        inputs.push(cb);
        form.appendChild(lab);
        continue;
      }
      const lab = el('label', { class: 'field' });
      lab.appendChild(el('span', {}, f.label));
      const inp = f.multiline ? el('textarea', { rows: '6' }) : el('input', { type: 'text' });
      inp.value = f.value ?? '';
      if (f.placeholder) inp.placeholder = f.placeholder;
      if (f.tabs) {
        // 表の列を区切るので、Tab キーでタブを入れる（Esc のあとの Tab では次の欄へ）
        inp.addEventListener('keydown', (e) => {
          const ke = e as KeyboardEvent;
          if (ke.key !== 'Tab' || ke.shiftKey || ke.isComposing) return;
          ke.preventDefault();
          const t = inp as HTMLTextAreaElement;
          t.setRangeText('\t', t.selectionStart, t.selectionEnd, 'end');
          t.dispatchEvent(new Event('input'));
        });
      }
      lab.appendChild(inp);
      if (f.hint) lab.appendChild(el('small', {}, f.hint));
      inputs.push(inp);
      form.appendChild(lab);
    }
    const row = el('div', { class: 'buttons' });
    const cancel = el('button', { type: 'button', value: 'cancel' }, 'キャンセル');
    const ok = el('button', { type: 'submit', value: 'ok', class: 'primary' }, okLabel);
    if (preview) {
      const box = el('div', { class: 'dlg-preview' });
      const code = el('code');
      const err = el('small', { class: 'err', role: 'alert' });
      const tbl = el('table', { class: 'dlg-table' });
      box.append(el('small', {}, '入る注記'), code, tbl, err);
      form.appendChild(box);
      const refresh = () => {
        let r: ReturnType<Preview>;
        try { r = preview(inputs.map(value)); } catch (e) { r = { text: '', error: String(e) }; }
        code.textContent = r.text;
        tbl.replaceChildren(...(r.table?.rows ?? []).map((row, i) => {
          const tr = el('tr');
          for (const c of row) tr.appendChild(el(r.table!.header && i === 0 ? 'th' : 'td', {}, c));
          return tr;
        }));
        tbl.hidden = !r.table?.rows.length;
        err.textContent = r.error ?? '';
        ok.disabled = !!r.error;
      };
      for (const i of inputs) { i.addEventListener('input', refresh); i.addEventListener('change', refresh); }
      queueMicrotask(refresh);
    }
    row.append(cancel, ok);
    form.appendChild(row);
    d.appendChild(form);
    document.body.appendChild(d);
    let done = false;
    const finish = (v: string[] | null) => { if (done) return; done = true; d.close(); d.remove(); resolve(v); };
    cancel.addEventListener('click', () => finish(null));
    // 日本語入力の変換を確定する Enter で、窓が閉じてしまわないように（Safari・Mac のアプリでは、確定の直後に送信が来る）
    let composing = false;
    let compositionEnded = 0;
    for (const i of inputs) {
      i.addEventListener('compositionstart', () => { composing = true; });
      i.addEventListener('compositionend', () => { composing = false; compositionEnded = Date.now(); });
      i.addEventListener('keydown', (e) => {
        const ke = e as KeyboardEvent;
        if (ke.key === 'Enter' && (ke.isComposing || ke.keyCode === 229 || composing || Date.now() - compositionEnded < 120)) ke.preventDefault();
      });
    }
    form.addEventListener('submit', (e) => {
      e.preventDefault();
      if (composing || Date.now() - compositionEnded < 120) return;
      finish(inputs.map(value));
    });
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(null); });
    d.showModal();
    inputs[0]?.focus();
    (inputs[0] as HTMLInputElement)?.select?.();
  });
}

export async function askText(title: string, label: string, value = '', hint = '', preview?: (v: string) => { text: string; error?: string }, multiline = false): Promise<string | null> {
  const r = await ask(title, [{ label, value, hint, multiline }], 'OK', preview ? (v) => preview(v[0]) : undefined);
  return r ? r[0] : null;
}

/** 全角の数字も読む。読めなければ NaN */
export function readNumber(s: string): number {
  const t = s.trim().replace(/[０-９]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0xfee0));
  return /^\d+$/.test(t) ? parseInt(t, 10) : NaN;
}

/** 数を尋ねる（全角の数字でもよい） */
export async function askNumber(title: string, label: string, value: number, min = 1, preview?: (n: number) => string): Promise<number | null> {
  while (true) {
    const s = await askText(title, label, String(value), '', preview ? (v) => {
      const n = readNumber(v);
      if (isNaN(n) || n < min || n > 40) return { text: '', error: `${min} から 40 までの数を入れてください` };
      return { text: preview(n) };
    } : undefined);
    if (s === null) return null;
    const n = readNumber(s);
    if (!isNaN(n) && n >= min && n <= 40) return n;
    await message('数を入れてください', `${min} から 40 までの数を入れてください。`);
  }
}

/** 範囲の字下げの数を、一つの窓で尋ねる。[一行目, 折り返し（空なら null）] */
export async function askIndentBlock(preview?: (first: number, rest: number | null) => string): Promise<[number, number | null] | null> {
  let first = '２', rest = '';
  while (true) {
    const r = await ask('範囲の字下げ', [
      { label: '何字下げますか？', value: first },
      { label: '折り返した行は何字下げますか？', value: rest, placeholder: '空なら書かない（上と同じ）', hint: '例：一行目は２字、折り返しは３字なら「２」と「３」。入れた数は、上と同じでもそのまま書きます。一行目を天付きにするなら上を「０」' },
    ], 'OK', preview ? ([a, b]) => {
      const n = readNumber(a); const e = b.trim() === ''; const m = e ? n : readNumber(b);
      if (isNaN(n) || isNaN(m) || n < 0 || m < 0 || n > 40 || m > 40 || n + m === 0) return { text: '', error: '0 から 40 までの数を入れてください' };
      return { text: preview(n, e ? null : m) };
    } : undefined);
    if (!r) return null;
    [first, rest] = r;
    const n = readNumber(first);
    const empty = rest.trim() === '';
    const m = empty ? n : readNumber(rest);
    if (!isNaN(n) && !isNaN(m) && n >= 0 && m >= 0 && n <= 40 && m <= 40 && n + m > 0) return [n, empty ? null : m];
    await message('数を入れてください', '0 から 40 までの数を入れてください。');
  }
}

/** 一覧から選ぶ（画像など） */
export function choose(title: string, items: string[], note = ''): Promise<string | null> {
  return new Promise((resolve) => {
    const d = el('dialog', { class: 'dlg' });
    d.appendChild(el('h2', {}, title));
    if (note) d.appendChild(el('p', { class: 'note' }, note));
    const list = el('div', { class: 'choices' });
    let done = false;
    const finish = (v: string | null) => { if (done) return; done = true; d.close(); d.remove(); resolve(v); };
    for (const it of items) {
      const b = el('button', { type: 'button' }, it);
      b.addEventListener('click', () => finish(it));
      list.appendChild(b);
    }
    d.appendChild(list);
    const row = el('div', { class: 'buttons' });
    const cancel = el('button', { type: 'button' }, 'キャンセル');
    cancel.addEventListener('click', () => finish(null));
    row.appendChild(cancel);
    d.appendChild(row);
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(null); });
    document.body.appendChild(d);
    d.showModal();
  });
}

/** 知らせる。buttons の何番目を押したかを返す（Esc は -1） */
export function message(title: string, text: string, buttons: string[] = ['OK']): Promise<number> {
  return new Promise((resolve) => {
    const d = el('dialog', { class: 'dlg' });
    d.appendChild(el('h2', {}, title));
    const p = el('p', { class: 'msg' });
    p.textContent = text;
    d.appendChild(p);
    const row = el('div', { class: 'buttons' });
    let done = false;
    const finish = (i: number) => { if (done) return; done = true; d.close(); d.remove(); resolve(i); };
    buttons.forEach((b, i) => {
      const btn = el('button', { type: 'button', class: i === buttons.length - 1 ? 'primary' : '' }, b);
      btn.addEventListener('click', () => finish(i));
      row.appendChild(btn);
    });
    d.appendChild(row);
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(-1); });
    document.body.appendChild(d);
    d.showModal();
    (row.lastChild as HTMLButtonElement)?.focus();
  });
}

/** 縮小画像を並べて選ぶ（図・章扉・表紙）。url のない画像は名前だけ出す */
export function chooseImage(title: string, items: { name: string; url?: string }[], note = ''): Promise<string | null> {
  return new Promise((resolve) => {
    const d = el('dialog', { class: 'dlg wide' });
    d.appendChild(el('h2', {}, title));
    if (note) d.appendChild(el('p', { class: 'note' }, note));
    const filter = el('input', { type: 'search', placeholder: '名前で絞る', 'aria-label': '名前で絞る', class: 'thumb-filter' });
    if (items.length > 12) d.appendChild(filter);
    const grid = el('div', { class: 'thumbs' });
    let done = false;
    const finish = (v: string | null) => { if (done) return; done = true; d.close(); d.remove(); resolve(v); };
    const cells: [string, HTMLElement][] = [];
    for (const it of items) {
      const b = el('button', { type: 'button', class: 'thumb', title: it.name });
      if (it.url) {
        const img = el('img', { alt: '', loading: 'lazy', decoding: 'async' });
        img.src = it.url;
        b.appendChild(img);
      } else {
        b.appendChild(el('span', { class: 'noimg' }, '（見本なし）'));
      }
      b.appendChild(el('span', { class: 'cap' }, it.name));
      b.addEventListener('click', () => finish(it.name));
      grid.appendChild(b);
      cells.push([it.name.toLowerCase(), b]);
    }
    filter.addEventListener('input', () => {
      const q = filter.value.trim().toLowerCase();
      for (const [n, b] of cells) b.hidden = !!q && !n.includes(q);
    });
    d.appendChild(grid);
    const row = el('div', { class: 'buttons' });
    const cancel = el('button', { type: 'button' }, 'キャンセル');
    cancel.addEventListener('click', () => finish(null));
    row.appendChild(cancel);
    d.appendChild(row);
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(null); });
    document.body.appendChild(d);
    d.showModal();
    (items.length > 12 ? filter : (grid.firstChild as HTMLElement | null))?.focus();
  });
}
