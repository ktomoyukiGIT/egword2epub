// 書き出した EPUB の XHTML と CSS をそのまま Chrome で開き、行の折り返しとルビなどの位置を実測する。
//   node tools/quality/typography.cjs 見本フォルダ/structure-vertical.epub 見本フォルダ/structure-horizontal.epub 出力フォルダ
// CSS の値だけでなく、文字の矩形で確かめる。測るのは自作の見本だけ。
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { execFileSync } = require('node:child_process');
const assert = require('node:assert/strict');
const { chromium } = require('playwright-core');

// 禁則を見る段落（ルビの読みを除いた本文）。一字も変わっていないことも、これで確かめる
const LINES = ['あいう「えおかきくけこ」末。', 'あいうえ、おかきくけこ。', 'あいう……えおかきくけこ。',
  'あいう――えおかきくけこ。', 'あいう漢、えおかきくけこ。'];
const MIXED = '葛\u{E0100}城と𠮟る、𠮟と12、葛\u{E0100}、……と――。';

// ページの中で動かす測定
function measure({ size, width }) {
  document.body.style.fontSize = size + 'px';
  const vertical = getComputedStyle(document.documentElement).writingMode === 'vertical-rl';
  const center = r => ({ x: r.x + r.width / 2, y: r.y + r.height / 2, width: r.width, height: r.height });
  const base = node => {
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT), found = [];
    while (walker.nextNode()) if (!walker.currentNode.parentElement.closest('rt')) found.push(walker.currentNode);
    return found;
  };
  const text = node => base(node).map(n => n.data).join('');
  const rect = node => { const r = document.createRange(); r.selectNodeContents(node); return center(r.getBoundingClientRect()); };
  const all = [...document.querySelectorAll('p')];
  const rows = all.filter(p => text(p).startsWith('あいう')).map(p => {
    Object.assign(p.style, { inlineSize: width + 'em', textIndent: '0' });
    const lines = [];
    for (const node of base(p)) {
      let offset = 0;
      for (const char of node.data) {
        const range = document.createRange();
        range.setStart(node, offset); offset += char.length; range.setEnd(node, offset);
        const c = center(range.getBoundingClientRect()), at = vertical ? c.x : c.y, last = lines.at(-1);
        if (last && Math.abs(last.at - at) < 3) last.text += char; else lines.push({ at, text: char });
      }
    }
    return { plain: text(p), lines: lines.map(l => l.text) };
  });
  const find = start => all.find(p => text(p).startsWith(start));
  const rubies = start => [...find(start).querySelectorAll('ruby')].map(e => ({
    reading: e.querySelector(':scope > rt').textContent, base: text(e), baseRect: rect(base(e)[0]),
    readingRect: center(e.querySelector(':scope > rt').getBoundingClientRect()) }));
  const mixed = find('葛'), warichu = document.querySelector('.warichu');
  const combine = e => ({ ...center(e.getBoundingClientRect()), em: parseFloat(getComputedStyle(e).fontSize),
    combine: getComputedStyle(e).textCombineUpright });
  const note = document.querySelector('a.gn');
  return {
    vertical, lineBreak: getComputedStyle(find('あいう')).lineBreak, rows,
    left: rubies('青空だけ'), both: rubies('青空の両側'), reverse: rubies('青空の逆順'), marks: rubies('字と字'),
    mixed: { plain: text(mixed), rubies: rubies('葛'), tcy: combine(mixed.querySelector('.tcy')),
      emphasis: [...document.querySelectorAll('.bouten')].map(e => ({ text: e.textContent,
        style: getComputedStyle(e).textEmphasisStyle, position: getComputedStyle(e).textEmphasisPosition,
        left: e.classList.contains('left') })) },
    warichu: { text: text(find('割り')), em: size, parts: [...warichu.children].map(rect),
      before: rect(base(find('割り'))[0]) },
    note: { text: note.textContent, tcy: combine(note.querySelector('.tcy')), mark: rect(note.firstChild),
      before: rect(note.previousSibling) },
  };
}

// ルビの読みが、親文字の決まった側（over：縦書きの右・横書きの上）にあるか
function side(ruby, vertical, expected, where) {
  const d = vertical ? ruby.readingRect.x - ruby.baseRect.x : ruby.baseRect.y - ruby.readingRect.y;
  assert.ok(expected === 'over' ? d > 1 : d < -1, `${where}：「${ruby.reading}」が ${expected} の側にない（${d.toFixed(1)}px）`);
}

function check(m, where) {
  assert.equal(m.lineBreak, 'strict', where);
  assert.deepEqual(m.rows.map(r => r.plain), LINES, where);
  for (const row of m.rows) {
    const shown = `${where}：${row.lines.join('／')}`;
    assert.ok(row.lines.length > 1, shown);
    for (const line of row.lines) {
      assert.ok(!/^[、。」）]/u.test(line), '行頭の禁則 ' + shown);
      assert.ok(!/[「（]$/u.test(line), '行末の禁則 ' + shown);
    }
    for (const pair of ['……', '――']) if (row.plain.includes(pair))
      assert.ok(row.lines.some(l => l.includes(pair)), '分断 ' + shown);
  }
  // ルビ：左だけ、両側（どちらの順に書いても）、「ママ」の注記
  const pick = (list, reading) => { const r = list.find(x => x.reading === reading); assert.ok(r, `${where}：${reading} がない`); return r; };
  side(pick(m.left, 'sky'), m.vertical, 'under', where);
  for (const list of [m.both, m.reverse]) {
    assert.equal(list.length, 2, where);
    side(pick(list, 'sky'), m.vertical, 'under', where);
    side(pick(list, 'あおぞら'), m.vertical, 'over', where);
  }
  assert.equal(m.marks.length, 2, where);
  side(m.marks[0], m.vertical, 'over', where);
  side(m.marks[1], m.vertical, 'under', where);
  // 異体字・拡張漢字・縦中横・圏点
  assert.equal(m.mixed.plain, MIXED, where);
  assert.deepEqual(m.mixed.rubies.map(r => [r.base, r.reading]), [['葛\u{E0100}城', 'かつらぎ'], ['𠮟', 'しか']], where);
  assert.equal(m.mixed.tcy.combine, 'all', where);
  if (m.vertical) for (const t of [m.mixed.tcy, m.note.tcy]) assert.ok(t.height <= t.em + 1, `${where}：縦中横が一字分に収まらない`);
  assert.equal(m.mixed.emphasis.length, 3, where);
  for (const e of m.mixed.emphasis) {
    assert.ok(e.style.includes('sesame'), where);
    // 左の傍点は、縦書きで left、横書きで under。値の書き方はブラウザで違うので、その語があるかだけを見る
    assert.equal(e.position.includes(m.vertical ? 'left' : 'under'), e.left, `${where}：傍点の側 ${e.text} ${e.position}`);
  }
  // 割注：二行が、行の幅の中で右→左（横書きでは上→下）に並び、頭がそろう
  const [a, b] = m.warichu.parts;
  assert.equal(m.warichu.text, '割り右の行左の行注のある段落。', where);
  assert.equal(m.warichu.parts.length, 2, where);
  assert.ok(m.vertical ? a.x - b.x > 1 && Math.abs(a.y - b.y) < 1 : b.y - a.y > 1 && Math.abs(a.x - b.x) < 1, `${where}：割注の並び`);
  const middle = m.vertical ? (a.x + b.x) / 2 - m.warichu.before.x : (a.y + b.y) / 2 - m.warichu.before.y;
  assert.ok(Math.abs(middle) < m.warichu.em * 0.5, `${where}：割注が行の中央から ${middle.toFixed(1)}px ずれている`);
  // 注番号：記号と番号が同じ行にあり、本文の字の続きに置かれる
  assert.equal(m.note.text, '※1', where);
  const across = m.vertical ? m.note.mark.x - m.note.tcy.x : m.note.mark.y - m.note.tcy.y;
  assert.ok(Math.abs(across) < m.note.tcy.em, `${where}：注番号が記号と離れている`);
}

(async () => {
  const [verticalBook, horizontalBook, output] = process.argv.slice(2).map(p => path.resolve(p));
  if (!output) throw new Error('縦書きの EPUB、横書きの EPUB、出力フォルダを指定してください');
  fs.mkdirSync(output, { recursive: true });
  const out = fs.mkdtempSync(path.join(output, 'run-'));
  const executablePath = process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
  const browser = await chromium.launch({ executablePath, headless: true, args: ['--disable-gpu'] });
  const results = [], failures = [];
  try {
    await Promise.all([['vertical', verticalBook], ['horizontal', horizontalBook]].map(async ([mode, book]) => {
      const folder = path.join(out, mode);
      // 展開先からはみ出す名前は、zipfile の extractall が取り除く
      execFileSync('python3', ['-m', 'zipfile', '-e', book, folder], { timeout: 10000 });
      const oebps = path.join(folder, 'OEBPS');
      const file = fs.readdirSync(oebps).find(f => /^p\d+\.xhtml$/.test(f)
        && fs.readFileSync(path.join(oebps, f), 'utf8').includes('class="warichu"'));
      assert.ok(file, '測る頁がない');
      const page = await browser.newPage();
      await page.route(/^https?:/, route => route.abort());
      await page.goto(pathToFileURL(path.join(oebps, file)).href);
      for (const viewport of [{ width: 600, height: 800 }, { width: 1200, height: 900 }]) {
        await page.setViewportSize(viewport);
        for (const size of [16, 24, 32]) for (const width of [4, 5, 8]) {
          const where = `${mode} ${viewport.width}px ${size}px ${width}字`;
          const m = await page.evaluate(measure, { size, width });
          results.push({ where, ...m });
          try {
            assert.equal(m.vertical, mode === 'vertical');
            check(m, where);
          } catch (error) { failures.push({ where, message: error.message }); }
        }
      }
    }));
  } finally {
    fs.writeFileSync(path.join(out, 'geometry.json'), JSON.stringify({ browser: browser.version(), failures, results }, null, 2));
    await browser.close();
  }
  for (const f of failures) console.error(f.message);
  console.log(`組版の測定：${results.length} 配置、不合格 ${failures.length}。結果：${path.join(out, 'geometry.json')}`);
  if (failures.length || results.length !== 36) process.exitCode = 1;
})().catch(error => { console.error(error); process.exitCode = 1; });
