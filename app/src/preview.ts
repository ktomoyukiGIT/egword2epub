// 縦書きのプレビュー：変換した XHTML を、CSS と画像を差し込んで iframe に出す（ファイルには書かない）

export interface PreviewBook {
  files: { name: string; kind: string; xhtml: string }[];
  css: string;
}

const MIME: Record<string, string> = { jpg: 'image/jpeg', jpeg: 'image/jpeg', png: 'image/png', gif: 'image/gif', webp: 'image/webp', svg: 'image/svg+xml' };

export class Preview {
  private book: PreviewBook | null = null;
  private urls = new Map<string, string>();        // 画像の名前 → blob の URL
  private current = '';
  private shown = '';                              // いま iframe に入れてある文書（同じなら入れ直さない）
  private pendingFraction: number | null = null;   // 描き直しのあとに動かす位置（0.0〜1.0）
  /** 原稿のカーソルの行の見える文字（先頭・末尾）。これを含む段落を探して合わせる */
  private needles: string[] = [];
  /** カーソルの所の見える文字 [後ろ, 前]。段落の中でカーソルの所を探して合わせる */
  private at: string[] = [];
  /** 最後に合わせた段落（同じ段落で、見えていれば動かさない） */
  private followed: Element | null = null;
  index = 0;
  onNavigate: () => void = () => {};
  /** プレビューの文字を押したとき：その文字のある出力ファイルと、押した所から後ろの数文字 */
  onSource: ((file: string, needle: string) => void) | null = null;
  /** 本全体を一つの文書に続けて出す（通し読み） */
  continuous = false;
  /** 表示の倍率（%） */
  zoom = 100;

  constructor(private frame: HTMLIFrameElement) {}

  /** 画像を差し替える（フォルダを選び直したとき） */
  setImages(images: Map<string, Uint8Array>) {
    for (const u of this.urls.values()) URL.revokeObjectURL(u);
    this.urls.clear();
    for (const [name, bytes] of images) {
      const ext = name.split('.').pop()!.toLowerCase();
      this.urls.set(name, URL.createObjectURL(new Blob([bytes], { type: MIME[ext] || 'application/octet-stream' })));
    }
  }

  /** 画像の blob の URL（縮小画像を並べて選ぶときにも使う） */
  imageUrl(name: string): string | undefined { return this.urls.get(name); }

  get pages(): string[] { return this.book ? this.book.files.map((f) => f.name) : []; }
  get name(): string { return this.pages[this.index] ?? ''; }

  setBook(book: PreviewBook | null) {
    this.book = book;
    if (!book) { this.index = 0; this.showMessage('テキストを開くと、ここに縦書きのプレビューが出ます。'); return; }
    this.index = Math.min(this.index, book.files.length - 1);
    this.render(true);
  }

  show(name: string, anchor = '', fraction?: number, needles: string[] = [], at: string[] = []) {
    const i = this.pages.indexOf(name);
    if (i < 0) return;
    this.needles = needles;
    this.at = at;
    if (this.continuous) {
      this.index = i;
      this.pendingFraction = fraction !== undefined ? fraction : null;
      if (!this.current) { this.render(false, anchor || this.sectionId(name)); return; }
      if (anchor) this.scrollTo(anchor);
      else if (fraction !== undefined) this.scrollToFraction(fraction);
      else this.scrollTo(this.sectionId(name));
      return;
    }
    const same = i === this.index && this.current === name;
    this.index = i;
    // 位置が付いていれば、読み込みが終わってからもそこへ動く。注への移動など、位置なしのときは残さない
    this.pendingFraction = fraction !== undefined ? fraction : null;
    if (!same) this.render(false, anchor);
    else if (anchor) this.scrollTo(anchor);
    else if (fraction !== undefined) this.scrollToFraction(fraction);
  }

  /** 頁の中での位置（0.0〜1.0）へ動く。段落の数で割り、近い段落を中央に出す。
      描き直しの途中なら、読み込みが終わったときに、もう一度同じ位置へ動く */
  scrollToFraction(frac: number) {
    this.pendingFraction = frac;
    this.applyFraction(frac);
  }

  /** いま出ている文書の中で、原稿のカーソルに当たる段落へ動く。読み込み直後の文書にも使える。
      カーソルの行の文字を含む段落を探し（同じ文字が何か所にもあれば、位置の割合に近いもの）、
      見つからなければ、段落の数を割合で割って近い段落にする */
  private applyFraction(frac: number) {
    const doc = this.frame.contentDocument;
    if (!doc || !doc.body) return;
    const root: ParentNode = this.continuous ? (doc.getElementById(this.sectionId(this.name)) ?? doc) : doc;
    const els = Array.from(root.querySelectorAll<HTMLElement>('p, h1, h2, h3, h4, h5, h6, li, th, td, div.notes-title, figure, div.sep'))
      .filter((e) => !e.querySelector('p, li, td'));   // 中に段落を持つ箱は除き、いちばん内側で合わせる
    if (!els.length) return;
    let target: HTMLElement | null = null;
    for (const nd of this.needles) {
      let best = Infinity;
      els.forEach((e, i) => {
        if (!visibleText(e).includes(nd)) return;
        const d = Math.abs((i + 0.5) / els.length - frac);
        if (d < best) { best = d; target = e; }
      });
      if (target) break;
    }
    target ??= els[Math.min(els.length - 1, Math.max(0, Math.floor(frac * els.length)))];
    const t = target as HTMLElement;
    // 段落の中の、カーソルの所の文字。長い段落でも、そこが見えるように合わせる
    const spot = caretRect(doc, t, this.at);
    const changed = t !== this.followed;
    if (!changed && (spot ? rectInView(spot, this.frame) : inView(t, this.frame))) return;
    this.followed = t;
    if (spot) {
      const se = doc.scrollingElement;
      se?.scrollBy({ left: spot.left + spot.width / 2 - this.frame.clientWidth / 2, top: spot.top + spot.height / 2 - this.frame.clientHeight / 2, behavior: 'instant' as ScrollBehavior });
    } else {
      // 段落が窓より大きければ、段落の頭を出す
      const r = t.getBoundingClientRect();
      const big = r.width > this.frame.clientWidth || r.height > this.frame.clientHeight;
      t.scrollIntoView(big ? { block: 'start', inline: 'start' } : { block: 'center', inline: 'center' });
    }
    if (changed) flash(doc, t);
  }

  step(d: number) {
    const i = this.index + d;
    if (this.continuous) { if (i >= 0 && i < this.pages.length) { this.index = i; this.scrollTo(this.sectionId(this.pages[i])); this.onNavigate(); } return; }
    if (i >= 0 && i < this.pages.length) { this.index = i; this.pendingFraction = null; this.render(false); }
  }

  showMessage(text: string) {
    this.current = '';
    this.shown = '';
    this.frame.srcdoc = `<html><body style="font:13px system-ui,sans-serif;color:#888;display:flex;align-items:center;
      justify-content:center;height:90vh;margin:0;text-align:center;padding:0 2em">${text}</body></html>`;
  }

  private sectionId(file: string) { return 'file-' + file.replace(/[^A-Za-z0-9_-]/g, '_'); }

  /** 本全体を一つの文書にする（通し読み）。頁の中のリンクは、同じ文書の中を指すように直す */
  private combined(): string {
    const files = this.book!.files.filter((f) => f.kind !== 'nav');
    const first = files.find((f) => f.kind === 'text') ?? files[0];
    const bodies = files.map((f) => {
      const m = /<body[^>]*>([\s\S]*)<\/body>/.exec(f.xhtml);
      let b = m ? m[1] : '';
      b = b.replace(/href="([^"#:]+\.xhtml)#([^"]+)"/g, 'href="#$2"').replace(/href="([^"#:]+\.xhtml)"/g, (_m, n) => `href="#${this.sectionId(n)}"`);
      return `<div class="rd-file" id="${this.sectionId(f.name)}" data-file="${f.name}">${b}</div>`;
    });
    return first.xhtml.replace(/<body([^>]*)>[\s\S]*<\/body>/, (_m, attrs) => `<body${attrs}>${bodies.join('\n<hr class="rd-sep"/>\n')}</body>`);
  }

  private html(x: string): string {
    const css = this.book!.css;
    let h = x.replace(/<\?xml[^>]*\?>\s*/, '').replace(/<!DOCTYPE[^>]*>\s*/, '<!DOCTYPE html>\n');
    const extra = `body{margin:1.5em 1em;}${this.zoom !== 100 ? `html{zoom:${this.zoom / 100};}` : ''}` +
      (this.continuous ? 'hr.rd-sep{border:0;border-inline-start:1px dashed #bbb;margin:0 2em;block-size:auto;inline-size:auto;}' +
        '.rd-file svg,.rd-file img{max-block-size:85vh;max-inline-size:85vw;}' : '');
    h = h.replace(/<link rel="stylesheet"[^>]*href="style\.css"[^>]*\/>/, `<style>${css}\n/* プレビュー */ ${extra}</style>`);
    h = h.replace(/((?:src|xlink:href)=")images\/([^"]+)"/g, (_m, attr, name) => {
      let n = name.replace(/&amp;/g, '&');
      try { n = decodeURIComponent(n); } catch { /* 符号でない % はそのまま */ }
      const u = this.urls.get(n);
      return u ? `${attr}${u}"` : `${attr}data:,"`;
    });
    return h;
  }

  /** keepScroll：同じ頁の作り直しなら、読んでいた位置を保つ */
  private render(keepScroll: boolean, anchor = '') {
    if (!this.book) return;
    const f = this.continuous ? { name: '*all*', xhtml: this.combined(), kind: 'all' } : this.book.files[this.index];
    if (!f) return;
    const src = this.html(f.xhtml);
    // 変換し直しても、いま出ている頁が変わっていなければ、読み込み直さない（ちらつきと手間を省く）
    if (keepScroll && f.name === this.current && src === this.shown && this.frame.contentDocument?.body) {
      if (this.pendingFraction !== null) { const fr = this.pendingFraction; this.pendingFraction = null; this.applyFraction(fr); }
      this.onNavigate();
      return;
    }
    this.shown = src;
    let pos: [number, number] | null = null;
    if (keepScroll && f.name === this.current) {
      try { const w = this.frame.contentWindow!; pos = [w.scrollX, w.scrollY]; } catch { pos = null; }
    }
    this.current = f.name;
    this.followed = null;
    this.frame.onload = () => {
      const doc = this.frame.contentDocument;
      if (!doc) return;
      if (this.pendingFraction !== null) {
        const f = this.pendingFraction;
        this.pendingFraction = null;
        this.applyFraction(f);
      }
      else if (pos) this.frame.contentWindow!.scrollTo(pos[0], pos[1]);
      else if (anchor) this.scrollTo(anchor);
      // 頁の中のリンク：注なら小窓に出し、ほかの頁ならプレビューの中で移り、外のリンクはブラウザで開く。
      // リンクでない文字を押したら、原稿のその場所へ移る
      doc.addEventListener('click', (e) => {
        const target = e.target as Element;
        if (target.closest?.('.pv-pop')) return;
        this.closePopup();
        const a = target.closest?.('a');
        if (!a) { this.sourceClick(e as MouseEvent); return; }
        const href = a.getAttribute('href') || '';
        e.preventDefault();
        if (/^(https?:|mailto:)/.test(href)) { window.dispatchEvent(new CustomEvent('egword-open-external', { detail: href })); return; }
        const [file, frag] = href.split('#');
        if (frag && !a.classList.contains('back') && this.popupNote(a, file || this.current, frag)) return;
        if (this.continuous || !file || file === this.current) { if (frag) this.scrollTo(frag); return; }
        this.show(file, frag || '');
        this.onNavigate();
      });
      doc.addEventListener('keydown', (e) => { if (e.key === 'Escape') this.closePopup(); });
      // 通し読み：いま見えているファイルを、頁の番号に出す
      if (this.continuous) {
        let t: number | undefined;
        this.frame.contentWindow!.addEventListener('scroll', () => {
          clearTimeout(t);
          t = window.setTimeout(() => {
            const w = this.frame.contentWindow!;
            const cx = w.innerWidth / 2, cy = w.innerHeight / 2;
            for (const el of Array.from(doc.querySelectorAll<HTMLElement>('.rd-file'))) {
              const r = el.getBoundingClientRect();
              if (r.left <= cx && r.right >= cx && r.top <= cy && r.bottom >= cy) {
                const i = this.pages.indexOf(el.dataset.file!);
                if (i >= 0 && i !== this.index) { this.index = i; this.onNavigate(); }
                break;
              }
            }
          }, 120);
        });
      }
    };
    this.frame.srcdoc = src;
    this.onNavigate();
  }

  /** 押した所の文字（後ろへ数文字。ルビの読みは除く）を、原稿の場所探しに渡す */
  private sourceClick(e: MouseEvent) {
    if (!this.onSource) return;
    const doc = this.frame.contentDocument!;
    if (!doc.getSelection()?.isCollapsed) return;   // 文字を選んでいるときは動かない
    let node: Node | null = null, offset = 0;
    const d = doc as any;
    if (d.caretRangeFromPoint) {
      const r = d.caretRangeFromPoint(e.clientX, e.clientY);
      if (r) { node = r.startContainer; offset = r.startOffset; }
    } else if (d.caretPositionFromPoint) {
      const p = d.caretPositionFromPoint(e.clientX, e.clientY);
      if (p) { node = p.offsetNode; offset = p.offset; }
    }
    if (!node || node.nodeType !== Node.TEXT_NODE) return;
    const skip = (n: Node) => !!(n.parentElement?.closest('rt, rp'));
    if (skip(node)) {
      // ルビの読みを押したときは、その親文字から
      const ruby = node.parentElement!.closest('ruby');
      const t = ruby ? doc.createTreeWalker(ruby, NodeFilter.SHOW_TEXT).nextNode() : null;
      if (!t) return;
      node = t; offset = 0;
    }
    const walker = doc.createTreeWalker(doc.body, NodeFilter.SHOW_TEXT);
    walker.currentNode = node;
    let needle = (node.textContent || '').slice(offset);
    let n: Node | null;
    while (needle.replace(/\s/g, '').length < 8 && (n = walker.nextNode())) { if (!skip(n)) needle += n.textContent || ''; }
    needle = needle.replace(/\s/g, '').slice(0, 12);
    if (!needle) return;
    let file = this.current;
    if (this.continuous) file = node.parentElement?.closest('[data-file]')?.getAttribute('data-file') ?? '';
    if (file) this.onSource(file, needle);
  }

  /** 注の番号を押したら、注の中身を小窓に出す。注でなければ false */
  private popupNote(a: Element, file: string, frag: string): boolean {
    if (!this.book) return false;
    const src = this.book.files.find((f) => f.name === file);
    if (!src || !src.xhtml.includes(`id="${frag}"`)) return false;
    const parsed = new DOMParser().parseFromString(this.html(src.xhtml), 'text/html');
    const note = parsed.getElementById(frag);
    if (!note || !note.matches('.note, aside')) return false;
    const doc = this.frame.contentDocument!;
    const body = doc.importNode(note, true) as HTMLElement;
    body.removeAttribute('id');
    body.querySelectorAll('[id]').forEach((x) => x.removeAttribute('id'));
    body.querySelectorAll('a.back').forEach((x) => x.replaceWith(doc.createTextNode(x.textContent || '')));
    const pop = doc.createElement('div');
    pop.className = 'pv-pop';
    pop.setAttribute('role', 'dialog');
    pop.setAttribute('style', 'position:fixed;left:8px;right:8px;bottom:8px;max-height:45vh;overflow:auto;z-index:99;' +
      'writing-mode:horizontal-tb;background:#fffdf6;color:#222;border:1px solid #c9c2b0;border-radius:8px;' +
      'box-shadow:0 4px 18px rgb(0 0 0/.22);padding:10px 14px 8px 2.6em;font-size:.92em;line-height:1.7;text-align:start;');
    const bar = doc.createElement('div');
    bar.setAttribute('style', 'display:flex;gap:8px;justify-content:flex-end;margin-top:6px;font:12px system-ui,sans-serif;');
    const btn = (label: string, f: () => void) => {
      const b = doc.createElement('button');
      b.textContent = label;
      b.setAttribute('style', 'font:inherit;padding:2px 10px;border:1px solid #bbb;border-radius:5px;background:#fff;cursor:pointer;');
      b.addEventListener('click', (e) => { e.preventDefault(); f(); });
      bar.appendChild(b);
    };
    btn('注の頁へ', () => {
      this.closePopup();
      if (this.continuous || file === this.current) this.scrollTo(frag);
      else { this.show(file, frag); this.onNavigate(); }
    });
    btn('閉じる', () => this.closePopup());
    pop.append(body, bar);
    doc.body.appendChild(pop);
    (bar.lastChild as HTMLElement).focus({ preventScroll: true });
    return true;
  }

  closePopup() {
    this.frame.contentDocument?.querySelectorAll('.pv-pop').forEach((p) => p.remove());
  }

  /** 倍率を変えて描き直す（位置は保つ） */
  setZoom(z: number) {
    if (this.zoom === z) return;
    this.zoom = z;
    if (this.book) this.render(true);
  }

  private scrollTo(id: string) {
    this.pendingFraction = null;
    const doc = this.frame.contentDocument;
    const t = doc?.getElementById(id);
    if (t) t.scrollIntoView({ block: 'center', inline: 'center' });
  }

  /** いまの頁を、単独の HTML として（ブラウザで開く用） */
  currentHtml(): string | null {
    if (!this.book) return null;
    if (this.continuous) return this.html(this.combined());
    const f = this.book.files[this.index];
    return f ? this.html(f.xhtml) : null;
  }
}

/** 段落の見える文字（ルビの読みと空白を除く）。原稿の見える文字と比べるためのもの */
function visibleText(e: Element): string {
  let out = '';
  const walk = (n: Node) => {
    if (n.nodeType === 3) { out += n.nodeValue ?? ''; return; }
    if (n.nodeType !== 1) return;
    const tag = (n as Element).localName;
    if (tag === 'rt' || tag === 'rp') return;
    n.childNodes.forEach(walk);
  };
  walk(e);
  return out.replace(/[\s\u3000]/g, '');
}

/** 段落の中で、カーソルの所の文字（at = [後ろの数文字, 前の数文字]）の矩形。見つからなければ null */
function caretRect(doc: Document, e: Element, at: string[]): DOMRect | null {
  const [after = '', before = ''] = at;
  if (!after && !before) return null;
  // 見える文字（ルビの読み・空白を除く）を、文字ごとに元のテキストノードと位置に結びつける
  const map: [Text, number][] = [];
  let s = '';
  const walk = (n: Node) => {
    if (n.nodeType === 3) {
      const v = n.nodeValue ?? '';
      let i = 0;
      for (const c of v) { if (!/[\s\u3000]/.test(c)) { s += c; for (let k = 0; k < c.length; k++) map.push([n as Text, i]); } i += c.length; }
      return;
    }
    if (n.nodeType !== 1) return;
    const tag = (n as Element).localName;
    if (tag === 'rt' || tag === 'rp') return;
    n.childNodes.forEach(walk);
  };
  walk(e);
  let k = -1;
  if (before && after) { const j = s.indexOf(before + after); if (j >= 0) k = j + before.length; }
  if (k < 0 && after) k = s.indexOf(after);
  if (k < 0 && before) { const j = s.indexOf(before); if (j >= 0) k = Math.min(j + before.length, s.length - 1); }
  if (k < 0 || !map.length) return null;
  const [node, off] = map[Math.min(k, map.length - 1)];
  const r = doc.createRange();
  r.setStart(node, off);
  r.setEnd(node, Math.min(off + 1, node.length));
  const rect = r.getBoundingClientRect();
  return rect.width || rect.height ? rect : null;
}

function rectInView(r: DOMRect, frame: HTMLIFrameElement): boolean {
  return r.right > 0 && r.left < frame.clientWidth && r.bottom > 0 && r.top < frame.clientHeight;
}

/** 段落が iframe の見えている所にあるか */
function inView(e: Element, frame: HTMLIFrameElement): boolean {
  const r = e.getBoundingClientRect();
  const w = frame.clientWidth, h = frame.clientHeight;
  return r.right > 0 && r.left < w && r.bottom > 0 && r.top < h;
}

/** 合わせた段落を、少しのあいだ薄く色づける */
function flash(doc: Document, e: Element) {
  if (!doc.getElementById('pv-follow-style')) {
    const st = doc.createElement('style');
    st.id = 'pv-follow-style';
    st.textContent = '.pv-follow{background-color:rgba(244,195,65,.22);transition:background-color .6s;}';
    doc.head?.append(st);
  }
  doc.querySelectorAll('.pv-follow').forEach((x) => x.classList.remove('pv-follow'));
  e.classList.add('pv-follow');
  setTimeout(() => e.classList.remove('pv-follow'), 1200);
}
