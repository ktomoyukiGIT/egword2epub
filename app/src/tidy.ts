// egword の書き出しを整える窓：目次の頁から章を付ける・ルビの範囲を確かめる・《…》を誌名とルビに仕分ける。
// 候補は core の tidy が出し、ここで確かめてもらって、原稿への変更（位置は UTF-16）を返す
import { el } from './dom';

export interface Change { from: number; to: number; insert: string }

interface PageStart { at: number; line: number; head: string }
export interface ChapterPlan { chapters: { title: string; page: number | null; why: string }[]; pages: PageStart[]; toc: [number, number] | null }
export interface RubyRange { at: number; line: number; base: string[]; reading: string; keep: number; before: string; after: string }
interface BracketUse { at: number; line: number; before: string; base: string; kanji: boolean; name: boolean }
export interface BracketGroup { name: string; ruby: boolean; uses: BracketUse[] }

/** 一覧の窓。result が文字列を返したら、その誤りを出して閉じない */
function listDialog(title: string, note: string, body: HTMLElement, result: () => Change[] | string): Promise<Change[] | null> {
  return new Promise((resolve) => {
    const d = el('dialog', { class: 'dlg wide tidy' });
    const err = el('p', { class: 'note bad', role: 'alert' });
    const cancel = el('button', { type: 'button' }, 'キャンセル');
    const ok = el('button', { type: 'button', class: 'primary' }, '原稿に入れる');
    d.append(el('h2', {}, title), el('p', { class: 'note' }, note), body, err, el('div', { class: 'buttons' }, cancel, ok));
    const finish = (v: Change[] | null) => { d.close(); d.remove(); resolve(v); };
    cancel.addEventListener('click', () => finish(null));
    ok.addEventListener('click', () => {
      const r = result();
      if (typeof r === 'string') { err.textContent = r; return; }
      finish(r.sort((a, b) => a.from - b.from));
    });
    d.addEventListener('cancel', (e) => { e.preventDefault(); finish(null); });
    document.body.appendChild(d);
    d.showModal();
    ok.focus();
  });
}

function checkbox(label: string, on: boolean): HTMLInputElement {
  const c = el('input', { type: 'checkbox', 'aria-label': label });
  c.checked = on;
  return c;
}

function select(label: string, options: [string, string][], value: string): HTMLSelectElement {
  const s = el('select', { 'aria-label': label });
  for (const [v, t] of options) s.append(el('option', { value: v }, t));
  s.value = value;
  return s;
}

const WHY: Record<string, string> = { title: '同じ題の頁', notes: '注の並びの次の頁', guess: '頁の番号から推定', done: 'すでに章がある', none: '見つからない' };

export function chooseChapters(plan: ChapterPlan): Promise<Change[] | null> {
  const list = el('div', { class: 'tidy-list' });
  const pages: [string, string][] = [['', '（入れない）'], ...plan.pages.map((p, i): [string, string] => [String(i), `${p.line} 行：${p.head}`])];
  const rows = plan.chapters.map((c) => {
    const title = el('input', { type: 'text', 'aria-label': '章の題' });
    title.value = c.title;
    const page = select(`「${c.title}」の始まり`, pages, c.why === 'done' || c.page === null ? '' : String(c.page));
    const why = el('small', { class: c.why === 'guess' || c.why === 'none' ? 'doubt' : '' }, WHY[c.why] ?? '');
    page.addEventListener('change', () => { why.textContent = ''; });
    list.append(el('div', { class: 'tidy-row chapter' }, title, page, why));
    return { title, page };
  });
  const toc = checkbox('目次の頁を差し替える', !!plan.toc);
  const body = el('div', {}, list, plan.toc ? el('label', { class: 'field check' }, toc, el('span', {}, '目次の頁の項目を、リンク付きの目次（［＃目次］）に差し替える')) : '');
  return listDialog('目次の頁から章を付ける', '目次の頁から題を読み、始まりの頁を推定しました。違う所は選び直してください。題の「／」は、目次の段を分けます。', body, () => {
    const out: Change[] = [];
    const used = new Map<string, string>();
    for (const r of rows) {
      if (!r.page.value) continue;
      const t = r.title.value.trim();
      if (!t || /[［］\n]/.test(t)) return '章の題は、空にしたり、［］を入れたりできません。';
      if (used.has(r.page.value)) return `「${used.get(r.page.value)}」と「${t}」が、同じ頁になっています。`;
      used.set(r.page.value, t);
      const at = plan.pages[Number(r.page.value)].at;
      out.push({ from: at, to: at, insert: `［＃章：${t}］\n` });
    }
    if (plan.toc && toc.checked) out.push({ from: plan.toc[0], to: plan.toc[1], insert: '［＃目次］' });
    return out;
  });
}

export function chooseRubyRanges(found: RubyRange[]): Promise<Change[] | null> {
  const list = el('div', { class: 'tidy-list' });
  const rows = found.map((r) => {
    const n = r.base.length;
    const options = Array.from({ length: n }, (_, i): [string, string] => {
      const k = i + 1;
      return [String(k), `${r.base.slice(n - k).join('')}《${r.reading}》${k === n ? '（いまのまま）' : ''}`];
    });
    const s = select(`${r.base.join('')}《${r.reading}》の親文字`, options, String(r.keep));
    list.append(el('div', { class: 'tidy-row ruby' }, el('small', {}, `${r.line} 行`), el('span', {}, `${r.before}`, el('b', {}, `${r.base.join('')}《${r.reading}》`), r.after), s));
    return { r, s };
  });
  return listDialog('ルビの範囲を確かめる', 'egword の書き出しには、ルビの範囲が出ません。よみが漢字の数に足りないものを並べました。ルビの付く文字を選んでください（「｜」で範囲を示します）。', list, () =>
    rows.map(({ r, s }) => {
      const at = r.at + r.base.slice(0, r.base.length - Number(s.value)).join('').length;
      return { from: at, to: at, insert: '｜' };
    }));
}

export function sortBrackets(groups: BracketGroup[]): Promise<Change[] | null> {
  const list = el('div', { class: 'tidy-list' });
  const rows = groups.map((g) => {
    const named = g.uses.filter((u) => !u.kanji && u.name).length;
    const kind = select(`《${g.name}》の扱い`, [['name', '誌名《《 》》'], ['ruby', 'ルビ'], ['', 'そのまま']], g.ruby ? 'ruby' : 'name');
    const base = el('input', { type: 'text', 'aria-label': `《${g.name}》の親文字`, placeholder: '親文字' });
    base.value = g.uses.find((u) => !u.kanji)?.base ?? '';
    const items = g.uses.map((u) => {
      // 何度も誌名として出るものは、漢字の直後（当時《…》）でも誌名とみる
      const c = checkbox(`${u.line} 行の《${g.name}》`, !u.kanji || u.name || named >= 5);
      const row = el('label', { class: 'tidy-use' }, c, el('span', {}, `${u.line} 行：${u.before}《${g.name}》`), u.kanji ? el('small', { class: 'doubt' }, 'いまは直前の漢字のルビ') : '');
      return { u, c, row };
    });
    const details = el('details', {}, el('summary', {}, `${g.uses.length} か所${items.some((i) => i.u.kanji) ? '（漢字の直後を含む）' : ''}`), ...items.map((i) => i.row));
    const update = () => {
      base.hidden = kind.value !== 'ruby';
      // ルビにするときは、もうルビになっている所には触らない
      for (const i of items) i.c.disabled = !kind.value || (kind.value === 'ruby' && i.u.kanji);
    };
    kind.addEventListener('change', update);
    update();
    const first = g.uses.find((u) => !u.kanji)!;
    list.append(el('div', { class: 'tidy-row bracket' }, el('div', {}, first.before, el('b', {}, `《${g.name}》`)), el('div', { class: 'tidy-kind' }, kind, base), details));
    return { g, kind, base, items };
  });
  return listDialog('《　》を誌名とルビに仕分ける', '誌名は二重の《《 》》に、ルビは親文字の前に「｜」を入れます。同じ名はまとめて直します。', list, () => {
    const out: Change[] = [];
    for (const { g, kind, base, items } of rows) {
      if (!kind.value) continue;
      for (const { u, c } of items) {
        if (!c.checked || c.disabled) continue;
        const end = u.at + g.name.length + 2;
        if (kind.value === 'name') { out.push({ from: u.at, to: end, insert: `《《${g.name}》》` }); continue; }
        const b = base.value;
        if (!b || /[《》｜［］]/.test(b) || !u.before.endsWith(b)) {
          return `${u.line} 行の《${g.name}》：親文字「${b}」が、《の直前の文字と合いません（直前は「${u.before}」）。`;
        }
        out.push({ from: u.at - b.length, to: u.at - b.length, insert: '｜' });
      }
    }
    return out;
  });
}
