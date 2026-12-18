// 目次の横欄：章・見出しの一覧を並べ、カーソルのある所を目立たせる
export type OutlineItem = [level: number, title: string, line: number];

const EMPTY = '章や見出しがまだありません。［＃章：題名］や見出しの注記を入れると、ここに並びます。';

/** 一覧を作り直す。押したら onPick に行の番号を渡す */
export function renderOutline(box: HTMLElement, items: OutlineItem[], onPick: (line: number) => void) {
  box.textContent = '';
  if (!items.length) {
    box.appendChild(Object.assign(document.createElement('p'), { className: 'empty', textContent: EMPTY }));
    return;
  }
  for (const [lv, title, line] of items) {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = `ol ol${lv}`;
    b.textContent = title;
    b.title = `${line} 行`;
    b.dataset.line = String(line);
    b.addEventListener('click', () => onPick(line));
    box.appendChild(b);
  }
}

/** line の行を含む章・見出しを目立たせる */
export function markOutline(box: HTMLElement, line: number) {
  let cur: HTMLElement | null = null;
  box.querySelectorAll<HTMLElement>('button.ol').forEach((b) => {
    b.classList.remove('on');
    if (parseInt(b.dataset.line!, 10) <= line) cur = b;
  });
  (cur as HTMLElement | null)?.classList.add('on');
}
