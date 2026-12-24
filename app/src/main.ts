// egword2EPUB：原稿のエディタ・縦書きプレビュー・EPUB の書き出し（デスクトップとブラウザで同じ画面）
import { EditorView } from '@codemirror/view';
import { isolateHistory, redo, undo } from '@codemirror/commands';
import { findNext, findPrevious, openSearchPanel, searchPanelOpen } from '@codemirror/search';
import init, * as core from '../pkg/egword_wasm.js';
import { ask, askIndentBlock, askNumber, askText, choose, chooseImage, message } from './dialogs';
import { Appearance, applyAppearance, loadAppearance, openAppearance } from './appearance';
import { channel } from './channel';
import { Command, keyIndex, keyLabel, keyName, menuSpec } from './commands';
import { MenuEntry, showContextMenu } from './contextmenu';
import { openConfigEditor } from './configform';
import { DroppedFile, installFileDrop } from './drop';
import { createEditor, fontSize, fontTheme, resetDoc, setPageStarts } from './editor';
import { Action, PALETTE } from './palette';
import { ConfigFile, ImageSet, TextFile, WORK_EXT, basename, dirname, isWorkName, platform, relativePath, resolveRelative } from './platform';
import { OutlineItem, markOutline, renderOutline } from './outline';
import { Preview, PreviewBook } from './preview';
import { BracketGroup, Change, ChapterPlan, RubyRange, chooseChapters, chooseRubyRanges, sortBrackets } from './tidy';

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const store = {
  get(k: string) { try { return localStorage.getItem('egword:' + k); } catch { return null; } },
  set(k: string, v: string | null) { try { v === null ? localStorage.removeItem('egword:' + k) : localStorage.setItem('egword:' + k, v); } catch { /* なし */ } },
};

interface Problem { line: number | null; start: number; end: number; message: string }

// ================================================================ 状態

let view: EditorView;
let conv: core.Converter;
let preview: Preview;
let doc: TextFile | null = null;
let encoding = 'utf-8';
let encodingLabel = 'UTF-8';
let bom = false;
let crlf = false;
let dirty = false;
let editRev = 0;                // 書き換えるたびに増やす。保存のあいだの書き換えを見落とさないため
let images: ImageSet | null = null;
let config: ConfigFile | null = null;
/** 作業ファイル（拡張子は WORK_EXT）を開いているとき。doc は作業ファイルそのもの。本文の元のテキストと、本文を書き出すときの文字コード */
interface WorkState { source: { path: string; rel?: string } | null; textName: string; encoding: string; crlf: boolean }
let work: WorkState | null = null;
let pageStarts: number[] = [1];
let problems: Problem[] = [];
let built = false;
let book: PreviewBook | null = null;   // 最後に変換した本（プレビュー・別の窓・通し読みで同じものを使う）
let autoPreview = store.get('autoPreview') !== 'off';
let autoDots = store.get('autoDots') !== 'off';   // 取り込むときに、傍点のルビを注記に直す
let showProof = store.get('proof') !== 'off';
let fontPx = parseInt(store.get('fontPx') || '16', 10) || 16;
let convertTimer: number | undefined;
let posTimer: number | undefined;
let pageTimer: number | undefined;
let draftTimer: number | undefined;
let appearance: Appearance = loadAppearance(store.get('appearance'));
/** カーソルにプレビューを追随させるか */
let follow = store.get('follow') !== 'off';
/** 表示：両方・原稿だけ・プレビューだけ */
type ViewMode = 'split' | 'editor' | 'preview';
let viewMode: ViewMode = (['split', 'editor', 'preview'] as const).find((v) => v === store.get('viewMode')) ?? 'split';
let showOutline = store.get('sidebar') === 'outline';
let trail = -1;                 // 問題の帯で、いま見ている問題（なければ -1）
let followLockUntil = 0;        // プレビューを押して原稿へ移った直後は、プレビューを動かし直さない
let pvWindow = false;           // プレビューを別の窓に出しているか
let reader: Preview | null = null;
const pvChannel = channel('main');

const text = () => view.state.doc.toString();

// ================================================================ 表示

function setStatus(msg: string, bad = false) {
  $('status-msg').textContent = msg;
  $('status-msg').classList.toggle('bad', bad);
}

function updateTitle() {
  const name = doc?.name ?? '新しいテキスト';
  document.title = `${dirty ? '● ' : ''}${name} — egword2EPUB`;
  $('doc-name').textContent = name;
  $('doc-name').classList.toggle('dirty', dirty);
}

function setDirty(d: boolean) {
  if (dirty !== d) { dirty = d; updateTitle(); }
}

function updateSettingsBar() {
  $('img-label').textContent = images ? `${images.label}（${images.files.size}）` : '（未選択）';
  $('img-label').title = images?.path ?? images?.label ?? '';
  $('img-reload').hidden = !images || !(images.path || images.dir);
  $('cfg-label').textContent = config ? config.name + (config.cssName ? `＋${config.cssName}${config.css ? '' : '（CSS が見つからない）'}` : '') : '（設定なし）';
  $('cfg-label').title = config?.path ?? config?.name ?? '';
  $('cfg-edit').textContent = config ? '編集…' : '新規…';
  $('cfg-clear').hidden = !config;
}

let lastPreviewFile = '';
let lastPreviewFrac = -1;
let lastPreviewLine = -1;
let lastNeedles: string[] = [];
let lastPreviewHead = -1;
let lastAt: string[] = [];

function updatePosition() {
  const st = view.state;
  const line = st.doc.lineAt(st.selection.main.head).number;
  let page = 0;
  pageStarts.forEach((s, i) => { if (s <= line) page = i; });
  $('pos').textContent = `${line} 行　${page + 1}／${pageStarts.length} 頁　${encodingLabel}・${crlf ? 'CRLF' : 'LF'}`;
  highlightOutline(line);
  // 原稿を書き換えて、まだ変換し直していないときは、変換のあとで合わせる（古い頁に合わせない）
  if (follow && built && Date.now() > followLockUntil && (inputsUnchanged() || !autoPreview)) {
    // カーソルの行から出すファイルと、その頁の中での位置、その行の見える文字をとる。
    // 行が変わったときだけ動かす（同じ段落で見えていれば、プレビューの側でも動かさない）
    const t = text();
    const target = conv.preview_target(t, line) as [string, number] | null;
    const fn = target?.[0] ?? conv.file_for_page(page) ?? preview.pages[0];
    const frac = target?.[1] ?? 0;
    const head = st.selection.main.head;
    if (fn && (fn !== lastPreviewFile || fn !== preview.name || line !== lastPreviewLine || head !== lastPreviewHead)) {
      const needles = line !== lastPreviewLine || fn !== lastPreviewFile ? core.line_needles(t, line) : lastNeedles;
      const at = core.cursor_needles(t, line, head - st.doc.line(line).from);
      lastPreviewFile = fn; lastPreviewFrac = frac; lastPreviewLine = line; lastPreviewHead = head; lastNeedles = needles; lastAt = at;
      preview.show(fn, '', frac, needles, at);
      if (pvWindow) pvChannel.send({ type: 'show', data: { file: fn, frac, needles, at } });
    }
  }
}

function refreshPageStarts() {
  pageStarts = Array.from(core.page_display_lines(text()));
  view.dispatch({ effects: setPageStarts.of(pageStarts) });
}

function renderProblems() {
  const tbody = $('problems-body');
  tbody.textContent = '';
  for (const p of problems) {
    const tr = document.createElement('tr');
    const td1 = document.createElement('td');
    td1.textContent = p.line ? String(p.line) : '—';
    const td2 = document.createElement('td');
    td2.textContent = p.message;
    tr.append(td1, td2);
    tr.tabIndex = 0;
    const go = () => { showTrail(problems.indexOf(p)); if (isNarrow()) showTab('edit'); };
    tr.addEventListener('click', go);
    tr.addEventListener('keydown', (e) => { if (e.key === 'Enter') go(); });
    tbody.appendChild(tr);
  }
  $('problems-count').textContent = problems.length ? `問題 ${problems.length} 件` : '問題なし';
  if (trail >= 0) { if (problems.length) showTrail(Math.min(trail, problems.length - 1), false); else hideTrail(); }
  $('tab-problems').dataset.count = problems.length ? String(problems.length) : '';
}

function jumpTo(p: Problem) {
  if (!p.line) return;
  const d = view.state.doc;
  const line = d.line(Math.min(p.line, d.lines));
  const from = p.end > p.start ? line.from + p.start : line.from;
  const to = p.end > p.start ? line.from + p.end : line.to;
  view.dispatch({ selection: { anchor: from, head: to }, scrollIntoView: true });
  view.focus();
}

/** 問題の帯（tomBinder の trail）：「問題 3／12」と内容を出し、⌘G・⇧⌘G で次・前へ */
function showTrail(i: number, jump = true) {
  if (!problems.length) { hideTrail(); return; }
  trail = (i + problems.length) % problems.length;
  const p = problems[trail];
  $('trail-pos').textContent = `問題 ${trail + 1}／${problems.length}`;
  $('trail-msg').textContent = (p.line ? `${p.line} 行：` : '') + p.message;
  $('trail').hidden = false;
  document.querySelectorAll('#problems-body tr').forEach((tr, k) => tr.classList.toggle('on', k === trail));
  if (jump) jumpTo(p);
}

function hideTrail() {
  trail = -1;
  $('trail').hidden = true;
  document.querySelectorAll('#problems-body tr.on').forEach((tr) => tr.classList.remove('on'));
}

/** 次（d=1）・前（d=-1）の問題へ。帯がなければ、カーソルの位置から探す */
function stepProblem(d: number) {
  if (!problems.length) { convert(); if (!problems.length) { setStatus('問題は見つかりませんでした'); return; } }
  const sel = view.state.selection.main;
  if (trail >= 0 && trail < problems.length) {
    const p = problems[trail];
    const line = p.line ? view.state.doc.line(Math.min(p.line, view.state.doc.lines)) : null;
    if (line && view.state.doc.lineAt(sel.head).number === line.number) { showTrail(trail + d); return; }
  }
  const cur = view.state.doc.lineAt(sel.head);
  const col = sel.head - cur.from;
  const key = (p: Problem) => (p.line ?? 1e9) * 1e5 + p.start;
  const here = cur.number * 1e5 + col;
  const located = problems.map((p, i) => [key(p), i] as [number, number]);
  const hit = d > 0 ? located.find(([k]) => k > here) : [...located].reverse().find(([k]) => k < here);
  showTrail(hit ? hit[1] : d > 0 ? 0 : problems.length - 1);
}

// ================================================================ 目次の横欄

function refreshOutline() {
  renderOutline($('outline-list'), core.outline(text()) as OutlineItem[], (line) => {
    const l = view.state.doc.line(Math.min(line, view.state.doc.lines));
    view.dispatch({ selection: { anchor: l.from }, effects: EditorView.scrollIntoView(l.from, { y: 'start', yMargin: 40 }) });
    view.focus();
    if (isNarrow()) showTab('edit');
  });
  highlightOutline(view.state.doc.lineAt(view.state.selection.main.head).number);
}

function highlightOutline(line: number) {
  if (showOutline) markOutline($('outline-list'), line);
}

function setSidebar(outline: boolean) {
  showOutline = outline;
  store.set('sidebar', outline ? 'outline' : 'palette');
  $('side-pal').classList.toggle('on', !outline);
  $('side-ol').classList.toggle('on', outline);
  $('palette-list').hidden = outline;
  $('palette-hint').hidden = outline;
  $('outline-list').hidden = !outline;
  if (outline) refreshOutline();
  installMenu();
}

// ================================================================ プレビューから原稿へ

/** プレビューで押した文字を原稿の中で探し、カーソルを移す */
function gotoSource(file: string, needle: string) {
  if (!built) return;
  const starts = conv.src_lines() as Record<string, number>;
  const from = starts[file];
  if (!from) return;
  const later = Object.values(starts).filter((l) => l > from);
  const to = later.length ? Math.min(...later) : view.state.doc.lines + 1;
  const hit = core.source_position(text(), from, to, needle);
  if (!hit) { setStatus('原稿の中で、押した文字が見つかりませんでした'); return; }
  const line = view.state.doc.line(Math.min(hit[0], view.state.doc.lines));
  const pos = Math.min(line.from + hit[1], line.to);
  followLockUntil = Date.now() + 600;
  view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: 'center' }) });
  view.focus();
  if (isNarrow()) showTab('edit');
}

// ================================================================ プレビューを別の窓に

function sendImagesToWindow() {
  if (!pvWindow) return;
  if (images?.path) pvChannel.send({ type: 'images', data: { dir: images.path } });
  else pvChannel.send({ type: 'images', data: { entries: images ? Array.from(images.files) : [] } });
}

function sendBookToWindow() {
  if (!pvWindow || !built) return;
  if (book) pvChannel.send({ type: 'book', data: book });
  if (lastPreviewFile) pvChannel.send({ type: 'show', data: { file: lastPreviewFile, frac: Math.max(0, lastPreviewFrac), needles: lastNeedles, at: lastAt } });
}

function setPreviewDetached(on: boolean) {
  pvWindow = on;
  document.body.classList.toggle('pv-detached', on);
  installMenu();
}

async function togglePreviewWindow() {
  if (pvWindow) { pvChannel.send({ type: 'close' }); setPreviewDetached(false); return; }
  if (platform.kind === 'desktop') {
    try { await (window as any).__TAURI__.core.invoke('open_preview_window'); } catch (e) { await message('窓を開けませんでした', String(e)); }
  } else if (!window.open('preview.html', 'egword-preview', 'popup,width=560,height=780')) {
    await message('窓を開けませんでした', 'ブラウザがポップアップを止めたかもしれません。このページのポップアップを許してください。');
  }
}

pvChannel.listen((m) => {
  if (m.type === 'ready') { setPreviewDetached(true); sendImagesToWindow(); sendBookToWindow(); pvChannel.send({ type: 'zoom', data: appearance.zoom }); }
  else if (m.type === 'closed') setPreviewDetached(false);
  else if (m.type === 'source') gotoSource(m.data.file, m.data.needle);
});

// ================================================================ 通し読み

function openReader() {
  if (!convert()) return;
  const box = $('reader');
  box.hidden = false;
  if (!reader) {
    reader = new Preview($<HTMLIFrameElement>('reader-frame'));
    reader.continuous = true;
    reader.onSource = (file, needle) => { closeReader(); gotoSource(file, needle); };
    reader.onNavigate = () => { $('reader-name').textContent = reader!.pages.length ? `${reader!.index + 1}／${reader!.pages.length}` : ''; };
    $('reader-close').addEventListener('click', closeReader);
    $('reader-toc').addEventListener('change', () => {
      const v = ($('reader-toc') as HTMLSelectElement).value;
      const [f, frag] = v.split('#');
      reader!.show(f, frag || '');
    });
    box.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeReader(); });
  }
  reader.zoom = appearance.zoom;
  if (images) reader.setImages(images.files);
  reader.setBook(book);
  // 目次（nav）から章の一覧を作る
  const sel = $('reader-toc') as HTMLSelectElement;
  sel.textContent = '';
  sel.append(new Option('章へ移る…', ''));
  const nav = new DOMParser().parseFromString(conv.nav_xhtml(), 'text/html');
  nav.querySelectorAll('nav#toc a').forEach((a) => {
    const depth = a.closest('ol')?.parentElement?.closest('li') ? '　' : '';
    sel.append(new Option(depth + (a.textContent || ''), a.getAttribute('href') || ''));
  });
  // カーソルのある所から読み始める
  const line = view.state.doc.lineAt(view.state.selection.main.head).number;
  const target = conv.preview_target(text(), line) as [string, number] | null;
  const head = view.state.selection.main.head;
  if (target) reader.show(target[0], '', target[1], core.line_needles(text(), line), core.cursor_needles(text(), line, head - view.state.doc.line(line).from));
  $('reader-close').focus();
}

function closeReader() {
  $('reader').hidden = true;
  view.focus();
}

// ================================================================ 変換

function nowIso() { return new Date().toISOString().replace(/\.\d+Z$/, 'Z'); }

/** 変換して、問題の一覧とプレビューを作り直す。できれば true */
function convert(): boolean {
  const t = text();
  const title = (doc?.name ?? 'book').replace(/\.[^.]*$/, '');
  lastInputs = { text: t, encoding, config, images, title, proof: showProof };
  try {
    conv.build(t, encoding, config?.text ?? undefined, config?.css ?? undefined, title, nowIso());
  } catch (e) {
    built = false;
    book = null;
    problems = [{ line: null, start: 0, end: 0, message: String(e) }];
    renderProblems();
    setStatus('変換できませんでした', true);
    return false;
  }
  built = true;
  const ws = conv.warnings() as { file: string; message: string }[];
  const locs = conv.locate_all(t) as ([number, number, number] | null)[];
  const rows = ws.map((w, i) => {
    const loc = locs[i];
    return { line: loc ? loc[0] : null, start: loc ? loc[1] : 0, end: loc ? loc[2] : 0, message: w.message };
  });
  if (showProof) {
    for (const [line, start, end, message] of core.proofread(t, config?.text ?? undefined) as [number, number, number, string][]) {
      rows.push({ line, start, end, message });
    }
  }
  rows.sort((a, b) => (a.line ?? 1e9) - (b.line ?? 1e9));
  problems = rows;
  renderProblems();
  setStatus(problems.length ? `問題 ${problems.length} 件` : '問題は見つかりませんでした');
  lastPreviewFile = ''; lastPreviewFrac = -1; lastPreviewLine = -1; lastPreviewHead = -1;   // 作り直したら、カーソルの位置へ動かし直す
  book = { files: conv.files(), css: conv.css() };
  preview.setBook(book);
  sendBookToWindow();
  updatePosition();
  return true;
}

/** 最後に変換したときの入力。書く手を止めたときの自動の変換で、何も変わっていなければ変換しない */
let lastInputs: { text: string; encoding: string; config: ConfigFile | null; images: ImageSet | null; title: string; proof: boolean } | null = null;

function inputsUnchanged(): boolean {
  const l = lastInputs;
  return !!l && built && l.text === text() && l.encoding === encoding && l.config === config && l.images === images &&
    l.proof === showProof && l.title === (doc?.name ?? 'book').replace(/\.[^.]*$/, '');
}

function scheduleConvert(ms = 1200) {
  clearTimeout(convertTimer);
  convertTimer = window.setTimeout(() => { if (!inputsUnchanged()) convert(); }, ms);
}

/** JPEG・PNG の大きな画像を縮小する（長い辺 2000px、表紙は 2560px）。縮小した数を返す */
async function shrinkImages(): Promise<number> {
  if (!images) return 0;
  const cover = conv.cover();
  let n = 0;
  for (const name of conv.used_images()) {
    const bytes = images.files.get(name);
    if (!bytes || !/\.(jpe?g|png)$/i.test(name)) continue;
    const limit = name === cover ? 2560 : 2000;
    const png = /\.png$/i.test(name);
    try {
      const bmp = await createImageBitmap(new Blob([bytes]));
      const long = Math.max(bmp.width, bmp.height);
      if (long <= limit) { bmp.close(); continue; }
      const k = limit / long;
      const c = document.createElement('canvas');
      c.width = Math.round(bmp.width * k);
      c.height = Math.round(bmp.height * k);
      const g = c.getContext('2d')!;
      g.imageSmoothingQuality = 'high';
      g.drawImage(bmp, 0, 0, c.width, c.height);
      bmp.close();
      const blob: Blob | null = await new Promise((r) => c.toBlob(r, png ? 'image/png' : 'image/jpeg', 0.85));
      if (blob) { conv.set_export_image(name, new Uint8Array(await blob.arrayBuffer())); n++; }
    } catch { /* 読めない画像はそのまま入れる */ }
  }
  return n;
}

async function exportEpub() {
  if (!convert()) { await message('変換できませんでした', problems[0]?.message ?? ''); return; }
  setStatus('EPUB を書き出しています…');
  const shrunk = await shrinkImages();
  const bytes = conv.epub();
  const name = (doc?.name ?? 'book').replace(/\.[^.]*$/, '') + '.epub';
  const saved = await platform.saveEpub(name, bytes, doc);
  if (!saved) { setStatus('書き出しをやめました'); return; }
  const n = problems.length;
  setStatus(`書き出しました：${basename(saved)}（${book?.files.length ?? 0} ファイル、画像 ${conv.used_images().length} 点${shrunk ? `、うち ${shrunk} 点を縮小` : ''}）`);
  await message('EPUB を書き出しました', `${basename(saved)}\n` + (n ? `警告が ${n} 件あります。問題の一覧を見てください。` : '警告はありません。'));
}

// ================================================================ ファイル

const TEXT_EXT = /\.(txt|text|aozora)$/i;
const isOpenable = (n: string) => TEXT_EXT.test(n) || isWorkName(n);
const IMG_EXT = /\.(jpe?g|png|gif|webp|svg)$/i;

/** 窓に落としたファイルを開く：テキストは原稿として、画像（フォルダ）は画像に加え、.toml は設定として（.css もいっしょに） */
async function openDropped(files: DroppedFile[], folder: string | null) {
  const texts = files.filter((f) => isOpenable(f.name));
  const imgs = files.filter((f) => IMG_EXT.test(f.name));
  const toml = files.find((f) => /\.toml$/i.test(f.name));
  const css = files.find((f) => /\.css$/i.test(f.name));
  if (!texts.length && !imgs.length && !toml) {
    await message('開けないファイルです', `テキスト（.txt）か作業ファイル（.${WORK_EXT}）、画像（JPEG・PNG・GIF・WebP・SVG）か画像のフォルダ、設定ファイル（.toml）を落としてください。`);
    return;
  }
  if (texts.length) {
    if (texts.length > 1) { await message('テキストは一つずつ落としてください', texts.map((t) => t.name).join('\n')); return; }
    if (!(await confirmDiscard())) return;
    await loadText({ name: texts[0].name, bytes: texts[0].bytes });
    if (platform.kind === 'desktop') setStatus(`開きました：${texts[0].name}（落としたテキストは、保存するときに場所を選びます）`);
  }
  if (imgs.length) {
    // いまの画像に加える（同じ名前なら、落としたほうにする）
    const merged = new Map(images?.files ?? []);
    for (const f of imgs) merged.set(f.name, f.bytes);
    const label = folder ?? (images ? (images.label.endsWith("落とした画像") ? images.label : `${images.label}＋落とした画像`) : "落とした画像");
    setImages({ label, files: merged });
  }
  if (toml) {
    const text = new TextDecoder().decode(toml.bytes);
    const m = /^\s*css\s*=\s*["']([^"']+)["']/m.exec(text);
    const c: ConfigFile = { name: toml.name, text };
    if (m) { c.cssName = m[1]; if (css && css.name === m[1].split(/[\\/]/).pop()) c.css = new TextDecoder().decode(css.bytes); }
    config = c;
    updateSettingsBar();
    if (c.cssName && !c.css) await message('CSS が見つかりません', `設定の css にある「${c.cssName}」も、いっしょに落としてください。`);
  }
  if (!texts.length) {
    convert();
    setStatus([imgs.length ? `画像 ${imgs.length} 点を加えました` : '', toml ? `設定 ${toml.name} を使います` : ''].filter(Boolean).join('、'));
  }
}

function remember() {
  if (!doc?.path || work) return;   // 作業ファイルは、画像と設定を自分の中に持つ
  store.set('doc:' + doc.path, JSON.stringify({ images: images?.path ?? null, config: config?.path ?? null }));
  store.set('lastFile', doc.path);
}

async function confirmDiscard(): Promise<boolean> {
  if (!dirty) return true;
  const i = await message(`「${doc?.name ?? '新しいテキスト'}」の変更を保存しますか？`, '保存しないと、変更は失われます。',
                          ['保存しない', 'キャンセル', '保存']);
  if (i === 2) return save();
  if (i === 0) clearDraft();   // 保存しないと決めた変更は、書きかけとしても残さない
  return i === 0;
}

async function loadText(f: TextFile) {
  let d: { text: string; encoding: string; label: string; bom: boolean };
  try { d = core.decode_text(f.bytes); } catch (e) { await message('開けませんでした', String(e)); return; }
  if (isWorkName(f.name) || core.work_looks_like(d.text)) { await loadWork(f, d.text); return; }
  work = null;
  crlf = d.text.includes('\r\n');
  const previousDir = doc?.path ? dirname(doc.path) : null;
  doc = f;
  addRecent(f.path);
  $('draft-state').textContent = '';
  encoding = d.encoding; encodingLabel = d.label; bom = d.bom;
  resetDoc(view, d.text.replace(/\r\n?/g, '\n'), fontPx);
  setDirty(false);
  updateTitle();
  // 画像フォルダと設定：このテキストで前に使ったもの → 同じフォルダのテキストで使っていたもの → テキストと同じフォルダ
  if (platform.kind === 'desktop' && f.path) {
    const raw = store.get('doc:' + f.path);
    let saved: { images?: string | null; config?: string | null } = {};
    try { saved = JSON.parse(raw || '{}'); } catch { /* なし */ }
    let lost = '';
    if (raw === null && previousDir === dirname(f.path)) {
      // 覚えたものがなく、前のテキストと同じフォルダ：いま使っている画像と設定をそのまま使う
    } else {
      const imgs = saved.images && platform.imagesAt ? await platform.imagesAt(saved.images).catch(() => null)
        : await platform.imagesNear?.(f).catch(() => null);
      if (imgs) setImages(imgs);
      config = saved.config && platform.configAt ? await platform.configAt(saved.config).catch(() => null) : null;
      if (saved.config && !config) lost = saved.config;
    }
    if (lost) {
      // 読めなかっただけかもしれないので、覚えた場所は消さない
      await message('設定ファイルが読めません', `このテキストで使っていた設定ファイルが読めませんでした。\n${lost}\n\n` +
        'いまは設定なしで変換します。ファイルが戻れば、次に開いたときにまた使います。');
    } else {
      remember();
    }
  }
  finishLoad();
  if (autoDots) { const done = dotsToAnnotations(); if (done) setStatus(done); }
}

function finishLoad() {
  updateSettingsBar();
  refreshPageStarts();
  problems = []; renderProblems(); hideTrail();
  convert();
  if (showOutline) refreshOutline();
  view.focus();
}

// ---------------------------------------------------------------- 作業ファイル（拡張子は WORK_EXT）

interface WorkJson {
  egword2epub_work: number; app?: string;
  text: { name: string; source?: { path: string; rel?: string } | null; encoding: string; crlf: boolean };
  images?: { path: string; rel?: string } | null;
  config?: { name: string; text: string } | null;
  css?: { name: string; text: string } | null;
  body: { text: string };
}

const workDir = () => (doc?.path ? dirname(doc.path) : '');
const CSS_IN_CONFIG = /^\s*css\s*=\s*["']([^"']+)["']/m;

/** 絶対パスで、なければ作業ファイルからの相対パスで探す */
async function findAt<T>(ref: { path: string; rel?: string } | null | undefined, open: (p: string) => Promise<T | null>): Promise<T | null> {
  if (!ref) return null;
  if (ref.path) { const r = await open(ref.path).catch(() => null); if (r) return r; }
  if (ref.rel && workDir()) return open(resolveRelative(workDir(), ref.rel)).catch(() => null);
  return null;
}

async function loadWork(f: TextFile, t: string) {
  let w: WorkJson;
  try { w = JSON.parse(core.work_load(t)); } catch (e) { await message('作業ファイルを開けません', String(e)); return; }
  doc = f;
  addRecent(f.path);
  $('draft-state').textContent = '';
  work = { source: w.text.source ?? null, textName: w.text.name || f.name.replace(/\.[^.]*$/, '') + '.txt',
           encoding: w.text.encoding || 'utf-8', crlf: !!w.text.crlf };
  encoding = 'utf-8'; encodingLabel = 'UTF-8（作業ファイル）'; bom = false; crlf = false;
  resetDoc(view, w.body.text.replace(/\r\n?/g, '\n'), fontPx);
  setDirty(false);
  updateTitle();
  config = w.config || w.css ? {
    name: w.config?.name || '書誌', text: w.config?.text ?? '',
    cssName: w.css?.name || (CSS_IN_CONFIG.exec(w.config?.text ?? '')?.[1]), css: w.css?.text,
  } : null;
  let lostImages = '';
  if (w.images && platform.imagesAt) {
    const set = await findAt(w.images, (p) => platform.imagesAt!(p));
    if (set) setImages(set); else lostImages = w.images.path || w.images.rel || '';
  } else if (w.images && platform.kind === 'browser') {
    lostImages = w.images.path;
  }
  finishLoad();
  if (lostImages) setStatus(`画像フォルダが見つかりません：${lostImages}（「選ぶ…」で選び直して保存してください）`, true);
  else setStatus(`作業ファイルを開きました：${f.name}`);
}

/** いまの状態を作業ファイルの中身にする */
function workBytes(): Uint8Array {
  const dir = workDir();
  const ref = (p?: string | null) => (p ? { path: p, rel: dir ? relativePath(dir, p) : '' } : null);
  const w: WorkJson = {
    egword2epub_work: 1, app: core.version(),
    text: { name: work!.textName, source: ref(work!.source?.path), encoding: work!.encoding, crlf: work!.crlf },
    images: ref(images?.path),
    config: config ? { name: config.name, text: config.text } : null,
    css: config?.cssName && config.css !== undefined ? { name: basename(config.cssName), text: config.css } : null,
    body: { text: text() },
  };
  // 相対パスが作れない（元の場所が分からない）ものは、覚えていた相対パスを残す
  if (w.text.source && !w.text.source.rel && work!.source?.rel) w.text.source.rel = work!.source.rel;
  return new TextEncoder().encode(core.work_dump(JSON.stringify(w)));
}

/** いまのテキストを作業ファイルとして保存する（本文の元のテキストを覚える） */
async function saveAsWork(): Promise<boolean> {
  if (work) return save(true);
  const before = { doc, work };
  work = { source: doc?.path ? { path: doc.path } : null, textName: doc?.name ?? 'book.txt', encoding, crlf };
  doc = { name: (doc?.name ?? 'book.txt').replace(/\.[^.]*$/, '') + '.' + WORK_EXT, bytes: new Uint8Array() };
  const ok = await save(true);
  if (!ok) { doc = before.doc; work = before.work; updateTitle(); return false; }
  setStatus(`作業ファイルにしました：${doc!.name}（本文・書誌・CSS・画像フォルダの場所をまとめて保存します）`);
  return true;
}

/** egword から書き出し直したテキストで、本文だけを入れ替える（書誌・CSS・画像はそのまま） */
async function reimportBody() {
  if (!work) {
    await message('作業ファイルを開いていません', `本文の取り込み直しは、作業ファイル（.${WORK_EXT}）で使えます。いまのテキストは「…」の「作業ファイルとして保存…」で作業ファイルにできます。`);
    return;
  }
  let f: TextFile | null = platform.openTextAt ? await findAt(work.source, (p) => platform.openTextAt!(p)) : null;
  const where = work.source?.path ? `\n${work.source.path}` : '';
  const i = f
    ? await message('本文を取り込み直す', `「${f.name}」の中身で本文を入れ替えます。${where}\n\n書誌・CSS・画像フォルダはそのままです。このアプリで書き足した注記も、取り込むテキストのものに替わります（${isMac ? '⌘Z' : 'Ctrl+Z'} で戻せます）。`,
      ['キャンセル', '別のテキストを選ぶ…', '取り込む'])
    : await message('本文を取り込み直す', `取り込むテキストを選んでください。${work.source ? `前に取り込んだテキストが見つかりません。${where}` : ''}\n\n書誌・CSS・画像フォルダはそのままで、本文だけを入れ替えます（${isMac ? '⌘Z' : 'Ctrl+Z'} で戻せます）。`,
      ['キャンセル', '選ぶ…']);
  if (i <= 0) return;
  if (i === 1) { f = await platform.openText(); if (!f) return; }
  if (isWorkName(f!.name)) { await message('テキストを選んでください', '作業ファイルではなく、egword から書き出したテキストを選んでください。'); return; }
  let d: { text: string; encoding: string };
  try { d = core.decode_text(f!.bytes); } catch (e) { await message('読めませんでした', String(e)); return; }
  let body = d.text.replace(/\r\n?/g, '\n');
  if (autoDots) body = (core.dots_to_annotations(body) as [string, number, number])[0];
  if (body === text()) { setStatus('本文は同じでした（入れ替えていません）'); }
  else {
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: body }, selection: { anchor: 0 },
                    scrollIntoView: true, annotations: isolateHistory.of('full'), userEvent: 'input.reimport' });
    setStatus(`本文を取り込み直しました：${f!.name}（書誌・CSS・画像はそのまま。保存すると作業ファイルに入ります）`);
  }
  work.source = f!.path ? { path: f!.path } : null;   // ブラウザでは場所が分からない
  work.textName = f!.name; work.encoding = d.encoding; work.crlf = d.text.includes('\r\n');
  setDirty(true);
  view.focus();
}

/** 本文だけをテキストに書き出す（取り込んだときの文字コード・改行で） */
async function exportBody() {
  const enc = work?.encoding ?? encoding;
  let t = text();
  if (work ? work.crlf : crlf) t = t.replace(/\n/g, '\r\n');
  let bytes: Uint8Array;
  try { bytes = core.encode_text(t, enc, false); } catch { bytes = core.encode_text(t, 'utf-8', false); }
  const f = await platform.saveTextAs(work?.textName ?? doc?.name ?? 'book.txt', bytes, 'text');
  if (f) setStatus(`本文を書き出しました：${f.name}`);
}

async function openFile() {
  if (!(await confirmDiscard())) return;
  const f = await platform.openText();
  if (f) await loadText(f);
}

function encodeCurrent(): Uint8Array | null {
  let t = text();
  if (crlf) t = t.replace(/\n/g, '\r\n');
  try { return core.encode_text(t, encoding, bom); } catch (bad) {
    return null;
  }
}

async function save(as = false): Promise<boolean> {
  let bytes = work ? workBytes() : encodeCurrent();
  if (!bytes) {
    const i = await message(`${encodingLabel} で保存できない文字があります`, 'UTF-8 で保存しますか？', ['キャンセル', 'UTF-8 で保存']);
    if (i !== 1) return false;
    encoding = 'utf-8'; encodingLabel = 'UTF-8'; bom = false;
    bytes = encodeCurrent()!;
  }
  const rev = editRev;   // 書き出す中身の版。保存の窓や書き込みのあいだに書き換えたら、変更ありのままにする
  const f = !as && doc && platform.canSaveInPlace(doc)
    ? await platform.saveText(doc, bytes)
    : await platform.saveTextAs(doc?.name ?? 'book.txt', bytes, work ? 'work' : 'text');
  if (!f) return false;
  const moved = work && f.path && f.path !== doc?.path;
  doc = f;
  // 作業ファイルの場所が決まったので、相対パスを付け直して書き直す
  if (moved) { const again = await platform.saveText(f, workBytes()).catch(() => null); if (again) doc = again; }
  setDirty(editRev !== rev);
  updateTitle();
  remember();
  addRecent(f.path);
  if (!dirty) clearDraft();
  setStatus(dirty ? `保存しました：${f.name}（保存のあいだに書き換えた分は、まだ保存していません）` : `保存しました：${f.name}`);
  return true;
}

async function newFile() {
  if (!(await confirmDiscard())) return;
  doc = null; work = null; encoding = 'utf-8'; encodingLabel = 'UTF-8'; bom = false; crlf = false;
  resetDoc(view, '', fontPx);
  setDirty(false); updateTitle(); refreshPageStarts();
  problems = []; renderProblems(); built = false; preview.setBook(null);
  if (pvWindow) pvChannel.send({ type: 'book', data: null });
  if (showOutline) refreshOutline();
}

function setImages(set: ImageSet) {
  images = set;
  conv.clear_images();
  for (const [n, b] of set.files) conv.add_image(n, b);
  preview.setImages(set.files);
  sendImagesToWindow();
  updateSettingsBar();
}

async function pickImages() {
  const set = await platform.pickImages(doc);
  if (!set) return;
  setImages(set);
  remember();
  if (work) setDirty(true);
  convert();
}

async function reloadImages() {
  if (!images) { await pickImages(); return; }
  const before = images.files.size;
  const set = await platform.reloadImages(images);
  if (!set) { setStatus('この画像は読み直せません。もう一度「選ぶ…」から選んでください', true); return; }
  setImages(set);
  convert();
  setStatus(`画像フォルダを読み直しました（${before} → ${set.files.size} 点）`);
}

/** 最近使ったファイル（デスクトップ版。新しい順に 10 まで） */
function recentFiles(): string[] {
  try { const v = JSON.parse(store.get('recent') || '[]'); return Array.isArray(v) ? v.filter((x) => typeof x === 'string') : []; } catch { return []; }
}
function addRecent(path?: string) {
  if (!path) return;
  store.set('recent', JSON.stringify([path, ...recentFiles().filter((p) => p !== path)].slice(0, 10)));
  installMenu();
}
async function openPath(path: string) {
  if (!platform.openTextAt) return;
  if (doc?.path === path) { view.focus(); return; }
  if (!(await confirmDiscard())) return;
  const f = await platform.openTextAt(path).catch(() => null);
  if (!f) {
    store.set('recent', JSON.stringify(recentFiles().filter((p) => p !== path)));
    installMenu();
    await message('開けませんでした', `ファイルが見つかりません。\n${path}`);
    return;
  }
  await loadText(f);
}
async function openRecent() {
  const list = recentFiles();
  if (!list.length) { await message('最近使ったファイル', 'まだありません。'); return; }
  const label = (p: string) => `${basename(p)}　（${dirname(p)}）`;
  const pick = await choose('最近使ったファイル', list.map(label));
  if (pick) await openPath(list[list.map(label).indexOf(pick)]);
}

async function pickConfig() {
  const c = await platform.pickConfig(doc);
  if (!c) return;
  config = c;
  remember();
  if (work) setDirty(true);
  updateSettingsBar();
  if (c.cssName && !c.css) {
    await message('CSS が見つかりません', `設定の css にある「${c.cssName}」が読めませんでした。` +
      (platform.kind === 'browser' ? '設定ファイルといっしょに選んでください。' : '設定ファイルの場所から見た位置で書いてください。'));
  }
  convert();
}

async function editConfigFile() {
  const stem = (doc?.name ?? '').replace(/\.[^.]*$/, '');
  let cur: ConfigFile = config ?? { name: (stem || 'book') + '.toml', text: '' };
  const isNew = !config;
  const result = await openConfigEditor({
    name: cur.name, path: cur.path, text: isNew ? null : cur.text, newTitle: stem,
    cssExists: async (name) => (work ? basename(name) === basename(cur.cssName ?? '') && cur.css !== undefined : platform.cssExists(cur, name)),
    pickCss: async () => {
      if (work) {
        // 作業ファイルでは、CSS の中身を作業ファイルに入れる
        const c = await platform.pickCssText();
        if (!c) return null;
        cur = { ...cur, cssName: c.name, css: c.text };
        return c.name;
      }
      const r = await platform.pickCss(cur);
      if (!r) return null;
      cur = r.config;
      return r.name;
    },
    pickImage: async (title) => pickImageName(title),
    save: async (t) => {
      if (work) {
        const name = CSS_IN_CONFIG.exec(t)?.[1];
        const keep = name && cur.cssName && basename(name) === basename(cur.cssName);
        config = cur = { name: cur.name, text: t, cssName: name, css: keep ? cur.css : undefined };
        setDirty(true); updateSettingsBar(); convert();
        return { name: cur.name, path: undefined };
      }
      const saved = await platform.saveConfig(cur, t);
      if (!saved) return null;
      cur = saved;
      config = saved;
      remember();
      updateSettingsBar();
      convert();
      return { name: saved.name, path: saved.path };
    },
  });
  if (result && config?.cssName && !config.css) {
    await message('CSS が見つかりません', `設定の css にある「${config.cssName}」が読めませんでした。` +
      (platform.kind === 'browser' ? '設定の画面の「選ぶ…」で CSS を選んでください。' : '設定ファイルの場所から見た位置で書いてください。'));
  }
}

// ================================================================ 注記を入れる

function replace(from: number, to: number, insert: string, cursor?: number) {
  view.dispatch({
    changes: { from, to, insert },
    selection: { anchor: from + (cursor ?? insert.length) },
    scrollIntoView: true,
    annotations: isolateHistory.of('full'),
    userEvent: 'input.annotation',
  });
  view.focus();
}

function selectedLines(): { from: number; to: number } {
  const d = view.state.doc;
  const sel = view.state.selection.main;
  const a = d.lineAt(sel.from);
  let b = d.lineAt(sel.to);
  if (sel.to > sel.from && sel.to === b.from && b.number > a.number) b = d.line(b.number - 1);
  return { from: a.from, to: b.to };
}

function insertLine(s: string) {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  if (line.text.trim() === '') replace(line.from, line.to, s);
  else replace(line.to, line.to, '\n' + s);
}

function addPrefix(s: string) {
  const r = selectedLines();
  const body = view.state.doc.sliceString(r.from, r.to);
  const out = body.split('\n').map((l) => s + l).join('\n');
  replace(r.from, r.to, out);
}

function wrapBlock(open: string, close: string) {
  const sel = view.state.selection.main;
  if (sel.empty) {
    const start = view.state.doc.lineAt(sel.head).from;
    const [t, cur] = core.block(open, close, '') as [string, number];
    replace(start, start, t, cur);
    return;
  }
  const r = selectedLines();
  const d = view.state.doc;
  const to = r.to < d.length ? r.to + 1 : r.to;      // 行末の改行も含めて囲む
  const [t, cur] = core.block(open, close, d.sliceString(r.from, to)) as [string, number];
  replace(r.from, to, t, cur);
}

/** 原稿の中でまだ使っていない ID（n001・ref1 など） */
function nextId(prefix: string): string {
  const t = view.state.doc.toString();
  for (let i = 1; ; i++) {
    const id = prefix === 'n' ? `n${String(i).padStart(3, '0')}` : `${prefix}${i}`;
    if (!t.includes(`：${id}］`) && !t.includes(`（${id}）`)) return id;
  }
}

function imageNames(): string[] { return images ? Array.from(images.files.keys()).sort() : []; }

async function pickImageName(title: string): Promise<string | null> {
  const names = imageNames();
  if (!names.length) {
    await message('画像がありません', '先に、上の欄で画像フォルダ（画像）を選んでください。');
    return null;
  }
  return chooseImage(title, names.map((name) => ({ name, url: preview.imageUrl(name) })), `画像フォルダ：${images!.label}`);
}

async function perform(a: Action) {
  const st = view.state;
  const sel = st.selection.main;
  const selected = st.doc.sliceString(sel.from, sel.to);
  switch (a.t) {
    case 'line': insertLine(a.s); break;
    case 'prefix': addPrefix(a.s); break;
    case 'decorate': {
      if (selected.includes('\n')) { await message('一行の中で選んでください', '文字の飾りは、行をまたいで付けられません。'); return; }
      const [t, cur] = core.decorate(a.name, selected) as [string, number];
      // ルビの親文字を選んだときは、注記をルビの後ろに置く（猫《ねこ》［＃「猫」に傍点］）
      const ruby = selected && t.startsWith(selected) ? /^《[^《》\n]*》/.exec(st.doc.sliceString(sel.to, Math.min(st.doc.length, sel.to + 200))) : null;
      if (ruby) { const at = sel.to + ruby[0].length; replace(at, at, t.slice(selected.length)); break; }
      replace(sel.from, sel.to, t, cur);
      break;
    }
    case 'block': wrapBlock(a.open, a.close); break;
    case 'indentBlock': {
      const v = await askIndentBlock((n, m) => { const [o, c] = core.indent_block(n, m ?? undefined) as [string, string]; return `${o}\n（選んだ行）\n${c}`; }); if (!v) return;
      const [open, close] = core.indent_block(v[0], v[1] ?? undefined) as [string, string];
      wrapBlock(open, close);
      break;
    }
    case 'indent': {
      const n = await askNumber('字下げ', '何字下げますか？', 2, 1, (k) => `［＃${core.fullwidth(k)}字下げ］（選んだ行の頭に）`); if (n === null) return;
      addPrefix(`［＃${core.fullwidth(n)}字下げ］`);
      break;
    }
    case 'raise': {
      const n = await askNumber('地から字上げ', '地から何字上げますか？', 2, 1, (k) => `［＃地から${core.fullwidth(k)}字上げ］（選んだ行の頭に）`); if (n === null) return;
      addPrefix(`［＃地から${core.fullwidth(n)}字上げ］`);
      break;
    }
    case 'here': replace(sel.from, sel.from, a.s); break;
    case 'raiseHere': {
      const n = await askNumber('ここから後ろを字上げ', '地から何字上げますか？', 2, 1, (k) => `［＃地から${core.fullwidth(k)}字上げ］`); if (n === null) return;
      replace(sel.from, sel.from, `［＃地から${core.fullwidth(n)}字上げ］`);
      break;
    }
    case 'raiseBlock': {
      const n = await askNumber('範囲の字上げ', '地から何字上げますか？', 2, 1, (k) => `［＃ここから地から${core.fullwidth(k)}字上げ］\n（選んだ行）\n［＃ここで字上げ終わり］`); if (n === null) return;
      wrapBlock(`［＃ここから地から${core.fullwidth(n)}字上げ］`, '［＃ここで字上げ終わり］');
      break;
    }
    case 'ruby': {
      if (selected.includes('\n')) { await message('一行の中で選んでください', 'ルビを付ける文字は、一行の中で選んでください。'); return; }
      let base = selected;
      // すでにルビの付いた文字（見当《けんとう》・｜X《よみ》）を選んだときは、ルビを付け直す
      const had = /^｜?([^《》｜\n]+)《[^《》]*》$/.exec(base);
      if (had) base = had[1];
      else if (/[《》｜]/.test(base)) { await message('ルビを付けられません', '《》や｜を含む文字には、ルビを付けられません。ルビの付いた語なら、その語だけ（よみまで）を選んでください。'); return; }
      let reading: string | null;
      if (!base) {
        const r = await ask('ルビ', [{ label: '親文字' }, { label: 'よみ' }], 'OK', ([b0, y]) => (b0 && y ? { text: core.ruby(b0, y, '') } : { text: '' }));
        if (!r || !r[0] || !r[1]) return;
        [base, reading] = r;
      } else {
        reading = await askText('ルビ', `「${base}」のよみ`, '', '', (y) => ({ text: y ? core.ruby(base, y, '') : '' }));
        if (!reading) return;
      }
      const before = Array.from(st.doc.sliceString(Math.max(0, sel.from - 2), sel.from));
      const prev = before.length && before[before.length - 1] !== '\n' ? before[before.length - 1] : '';
      replace(sel.from, sel.to, core.ruby(base, reading!, prev));
      break;
    }
    case 'periodical':
      if (selected.includes('\n')) { await message('一行の中で選んでください', '誌名は、行をまたいで付けられません。'); return; }
      replace(sel.from, sel.to, `《《${selected}》》`, 2 + selected.length); break;
    case 'gaiji': {
      const r = await ask('外字', [{ label: '字の説明', placeholder: '木＋世' },
                                  { label: 'Unicode の符号位置', placeholder: 'U+6318', hint: '分からなければ空のまま' }], 'OK',
                                  ([d0, u]) => {
                                    if (u.trim() && !/^U\+[0-9A-Fa-f]{4,6}$/.test(u.trim())) return { text: '', error: 'U+ と 16 進の 4〜6 桁で書いてください（例：U+6318）' };
                                    return { text: d0 ? core.gaiji(d0, u) : '' };
                                  });
      if (!r || !r[0]) return;
      replace(sel.from, sel.to, core.gaiji(r[0], r[1]));
      break;
    }
    case 'sideRuby': {
      if (!selected || selected.includes('\n') || /[《》｜［］]/.test(selected)) {
        await message('文字を選んでください', `${a.kind}を付ける文字を、一行の中で選んでください。`); return;
      }
      const y = await askText(a.left ? '左にルビ' : '注記', `「${selected}」に付ける${a.kind}`, a.kind === '注記' ? 'ママ' : '', '',
        (v) => ({ text: v ? `${selected}［＃「${selected}」${a.left ? 'の左' : ''}に「${v}」の${a.kind}］` : '' }));
      if (!y) return;
      replace(sel.from, sel.to, `${selected}［＃「${selected}」${a.left ? 'の左' : ''}に「${y}」の${a.kind}］`);
      break;
    }
    case 'widthBlock': {
      const n = await askNumber('範囲の字詰め', '一行を何字にしますか？', 20, 1, (k) => `［＃ここから${core.fullwidth(k)}字詰め］\n（選んだ行）\n［＃ここで字詰め終わり］`); if (n === null || n < 1) return;
      wrapBlock(`［＃ここから${core.fullwidth(n)}字詰め］`, '［＃ここで字詰め終わり］');
      break;
    }
    case 'table': {
      const r0 = sel.empty ? null : selectedLines();
      const src = r0 ? st.doc.sliceString(r0.from, r0.to) : '';
      const rowsOf = (t: string) => t.split('\n').filter((l) => l.trim() !== '').map((l) => l.split('\t'));
      const r = await ask('表', [
        { label: '表の中身（一行が一行、列は Tab キーで区切る）', value: src, multiline: true, tabs: true,
          hint: '表計算ソフトからの貼り付けもそのまま使えます。縦書きの本でも表は横組み' },
        { label: '先頭の行を列の見出しにする', value: '1', check: true },
      ], '入れる', ([t, h]) => {
        const rows = rowsOf(t);
        if (!rows.length) return { text: '', error: '中身を書いてください' };
        const ns = rows.map((x) => x.length);
        const n = ns[0];
        const bad = ns.findIndex((k) => k !== n);
        const open = h ? '［＃ここから表、先頭行は見出し］' : '［＃ここから表］';
        const text = `${open}\n${rows.map((x) => x.join('\t')).join('\n')}\n［＃ここで表終わり］`;
        if (bad >= 0) return { text, error: `列の数がそろっていません（1 行目は ${n} 列、${bad + 1} 行目は ${ns[bad]} 列）`, table: { header: !!h, rows } };
        if (n < 2) return { text, error: '列が一つだけです。列は Tab キーで区切ってください', table: { header: !!h, rows } };
        return { text, table: { header: !!h, rows } };
      });
      if (!r) return;
      const rows = rowsOf(r[0]);
      if (!rows.length) return;
      const open = r[1] ? '［＃ここから表、先頭行は見出し］' : '［＃ここから表］';
      const body = `${open}\n${rows.map((x) => x.join('\t')).join('\n')}\n［＃ここで表終わり］`;
      if (r0) replace(r0.from, r0.to, body);
      else insertLine(body);
      break;
    }
    case 'anchor': {
      const id = await askText('参照先', 'ID（半角の英数字・_・-）', nextId('ref'), '',
        (v) => (/^[A-Za-z0-9_-]{1,64}$/.test(v) ? { text: `［＃参照先：${v}］` } : { text: '', error: '半角の英数字・_・- の 64 字までにしてください' })); if (!id) return;
      if (!/^[A-Za-z0-9_-]{1,64}$/.test(id)) { await message('ID が使えません', '半角の英数字・_・- の 64 字までにしてください。'); return; }
      insertLine(`［＃参照先：${id}］`);
      break;
    }
    case 'xref': case 'extlink': {
      if (selected.includes('\n')) { await message('一行の中で選んでください', 'リンクにする文字は、一行の中で選んでください。'); return; }
      const ext = a.t === 'extlink';
      const r = await ask(ext ? '外部リンク' : '参照', [
        { label: ext ? 'URL' : '参照先の ID', placeholder: ext ? 'https://' : 'ref1' },
        { label: '表示する文字', value: selected }], 'OK', ([u, t]) => {
          const okId = ext ? /^https?:\/\/[A-Za-z0-9\-._~:/?#[\]@!$&'()*+,;=%]+$/.test(u) : /^[A-Za-z0-9_-]{1,64}$/.test(u);
          if (u && !okId) return { text: '', error: ext ? 'URL は http:// か https:// で始まる半角で書いてください' : 'ID は半角の英数字・_・- の 64 字までです' };
          return { text: u && t ? `［＃${ext ? '外部リンク' : '参照'}（${u}）：${t}］` : '' };
        });
      if (!r || !r[0] || !r[1]) return;
      if (ext ? !/^https?:\/\/[A-Za-z0-9\-._~:/?#[\]@!$&'()*+,;=%]+$/.test(r[0]) : !/^[A-Za-z0-9_-]{1,64}$/.test(r[0])) {
        await message('書き方が違います', ext ? 'URL は http:// か https:// で始まる半角で書いてください。' : 'ID は半角の英数字・_・- の 64 字までです。'); return;
      }
      replace(sel.from, sel.to, `［＃${ext ? '外部リンク' : '参照'}（${r[0]}）：${r[1]}］`);
      break;
    }
    case 'note': {
      const id = nextId('n');
      const body = await askText(a.kind, `${a.kind}の本文`, '', '改行して何段落でも書けます。あとで原稿の中で直せます',
        (v) => ({ text: `［＃注参照：${id}］\n…\n［＃ここから${a.kind}：${id}］\n${v}\n［＃ここで${a.kind}終わり］` }), true); if (body === null) return;
      const line = st.doc.lineAt(sel.to);
      const def = `\n［＃ここから${a.kind}：${id}］\n${body}\n［＃ここで${a.kind}終わり］`;
      const ref = `［＃注参照：${id}］`;
      view.dispatch({
        changes: [{ from: sel.to, insert: ref }, { from: line.to, insert: def }],
        selection: { anchor: sel.to + ref.length },
        scrollIntoView: true, annotations: isolateHistory.of('full'), userEvent: 'input.annotation',
      });
      view.focus();
      break;
    }
    case 'kaeriten': {
      const k = await choose('返り点', ['レ', '一', '二', '三', '四', '上', '中', '下', '甲', '乙', '丙', '丁', '天', '地', '人', '一レ', '上レ', '甲レ', '天レ'],
        '返り点を付ける字の直後で選んでください。');
      if (!k) return;
      replace(sel.to, sel.to, `［＃${k}］`);
      break;
    }
    case 'okuri': {
      const k = await askText('訓点送り仮名', '送り仮名', '', '例：ヲ・ニ・ス', (v) => ({ text: v ? `［＃（${v}）］` : '' })); if (!k) return;
      replace(sel.to, sel.to, `［＃（${k}）］`);
      break;
    }
    case 'accent': {
      if (selected.includes('\n')) { await message('一行の中で選んでください', 'アクセント分解は、一行の中で選んでください。'); return; }
      const t = await askText('アクセント分解', '欧文（アクセントは字の後ろに記号で）', selected,
        "例：cafe' → café、Ma:dchen → Mädchen、Espan~a → España。` ' ^ : ~ & , / _ と ae& oe& s&",
        (v) => (/[^\x20-\x7E]/.test(v) ? { text: '', error: '半角の英数字と記号だけにしてください' } : { text: v ? `〔${v}〕` : '' }));
      if (!t) return;
      if (/[^\x20-\x7E]/.test(t)) { await message('半角の欧文で書いてください', 'アクセント分解の中は、半角の英数字と記号だけにしてください。'); return; }
      replace(sel.from, sel.to, `〔${t}〕`);
      break;
    }
    case 'imageGaiji': {
      const img = await pickImageName('外字の画像を選ぶ'); if (!img) return;
      const d = await askText('画像外字', '字の説明', '', '例：「木＋世」', (v) => ({ text: `※［＃画像外字（${img}）${v ? '：' + v : ''}］` })); if (d === null) return;
      replace(sel.from, sel.to, `※［＃画像外字（${img}）${d ? '：' + d : ''}］`);
      break;
    }
    case 'teisei': {
      if (!selected || selected.includes('\n') || /[「」［］]/.test(selected)) { await message('文字を選んでください', '注記を付ける文字を、一行の中で選んでください。'); return; }
      if (a.mama) { replace(sel.to, sel.to, `［＃「${selected}」はママ］`); break; }
      const y = await askText('底本では', `「${selected}」は、底本では何でしたか？`, '', '', (v) => ({ text: v ? `［＃「${selected}」は底本では「${v}」］` : '' })); if (!y) return;
      replace(sel.to, sel.to, `［＃「${selected}」は底本では「${y}」］`);
      break;
    }
    case 'figure': {
      const img = await pickImageName('図版の画像を選ぶ'); if (!img) return;
      const cap = await askText('図', '説明（なくてもよい）', '', '「／」で改行', (v) => ({ text: core.figure(img, v) })); if (cap === null) return;
      insertLine(core.figure(img, cap));
      break;
    }
    case 'opener': {
      const img = await pickImageName('章扉の画像を選ぶ'); if (!img) return;
      const t = await askText('章扉', '章の題名（目次に使う）', '', '「補遺／書誌」で階層。空なら直後の見出しから', (v) => ({ text: core.opener(img, v) })); if (t === null) return;
      insertLine(core.opener(img, t));
      break;
    }
    case 'chapter': {
      const t = await askText('章', '章の題名（目次に使う）', '', '「補遺／書誌」で階層', (v) => ({ text: v ? `［＃章：${v}］` : '' })); if (!t) return;
      insertLine(`［＃章：${t}］`);
      break;
    }
  }
}

// ================================================================ 命令（メニュー・ショートカット・右クリックで共通）

const URL_DOCS = 'https://github.com/ktomoyukiGIT/egword2epub/blob/main/docs/annotations.md';
const URL_HOME = 'https://github.com/ktomoyukiGIT/egword2epub#readme';
const URL_MANUAL = 'https://ktomoyukigit.github.io/egword2epub/manuals/';
const isWindows = /Win/.test(navigator.platform);
const revealLabel = () => isMac ? 'Finder で表示' : isWindows ? 'エクスプローラーで表示' : 'テキストのフォルダを開く';
const editorFocused = () => view.hasFocus;

function quitApp() {
  confirmDiscard().then((ok) => { if (ok) (window as any).__TAURI__.core.invoke('quit_app'); });
}

async function about() {
  await message('egword2EPUB', `バージョン ${core.version()}（${platform.kind === 'desktop' ? 'アプリ' : 'ブラウザ'}版）\n\n` +
    'egword Universal 2 の書き出しテキストから、脚注・文末注つきの縦書き EPUB3 を作ります。\n注記の書き方は SoraEPUB・tomBinder と共通です。');
}

function setFollow(on: boolean) {
  follow = on;
  store.set('follow', on ? 'on' : 'off');
  $<HTMLInputElement>('pv-track').checked = on;
  installMenu();
  if (on) { lastPreviewLine = -1; lastPreviewHead = -1; updatePosition(); }
  setStatus(on ? 'プレビューをカーソルに追随させます' : 'プレビューはカーソルに追随しません');
}

const ZOOM_MIN = 50, ZOOM_MAX = 300;
function setPreviewZoom(z: number) {
  z = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, Math.round(z / 10) * 10));
  appearance = { ...appearance, zoom: z };
  store.set('appearance', JSON.stringify(appearance));
  preview.setZoom(z);
  if (pvWindow) pvChannel.send({ type: 'zoom', data: z });
  showZoom();
}
function showZoom() {
  const z = appearance.zoom;
  $('pv-zoom-reset').textContent = `${z}%`;
  $<HTMLButtonElement>('pv-zoom-out').disabled = z <= ZOOM_MIN;
  $<HTMLButtonElement>('pv-zoom-in').disabled = z >= ZOOM_MAX;
}

function setViewMode(m: ViewMode) {
  viewMode = m;
  store.set('viewMode', m);
  document.body.dataset.view = m;
  document.querySelectorAll<HTMLButtonElement>('#view-switch button').forEach((b) => {
    b.classList.toggle('on', b.dataset.view === m);
    b.setAttribute('aria-pressed', String(b.dataset.view === m));
  });
  installMenu();
  if (m !== 'preview') view.requestMeasure();
}

function toggleAuto() { autoPreview = !autoPreview; ($('pv-auto') as HTMLInputElement).checked = autoPreview; store.set('autoPreview', autoPreview ? 'on' : 'off'); installMenu(); }
function toggleProof() { showProof = !showProof; ($('pb-proof') as HTMLInputElement).checked = showProof; store.set('proof', showProof ? 'on' : 'off'); convert(); installMenu(); }

async function editAppearance() {
  appearance = await openAppearance(appearance, (a) => { applyAppearance(a); preview.setZoom(a.zoom); if (pvWindow) pvChannel.send({ type: 'zoom', data: a.zoom }); },
    { px: fontPx, set: setFontPx }, () => platform.listFonts());
  showZoom();
  store.set('appearance', JSON.stringify(appearance));
}

/** 行の数の変わらない書き換え：変わった行だけを入れ替える（カーソルや表示の位置を保つ） */
function replaceLines(after: string, userEvent: string) {
  const lines = after.split('\n');
  const changes = text().split('\n').flatMap((l, i) => {
    if (l === lines[i]) return [];
    const at = view.state.doc.line(i + 1);
    return [{ from: at.from, to: at.to, insert: lines[i] }];
  });
  view.dispatch({ changes, annotations: isolateHistory.of('full'), userEvent });
}

const undoHint = () => `${isMac ? '⌘Z' : 'Ctrl+Z'} で戻せます`;

/** ルビの形の傍点（しとしと《﹅﹅﹅﹅》）を、すべて傍点の注記に直す。返り値は知らせる文（直すものがなければ空） */
function dotsToAnnotations(): string {
  const [after, done, left] = core.dots_to_annotations(text()) as [string, number, number];
  if (!done) return '';
  replaceLines(after, 'input.dots');
  return `傍点 ${done} か所を注記に直しました${left ? `（${left} か所は、付ける文字が決められないのでそのまま）` : ''}。${undoHint()}`;
}

async function convertDots() {
  const done = dotsToAnnotations();
  if (done) setStatus(done);
  else await message('傍点のルビを注記に直す', text().includes('《﹅') ? '付ける文字の決められる傍点がありませんでした。' : 'ルビの形の傍点（《﹅﹅﹅》）はありませんでした。');
  view.focus();
}

function toggleAutoDots() { autoDots = !autoDots; store.set('autoDots', autoDots ? 'on' : 'off'); installMenu(); setStatus(`取り込むときに、傍点のルビを注記に${autoDots ? '直します' : '直しません'}`); }

/** 書き出しを整える窓の結果を、一度で戻せる形で原稿に入れる */
async function tidy<T>(title: string, found: T[], none: string, open: (found: T[]) => Promise<Change[] | null>) {
  if (!found.length) { await message(title, none); return; }
  const before = view.state.doc;
  const changes = await open(found);
  if (changes?.length && view.state.doc === before) {
    view.dispatch({ changes, annotations: isolateHistory.of('full'), userEvent: 'input.tidy' });
    setStatus(`${title}：${changes.length} か所を直しました。${undoHint()}`);
  }
  view.focus();
}

function tidyChapters() {
  const plan = core.chapter_plan(text()) as ChapterPlan;
  return tidy(COMMANDS['edit.chapters'].label.replace('…', ''), plan.chapters,
    '目次の頁が見つかりませんでした。「目次」で始まり、題と頁の番号が並ぶ頁を探します。', () => chooseChapters(plan));
}
const tidyRuby = () => tidy('ルビの範囲を確かめる', core.ruby_ranges(text()) as RubyRange[], '範囲の怪しいルビは見つかりませんでした。', chooseRubyRanges);
const tidyBrackets = () => tidy('《　》を仕分ける', core.brackets(text()) as BracketGroup[], '仕分けの要る《　》はありませんでした。', sortBrackets);

async function revealDoc() {
  if (platform.kind !== 'desktop' || !doc?.path) { await message(revealLabel(), '保存したテキストを開いているときに使えます。'); return; }
  (window as any).__TAURI__.core.invoke('reveal', { path: doc.path });
}

const COMMANDS: Record<string, Command> = {
  'file.new': { label: '新規', run: newFile, key: platformKey('Mod-n') },
  'file.open': { label: '開く…', run: openFile, key: 'Mod-o' },
  'file.save': { label: '保存', run: () => save(), key: 'Mod-s' },
  'file.saveAs': { label: '別名で保存…', run: () => save(true), key: 'Mod-Shift-s' },
  'file.images': { label: '画像フォルダを選ぶ…', run: pickImages },
  'file.saveWork': { label: '作業ファイルとして保存…', run: saveAsWork },
  'file.reimport': { label: '本文を取り込み直す…', run: reimportBody },
  'file.exportBody': { label: '本文をテキストに書き出す…', run: exportBody },
  'file.reloadImages': { label: '画像フォルダを読み直す', run: reloadImages },
  'file.recent': { label: '最近使ったファイル…', run: openRecent },
  'file.clearRecent': { label: '一覧を消す', run: () => { store.set('recent', '[]'); installMenu(); } },
  'file.config': { label: '設定ファイルを選ぶ…', run: pickConfig },
  'file.editConfig': { label: '設定ファイルを編集…', run: editConfigFile },
  'file.drafts': { label: '書きかけから戻す…', run: chooseDraft },
  'file.export': { label: 'EPUB を書き出す…', run: exportEpub, key: 'Mod-Shift-e' },
  'file.reveal': { label: revealLabel(), run: revealDoc },
  'file.quit': { label: '終了', run: quitApp },
  'edit.undo': { label: '取り消す', run: () => { if (editorFocused() || !(document.activeElement instanceof HTMLInputElement || document.activeElement instanceof HTMLTextAreaElement)) undo(view); else document.execCommand('undo'); } },
  'edit.redo': { label: 'やり直す', run: () => { if (editorFocused() || !(document.activeElement instanceof HTMLInputElement || document.activeElement instanceof HTMLTextAreaElement)) redo(view); else document.execCommand('redo'); } },
  'edit.find': { label: '探す・置き換え…', run: () => openSearchPanel(view), key: 'Mod-f' },
  'edit.ruby': { label: 'ルビ…', run: () => perform({ t: 'ruby' }), key: 'Mod-r' },
  'edit.chapters': { label: '目次の頁から章を付ける…', run: tidyChapters },
  'edit.rubyRange': { label: 'ルビの範囲を確かめる…', run: tidyRuby },
  'edit.brackets': { label: '《　》を誌名とルビに仕分ける…', run: tidyBrackets },
  'edit.dots': { label: '傍点のルビを注記に直す', run: convertDots },
  'edit.autoDots': { label: '取り込むときに傍点を注記に直す', run: toggleAutoDots, check: () => autoDots },
  'view.check': { label: '調べる（問題の一覧を作り直す）', run: () => { convert(); if (isNarrow() && problems.length) showTab('problems'); }, key: 'Mod-k', keys: ['Mod-Shift-p'] },
  'view.nextProblem': { label: '次の問題', run: () => (searchPanelOpen(view.state) ? findNext(view) : stepProblem(1)), key: 'Mod-g' },
  'view.prevProblem': { label: '前の問題', run: () => (searchPanelOpen(view.state) ? findPrevious(view) : stepProblem(-1)), key: 'Mod-Shift-g' },
  'view.outline': { label: '目次の横欄', run: () => setSidebar(!showOutline), check: () => showOutline, key: 'Mod-Shift-o' },
  'view.auto': { label: 'プレビューを自動で更新', run: toggleAuto, check: () => autoPreview },
  'view.proof': { label: '校正の指摘も出す', run: toggleProof, check: () => showProof },
  'view.pvNext': { label: 'プレビューの次の頁', run: () => preview.step(1), key: 'Alt-ArrowLeft' },
  'view.pvPrev': { label: 'プレビューの前の頁', run: () => preview.step(-1), key: 'Alt-ArrowRight' },
  'view.pvWindow': { label: 'プレビューを別の窓に出す', run: togglePreviewWindow, check: () => pvWindow },
  'view.reader': { label: '通し読み', run: openReader, key: 'Mod-Shift-r' },
  'view.zoomIn': { label: '文字を大きく', run: () => zoom(1), key: 'Mod-=', keys: ['Mod-Shift-='] },
  'view.zoomOut': { label: '文字を小さく', run: () => zoom(-1), key: 'Mod--' },
  'view.follow': { label: 'プレビューをカーソルに追随', run: () => setFollow(!follow), check: () => follow },
  'view.split': { label: '原稿とプレビューを並べる', run: () => setViewMode('split'), check: () => viewMode === 'split' },
  'view.editorOnly': { label: '原稿だけを出す', run: () => setViewMode('editor'), check: () => viewMode === 'editor' },
  'view.previewOnly': { label: 'プレビューだけを出す', run: () => setViewMode('preview'), check: () => viewMode === 'preview' },
  'view.pvZoomIn': { label: 'プレビューを大きく', run: () => setPreviewZoom(appearance.zoom + 10) },
  'view.pvZoomOut': { label: 'プレビューを小さく', run: () => setPreviewZoom(appearance.zoom - 10) },
  'view.pvZoomReset': { label: 'プレビューを 100% に', run: () => setPreviewZoom(100) },
  'view.appearance': { label: '表示の設定…', run: editAppearance, key: 'Mod-,' },
  'help.manual': { label: '制作ガイド集（操作マニュアル・注記リファレンス）', run: () => platform.openExternal(URL_MANUAL) },
  'help.docs': { label: '注記の一覧（ウェブ）', run: () => platform.openExternal(URL_DOCS) },
  'help.home': { label: 'egword2EPUB の説明（ウェブ）', run: () => platform.openExternal(URL_HOME) },
  'help.about': { label: 'egword2EPUB について', run: about },
};

/** ブラウザでは ⌘N などがブラウザの命令なので、アプリでだけ使う */
function platformKey(k: string): string | undefined { return platform.kind === 'desktop' ? k : undefined; }

let keys: Map<string, string> | null = null;
function commandForKey(e: KeyboardEvent): string | null {
  keys ??= keyIndex(COMMANDS, isMac);
  return keys.get(keyName(e, isMac)) ?? null;
}

let lastRun = { id: '', src: '', t: 0 };
/** 命令を動かす。メニューのショートカットと画面のキーの両方から同じ命令が来たら、一度だけにする */
function runCommand(id: string, src: 'key' | 'menu' | 'ctx') {
  const now = Date.now();
  if (lastRun.id === id && lastRun.src !== src && now - lastRun.t < 350) return;
  lastRun = { id, src, t: now };
  if (id.startsWith('recent:')) {
    const p = recentFiles()[Number(id.slice(7))];
    if (p) openPath(p);
    return;
  }
  if (id.startsWith('pal:')) {
    const [, si, ii] = id.split(':').map(Number);
    const it = PALETTE[si]?.items[ii];
    if (it) perform(it.action);
    return;
  }
  COMMANDS[id]?.run();
}

/** アプリのメニューバーを作る */
function installMenu() {
  if (platform.kind !== 'desktop') return;
  (window as any).__TAURI__.core.invoke('install_menu', { menus: menuSpec(COMMANDS, isMac, recentFiles()) })
    .catch((e: unknown) => console.warn('メニューを作れませんでした', e));
}

/** 右クリックのメニューの中身 */
function contextEntries(): MenuEntry[] {
  const sel = view.state.selection.main;
  const has = !sel.empty;
  const pal = (label: string): MenuEntry => {
    for (const [si, sec] of PALETTE.entries()) {
      const ii = sec.items.findIndex((it) => it.label === label);
      if (ii >= 0) return { label, hint: sec.items[ii].hint, run: () => runCommand(`pal:${si}:${ii}`, 'ctx') };
    }
    return { label, disabled: true };
  };
  const entries: MenuEntry[] = [
    { label: '切り取り', disabled: !has, run: () => { view.focus(); document.execCommand('cut'); } },
    { label: 'コピー', disabled: !has, run: () => { view.focus(); document.execCommand('copy'); } },
    { label: '貼り付け', run: async () => {
      try {
        const t = await navigator.clipboard.readText();
        view.dispatch(view.state.replaceSelection(t.replace(/\r\n?/g, '\n')));
        view.focus();
      } catch { await message('貼り付けられませんでした', `${isMac ? '⌘V' : 'Ctrl+V'} で貼り付けてください。`); }
    } },
    { sep: true },
    pal('ルビ…'), pal('左にルビ…'), pal('「ママ」などの注記…'), pal('傍点'), pal('太字'), pal('縦中横'),
    { sep: true },
    pal('脚注…'), pal('文末注…'), pal('参照…'), pal('外部リンク…'),
  ];
  if (platform.kind === 'desktop' && doc?.path) entries.push({ sep: true }, { label: revealLabel(), run: revealDoc });
  return entries;
}

// ================================================================ 画面の組み立て

function buildPalette() {
  const box = $('palette-list');
  for (const sec of PALETTE) {
    const det = document.createElement('details');
    det.open = !!sec.open;
    const sum = document.createElement('summary');
    sum.textContent = sec.title;
    det.appendChild(sum);
    for (const it of sec.items) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'pal';
      b.textContent = it.label;
      if (it.key) { const k = document.createElement('kbd'); k.textContent = keyLabel(it.key, isMac); b.appendChild(k); }
      b.title = it.key ? `${it.hint}（${keyLabel(it.key, isMac)}）` : it.hint;
      b.addEventListener('mouseenter', () => { $('palette-hint').textContent = it.hint; });
      b.addEventListener('focus', () => { $('palette-hint').textContent = it.hint; });
      b.addEventListener('click', async () => { await perform(it.action); if (isNarrow()) showTab('edit'); });
      det.appendChild(b);
    }
    box.appendChild(det);
  }
}

const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
const isNarrow = () => window.matchMedia('(max-width: 820px)').matches;

function showTab(name: string) {
  document.body.dataset.tab = name;
  document.querySelectorAll<HTMLButtonElement>('#tabs button').forEach((b) => b.classList.toggle('on', b.dataset.tab === name));
  if (name === 'edit') view.requestMeasure();
}

const FONT_MIN = 9, FONT_MAX = 48;
function setFontPx(px: number) {
  fontPx = Math.max(FONT_MIN, Math.min(FONT_MAX, px));
  store.set('fontPx', String(fontPx));
  view.dispatch({ effects: fontSize.reconfigure(fontTheme(fontPx)) });
}
function zoom(d: number) { setFontPx(fontPx + d); }

function wire() {
  const on = (id: string, f: () => void) => $(id).addEventListener('click', f);
  on('btn-new', newFile);
  on('btn-open', openFile);
  on('btn-save', () => save());
  on('btn-more', () => {
    const r = $('btn-more').getBoundingClientRect();
    const cmd = (id: string, hint?: string): MenuEntry => ({ label: COMMANDS[id].label, hint, run: () => runCommand(id, 'ctx') });
    showContextMenu(r.left, r.bottom + 2, [
      cmd('file.saveWork', `本文・書誌・CSS・画像フォルダの場所を一つのファイル（.${WORK_EXT}）にまとめる`),
      { ...cmd('file.reimport', 'egword から書き出し直したテキストで、本文だけを入れ替える'), disabled: !work },
      cmd('file.exportBody', '本文だけをテキストに書き出す'),
      { sep: true },
      cmd('edit.chapters', '目次の頁の題を読み、章の始まりを推定する'),
      cmd('edit.rubyRange', '熟語の一部だけのルビが、熟語の全体に付いていないか'),
      cmd('edit.brackets', '誌名《《 》》か、漢字以外に付いたルビか'),
      cmd('edit.dots', 'egword が書き出した「文字《﹅﹅》」を「文字［＃「文字」に傍点］」に'),
      cmd('edit.autoDots', autoDots ? 'いまは入。押すと切る' : 'いまは切。押すと入れる'),
      { sep: true },
      cmd('file.saveAs'),
      cmd('file.drafts'),
      ...(platform.kind === 'desktop' ? [cmd('file.recent')] : []),
    ]);
  });
  on('btn-check', () => { convert(); if (isNarrow() && problems.length) showTab('problems'); });
  on('btn-export', exportEpub);
  on('img-pick', pickImages);
  on('img-reload', reloadImages);
  on('cfg-pick', pickConfig);
  on('cfg-edit', editConfigFile);
  on('cfg-clear', () => { config = null; remember(); if (work) setDirty(true); updateSettingsBar(); convert(); });
  on('pv-next', () => preview.step(1));
  on('pv-prev', () => preview.step(-1));
  on('pv-refresh', () => convert());
  on('pv-zoom-in', () => setPreviewZoom(appearance.zoom + 10));
  on('pv-zoom-out', () => setPreviewZoom(appearance.zoom - 10));
  on('pv-zoom-reset', () => setPreviewZoom(100));
  const track = $<HTMLInputElement>('pv-track');
  track.checked = follow;
  track.addEventListener('change', () => setFollow(track.checked));
  document.querySelectorAll<HTMLButtonElement>('#view-switch button').forEach((b) => b.addEventListener('click', () => setViewMode(b.dataset.view as ViewMode)));
  on('btn-find', () => { openSearchPanel(view); });
  on('pv-window', togglePreviewWindow);
  on('pv-reader', openReader);
  const proof = $<HTMLInputElement>('pb-proof');
  proof.checked = showProof;
  proof.addEventListener('change', () => { showProof = proof.checked; store.set('proof', showProof ? 'on' : 'off'); convert(); installMenu(); });
  const auto = $<HTMLInputElement>('pv-auto');
  auto.checked = autoPreview;
  auto.addEventListener('change', () => { autoPreview = auto.checked; store.set('autoPreview', autoPreview ? 'on' : 'off'); installMenu(); });
  document.querySelectorAll<HTMLButtonElement>('#tabs button').forEach((b) => b.addEventListener('click', () => showTab(b.dataset.tab!)));
  $('help-link').addEventListener('click', (e) => { e.preventDefault(); platform.openExternal(URL_MANUAL); });
  window.addEventListener('egword-open-external', (e) => platform.openExternal((e as CustomEvent).detail));

  // ⌘S などは、エディタの外にいても効くように
  window.addEventListener('keydown', (e) => {
    const mod = isMac ? e.metaKey || e.ctrlKey : e.ctrlKey;
    if (!mod && !e.altKey) return;
    if (e.defaultPrevented) return;   // エディタが受けたキー（⌘G・⌥← など）
    const id = commandForKey(e);
    if (!id) return;
    e.preventDefault();
    runCommand(id, 'key');
  });
  $('side-pal').addEventListener('click', () => setSidebar(false));
  $('side-ol').addEventListener('click', () => setSidebar(true));
  $('trail-next').addEventListener('click', () => stepProblem(1));
  $('trail-prev').addEventListener('click', () => stepProblem(-1));
  $('trail-close').addEventListener('click', hideTrail);
  // 右クリック：選んだ文字への注記など（Shift を押しながらなら、いつものメニュー）
  view.dom.addEventListener('contextmenu', (e) => {
    if (e.shiftKey) return;
    e.preventDefault();
    showContextMenu(e.clientX, e.clientY, contextEntries());
  });
  window.addEventListener('beforeunload', (e) => { if (dirty && platform.kind === 'browser') { e.preventDefault(); e.returnValue = ''; } });
}

// ================================================================ 書きかけ
// 保存していない書きかけを、原稿ごとに二世代残す（落ちたり閉じたりしたあとに戻せるように。ブラウザ版とアプリの両方）。
// 保存するか、「保存しない」を選ぶと、その原稿の書きかけは消える

interface Draft { name: string; path?: string | null; encoding: string; text: string; crlf?: boolean; at?: number }
interface DraftRecord { cur: Draft; prev?: Draft }

const draftKey = (path: string | null | undefined, name: string) => path ?? `名前なし:${name}`;
const currentKey = () => draftKey(doc?.path, doc?.name ?? '新しいテキスト.txt');

function draftIndex(): string[] {
  try { return JSON.parse(store.get('drafts') || '[]'); } catch { return []; }
}
function readRecord(key: string): DraftRecord | null {
  const raw = store.get('draft:' + key);
  if (!raw) return null;
  try { return JSON.parse(raw) as DraftRecord; } catch { return null; }
}
function writeRecord(key: string, r: DraftRecord | null) {
  const ix = draftIndex().filter((k) => k !== key);
  if (r) { store.set('draft:' + key, JSON.stringify(r)); ix.push(key); } else store.set('draft:' + key, null);
  store.set('drafts', JSON.stringify(ix));
}
function clearDraft(key = currentKey()) {
  writeRecord(key, null);
  $('draft-state').textContent = '';
}

/** 前の版（書きかけ一件だけ）の記録を、新しい形に移す */
function migrateDraft() {
  const raw = store.get('draft');
  if (!raw) return;
  try {
    const d = JSON.parse(raw) as Draft;
    const key = draftKey(d.path, d.name);
    if (!readRecord(key)) writeRecord(key, { cur: d });
  } catch { /* 読めないものは捨てる */ }
  store.set('draft', null);
}

function hhmm(at: number) { const d = new Date(at); return `${d.getHours()}:${String(d.getMinutes()).padStart(2, '0')}`; }

function saveDraft() {
  clearTimeout(draftTimer);
  draftTimer = window.setTimeout(() => {
    if (!dirty) return;
    const key = currentKey();
    const now = Date.now();
    const d: Draft = { name: doc?.name ?? '新しいテキスト.txt', path: doc?.path ?? null, encoding, text: text(), crlf, at: now };
    const old = readRecord(key);
    // 一つ前の世代は、1 分より前の書きかけにする（打つたびに入れ替わらないように）
    let prev = old?.prev;
    if (old?.cur && old.cur.text !== d.text && (!prev || now - (old.cur.at ?? 0) > 60_000)) prev = old.cur;
    try {
      writeRecord(key, { cur: d, prev });
      $('draft-state').textContent = `書きかけを残しました ${hhmm(now)}`;
    } catch {
      $('draft-state').textContent = '書きかけを残せませんでした（保存してください）';
    }
  }, 1500);
}

function applyDraft(d: Draft) {
  encoding = d.encoding; encodingLabel = d.encoding === 'cp932' ? 'Shift_JIS' : d.encoding === 'utf-16' ? 'UTF-16' : 'UTF-8';
  crlf = !!d.crlf;
  resetDoc(view, d.text, fontPx);
  editRev++;
  setDirty(true); updateTitle(); refreshPageStarts(); convert();
  $('draft-state').textContent = '書きかけから戻しました（押すと、ほかの書きかけ）';
}

function when(at?: number): string {
  if (!at) return '';
  const d = new Date(at);
  return `（${d.getMonth() + 1}月${d.getDate()}日 ${hhmm(at)} の状態）`;
}

/** 書きかけを原稿に戻す。別の原稿のものなら、その原稿を開いてから */
async function restoreDraft(d: Draft) {
  const here = draftKey(d.path, d.name) === currentKey();
  if (!here) {
    if (!(await confirmDiscard())) return;
    if (d.path && platform.openTextAt) {
      const f = await platform.openTextAt(d.path);
      if (f) await loadText(f); else doc = { name: d.name, bytes: new Uint8Array() };
    } else {
      doc = d.path ? null : { name: d.name, bytes: new Uint8Array() };
    }
  }
  applyDraft(d);
  setStatus(`書きかけを戻しました${when(d.at)}。保存するまでファイルは変わりません`);
}

/** メニュー「書きかけから戻す…」：残っている書きかけ（各原稿の最新と一つ前）から選ぶ */
async function chooseDraft() {
  const rows: { label: string; d: Draft; key: string }[] = [];
  for (const key of draftIndex().slice().reverse()) {
    const r = readRecord(key);
    if (!r) continue;
    rows.push({ label: `${r.cur.name}${when(r.cur.at)}`, d: r.cur, key });
    if (r.prev) rows.push({ label: `${r.prev.name}　一つ前${when(r.prev.at)}`, d: r.prev, key });
  }
  if (!rows.length) { await message('書きかけはありません', '保存していない書きかけは残っていません。'); return; }
  const pick = await choose('書きかけから戻す', rows.map((r) => r.label), '保存していない書きかけを、原稿ごとに最新と一つ前の二つまで残しています。');
  const row = rows.find((r) => r.label === pick);
  if (row) await restoreDraft(row.d);
}

async function restore() {
  migrateDraft();
  if (platform.kind === 'desktop') {
    const given: string | null = await (window as any).__TAURI__.core.invoke('initial_file');
    // 保存しないまま終わった（落ちた）書きかけがあれば、そのテキストを開いて戻すか尋ねる
    const keys = draftIndex();
    const newest = keys.length ? readRecord(keys[keys.length - 1]) : null;
    const last = given ?? newest?.cur.path ?? store.get('lastFile');
    if (last && platform.openTextAt) {
      const f = await platform.openTextAt(last);
      if (f) await loadText(f);
    }
    const r = readRecord(currentKey()) ?? (!given && newest && !newest.cur.path ? newest : null);
    if (!r) return;
    const d = r.cur;
    if (d.text === text()) { clearDraft(draftKey(d.path, d.name)); return; }
    const i = await message('保存していない変更があります',
      `前回、「${d.name}」を保存しないまま終わりました${when(d.at)}。その変更を戻しますか？\n戻したあと、保存するまでファイルは変わりません。` +
      '（あとで、メニューの「書きかけから戻す…」からも戻せます）',
      ['捨てる', 'あとで', '戻す']);
    if (i === 2) {
      if (!d.path) doc = { name: d.name, bytes: new Uint8Array() };
      applyDraft(d);
    } else if (i === 0) {
      clearDraft(draftKey(d.path, d.name));
    }
    return;
  }
  const keys = draftIndex();
  const r = keys.length ? readRecord(keys[keys.length - 1]) : null;
  if (!r) return;
  const d = r.cur;
  const i = await message('書きかけのテキストがあります', `「${d.name}」の書きかけを開きますか？${when(d.at)}` +
    (keys.length > 1 ? `\nほかに ${keys.length - 1} 件あります（「書きかけから戻す…」で選べます）。` : ''), ['捨てる', '開く']);
  if (i === 1) {
    doc = { name: d.name, bytes: new Uint8Array() };
    applyDraft(d);
  } else if (i === 0) {
    clearDraft(draftKey(d.path, d.name));
  }
}

async function main() {
  await init({ module_or_path: 'egword_wasm_bg.wasm' });
  conv = new core.Converter();
  document.body.dataset.platform = platform.kind;
  preview = new Preview($<HTMLIFrameElement>('preview'));
  preview.onNavigate = () => {
    $('pv-name').textContent = preview.pages.length ? `${preview.name}（${preview.index + 1}／${preview.pages.length}）` : 'プレビュー';
    $<HTMLButtonElement>('pv-next').disabled = preview.index + 1 >= preview.pages.length;
    $<HTMLButtonElement>('pv-prev').disabled = preview.index <= 0;
  };
  preview.setBook(null);
  const mod = 'Mod';
  view = createEditor($('editor'), {
    onChange() {
      editRev++;
      setDirty(true);
      saveDraft();
      // 頁の区切りは、カーソルの動きで取り消されないよう、別のタイマーで作り直す
      clearTimeout(pageTimer);
      pageTimer = window.setTimeout(() => { refreshPageStarts(); if (showOutline) refreshOutline(); updatePosition(); }, 300);
      if (autoPreview) scheduleConvert();
    },
    onCursor(composing) {
      // 日本語入力の変換中は、プレビューを動かさない（確定したあとで合わせる）
      if (composing) return;
      clearTimeout(posTimer);
      posTimer = window.setTimeout(updatePosition, 150);
    },
  }, [
    // ⌘G・⇧⌘G：探す欄が開いていなければ、次・前の問題へ（探す欄が開いていれば、次・前の一致）
    { key: `${mod}-g`, run: (v: EditorView) => (searchPanelOpen(v.state) ? false : (runCommand('view.nextProblem', 'key'), true)) },
    { key: `Shift-${mod}-g`, run: (v: EditorView) => (searchPanelOpen(v.state) ? false : (runCommand('view.prevProblem', 'key'), true)) },
  ]);
  resetDoc(view, '', fontPx);
  buildPalette();
  wire();
  $('draft-state').addEventListener('click', () => { chooseDraft(); });
  $('draft-state').title = '書きかけから戻す…';
  installFileDrop((files, folder) => { openDropped(files, folder).catch((e) => message('開けませんでした', String(e))); });
  applyAppearance(appearance);
  preview.zoom = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, appearance.zoom));
  showZoom();
  setViewMode(viewMode);
  preview.onSource = gotoSource;
  setSidebar(showOutline);
  updateTitle();
  updateSettingsBar();
  renderProblems();
  showTab('edit');
  $('version').textContent = `egword2EPUB ${core.version()}（${platform.kind === 'desktop' ? 'アプリ' : 'ブラウザ'}版）`;
  setStatus('テキストを開くか、ここに書き始めてください。注記は左の一覧から入れられます。');
  await restore();
  // デスクトップ版：窓を閉じる前に確かめる
  if (platform.kind === 'desktop') {
    const ev = (window as any).__TAURI__.event;
    ev.listen('close-requested', async () => {
      if (await confirmDiscard()) (window as any).__TAURI__.core.invoke('quit_app');
    });
    ev.listen('menu', (e: { payload: string }) => runCommand(e.payload, 'menu'));
    // Finder で開いた・アイコンに落とした・もう一度起動したときのファイルを、この窓で開く
    const takeOpened = async () => {
      const paths: string[] = await (window as any).__TAURI__.core.invoke('take_opened');
      const p = paths.filter(isOpenable).pop() ?? paths.pop();
      if (p) await openPath(p);
    };
    ev.listen('open-file', () => { takeOpened().catch((e) => message('開けませんでした', String(e))); });
    takeOpened().catch(() => {});
  }
}

main().catch((e) => {
  document.body.innerHTML = `<p style="padding:2em;font:14px system-ui">起動できませんでした：${String(e)}</p>`;
});
