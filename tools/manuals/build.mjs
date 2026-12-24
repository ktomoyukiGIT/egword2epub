// Markdownと検証済み注記から、HTML・表示例・PDFを生成する。
import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import http from 'node:http';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const out = path.join(root, 'docs/manuals');
// 版の番号は core/Cargo.toml から
const VERSION = (await fs.readFile(path.join(root, 'core/Cargo.toml'), 'utf8')).match(/^version = "([^"]+)"/m)[1];
const pdfSelection = process.argv.find(arg=>arg.startsWith('--pdf='))?.slice(6).split(',');
const runtime = process.env.MANUAL_NODE_MODULES || path.join(os.homedir(), '.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules');
const req = createRequire(path.join(runtime, '__manuals__.cjs'));
const { marked } = req('marked');
const { chromium } = req('playwright');
const esc = (s) => String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const data = JSON.parse(await fs.readFile(path.join(out,'catalog.json'),'utf8'));
const ver = JSON.parse(await fs.readFile(path.join(out,'verification.json'),'utf8'));

const server = http.createServer(async (r,res) => {
  try {
    const target = path.resolve(root, '.' + decodeURIComponent(new URL(r.url,'http://localhost').pathname));
    if (!target.startsWith(root + path.sep)) throw Error('outside root');
    const stat = await fs.stat(target);
    const p = stat.isDirectory() ? path.join(target,'index.html') : target;
    const type = {'.html':'text/html; charset=utf-8','.xhtml':'application/xhtml+xml','.js':'text/javascript','.wasm':'application/wasm','.css':'text/css','.svg':'image/svg+xml','.png':'image/png','.json':'application/json'}[path.extname(p)] || 'application/octet-stream';
    const bytes=await fs.readFile(p);
    res.writeHead(200,{'Content-Type':type}); res.end(bytes);
  } catch { res.writeHead(404);res.end('Not found'); }
});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
const base = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless:true, executablePath:process.env.MANUAL_CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', args:['--no-sandbox','--disable-gpu']});
try {
  if (!process.argv.includes('--no-screenshots')) {
    if (!process.argv.includes('--tidy-only')) {
    const p = await browser.newPage({viewport:{width:440,height:300}, deviceScaleFactor:2});
    for (const c of (process.argv.includes('--ui-only') ? [] : data)) {
      const xhtml = await fs.readFile(path.join(root,'tmp/manuals/render',c.id,c.page),'utf8');
      // The application also parses generated XHTML as HTML. Keep all original content/CSS.
      await p.setContent(xhtml.replace('<head>',`<head><base href="${base}/tmp/manuals/render/${c.id}/">`));
      await p.addStyleTag({content:'html{width:100%;height:100%}body{margin:18px!important;font-size:17px!important;width:calc(100% - 36px);height:calc(100% - 36px);box-sizing:border-box}'});
      await p.evaluate(async()=>{await document.fonts.ready;await Promise.all(Array.from(document.images).map(i=>i.complete?Promise.resolve():new Promise(r=>{i.onload=r;i.onerror=r})));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
      await p.screenshot({path:path.join(out,'assets',`${c.id}.png`)});
    }
    await p.close();
    const ui = await browser.newPage({viewport:{width:1440,height:960},deviceScaleFactor:1});
    await ui.addInitScript(()=> { delete window.showOpenFilePicker; delete window.showSaveFilePicker; delete window.showDirectoryPicker; });
    await ui.goto(base+'/app/dist/');
    await ui.locator('#version').filter({hasText:VERSION}).waitFor();
    const choose = async (selector, files) => {
      const event = ui.waitForEvent('filechooser'); await ui.click(selector);
      await (await event).setFiles(files);
    };
    await choose('#btn-open', path.join(out,'samples/practice.txt'));
    await choose('#img-pick', path.join(out,'samples/garden.svg'));
    await choose('#cfg-pick', path.join(out,'samples/practice.toml'));
    await ui.click('#btn-check');
    await ui.locator('.cm-line').filter({hasText:'雨が上がり'}).click();
    await ui.locator('#problems-count').filter({hasText:'問題なし'}).waitFor();
    await ui.frameLocator('#preview').locator('a.gn').first().waitFor();
    await ui.screenshot({path:path.join(out,'assets/workspace.png')});
    await ui.click('#side-ol');
    await ui.screenshot({path:path.join(out,'assets/outline.png')});
    await ui.click('#side-pal');
    await ui.frameLocator('#preview').locator('a.gn').first().click();
    await ui.frameLocator('#preview').locator('.pv-pop').waitFor();
    await ui.screenshot({path:path.join(out,'assets/note-popup.png')});
    await ui.frameLocator('#preview').getByRole('button',{name:'閉じる',exact:true}).click();
    await ui.click('#pv-reader');
    await ui.locator('#reader:not([hidden])').waitFor();
    await ui.screenshot({path:path.join(out,'assets/reader.png')});
    await ui.click('#reader-close');
    await ui.keyboard.press('Meta+,');
    await ui.locator('dialog[open]').waitFor();
    await ui.screenshot({path:path.join(out,'assets/appearance.png')});
    await ui.keyboard.press('Escape');
    await ui.setViewportSize({width:390,height:844});
    await ui.click('#tabs [data-tab="preview"]');
    await ui.screenshot({path:path.join(out,'assets/mobile.png')});
    await ui.setViewportSize({width:1440,height:960});
    await ui.click('#cfg-edit');
    await ui.locator('dialog[open]').waitFor();
    await ui.screenshot({path:path.join(out,'assets/config.png')});
    await ui.keyboard.press('Escape');
    const bad = path.join(root,'tmp/manuals/ui-problems.txt');
    await fs.writeFile(bad,'［＃章：点検用］\n「閉じていない括弧。。\nにんにく《ガーリック》。\n［＃図（missing.png）入る］\n');
    await choose('#btn-open',bad);
    await ui.check('#pb-proof');
    await ui.click('#btn-check');
    await ui.locator('#problems-body tr').first().waitFor();
    await ui.locator('#problems-body tr').first().click();
    await ui.screenshot({path:path.join(out,'assets/problems.png')});
    await ui.close();
    }
    // New import-cleanup tools: photograph real dialogs and check apply/undo.
    const tidy = await browser.newPage({viewport:{width:1440,height:960},deviceScaleFactor:1});
    await tidy.addInitScript(()=> { delete window.showOpenFilePicker; delete window.showSaveFilePicker; delete window.showDirectoryPicker; });
    await tidy.goto(base+'/app/dist/');
    await tidy.locator('#version').filter({hasText:VERSION}).waitFor();
    const workChooser=tidy.waitForEvent('filechooser');
    await tidy.click('#btn-open');
    await (await workChooser).setFiles(path.join(out,'samples/practice.e2eproj'));
    await tidy.locator('#doc-name').filter({hasText:'practice.e2eproj'}).waitFor();
    if(!(await tidy.locator('#cfg-label').innerText()).includes('practice.toml')) throw Error('Workfile did not restore its embedded configuration');
    if(!(await tidy.locator('.cm-content').innerText()).includes('紫陽花')) throw Error('Workfile did not restore its body');
    const chooser=tidy.waitForEvent('filechooser');
    await tidy.click('#btn-open');
    await (await chooser).setFiles(path.join(out,'samples/tidy-before.txt'));
    await tidy.locator('.cm-content').filter({hasText:'意気消沈'}).waitFor();
    const editor=()=>tidy.locator('.cm-content').innerText();
    if(!(await editor()).includes('しとしと［＃「しとしと」に傍点］')) throw Error('Import did not normalize emphasis dots');
    const openTool=async(name)=>{
      // Refresh through the application's own command, so a preceding edit/undo's
      // completion message cannot remain in a photo of a different operation.
      await tidy.click('#btn-check');
      const status=await tidy.locator('#status-msg').innerText();
      if(!/^問題(?: \d+ 件|は見つかりませんでした)$/.test(status)) throw Error(`Unexpected status before ${name}: ${status}`);
      await tidy.click('#btn-more');
      await tidy.getByRole('menuitem',{name,exact:true}).click();
      await tidy.locator('dialog[open]').waitFor();
    };
    await tidy.click('#btn-check');
    await tidy.click('#btn-more');
    await tidy.screenshot({path:path.join(out,'assets/more-menu.png')});
    await tidy.keyboard.press('Escape');
    await openTool('目次の頁から章を付ける…');
    await tidy.screenshot({path:path.join(out,'assets/tidy-chapters.png')});
    await tidy.getByRole('button',{name:'原稿に入れる',exact:true}).click();
    if(!(await editor()).includes('［＃章：朝の庭］')) throw Error('Chapter tool did not insert a chapter');
    await tidy.keyboard.press('Meta+z');
    if((await editor()).includes('［＃章：朝の庭］')) throw Error('Chapter insertion did not undo');
    await openTool('ルビの範囲を確かめる…');
    await tidy.getByLabel('意気消沈《しょうちん》の親文字',{exact:true}).selectOption('2');
    await tidy.screenshot({path:path.join(out,'assets/tidy-ruby.png')});
    await tidy.getByRole('button',{name:'原稿に入れる',exact:true}).click();
    if(!(await editor()).includes('意気｜消沈《しょうちん》')) throw Error('Ruby range tool did not add its range marker');
    await tidy.keyboard.press('Meta+z');
    if(!(await editor()).includes('意気消沈《しょうちん》')) throw Error('Ruby correction did not undo');
    await openTool('《　》を誌名とルビに仕分ける…');
    await tidy.locator('dialog[open] details').first().evaluate(d=>d.open=true);
    await tidy.screenshot({path:path.join(out,'assets/tidy-brackets.png')});
    await tidy.getByRole('button',{name:'原稿に入れる',exact:true}).click();
    if(!(await editor()).includes('《《庭だより》》')) throw Error('Bracket tool did not disambiguate a periodical');
    await tidy.keyboard.press('Meta+z');
    if((await editor()).includes('《《庭だより》》')) throw Error('Bracket disambiguation did not undo');
    await tidy.close();
    console.log('Captured cleanup dialogs; import dots and chapter/ruby/bracket apply/undo checked');
  }

  const volumes = [
    ['user-manual','操作マニュアル','01','egword2EPUB_操作マニュアル.pdf'],
    ['annotation-reference','対応注記リファレンス','02','egword2EPUB_対応注記リファレンス.pdf'],
    ['egword-preparation','egword Universal 2 事前編集ガイド','03','egwordUniversal2_事前編集ガイド.pdf'],
    ['verification','検証記録','04','egword2EPUB_検証記録.pdf']
  ];
  const links = volumes.map(([slug,title])=>`<a href="${slug}.html">${esc(title)}</a>`).join('');
  const pdfLink = (name)=>`<a class="pill" href="${name}">印刷用PDF</a>`;
  const coverTitle = title=>title==='egword Universal 2 事前編集ガイド'
    ? '<span class="title-line">egword Universal 2</span><span class="title-line">事前編集ガイド</span>'
    : esc(title);
  const wrap = (title, no, content, toc, pdf, reference=false)=>`<!doctype html><html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>egword2EPUB｜${esc(title)}</title><link rel="stylesheet" href="assets/manual.css"><script src="assets/manual.js" defer></script></head><body class="${reference?'reference':''}"><a class="skip" href="#content">本文へ</a><header class="mobile"><a href="index.html">egword<span>2EPUB</span></a><button type="button" aria-expanded="false" aria-controls="sidebar" id="menu">目次</button></header><aside id="sidebar"><a class="brand" href="index.html">egword<span>2EPUB</span></a><p class="volume">GUIDEBOOK / ${no}</p><nav aria-label="章目次">${toc}</nav><div class="other">${links}${pdf?pdfLink(pdf):''}<a href="index.html">資料の入口へ</a></div></aside><main id="content"><header class="hero"><div class="eyebrow">MANUSCRIPT TO EPUB / GUIDEBOOK ${no}</div><p class="product">egword2EPUB</p><h1>${coverTitle(title)}</h1><p class="edition">${VERSION} ｜ 2026.12.24</p><div class="hero-line"></div></header>${pdf?`<div class="tools">${pdfLink(pdf)}<a href="${volumes.find(v=>v[1]===title)?.[0]||'index'}.md">編集用Markdown</a></div>`:''}<div class="print-toc"><h2>目次</h2>${toc}</div>${content}<footer>egword2EPUB ${VERSION} ｜ 原稿から、一冊へ。<br>2026年12月24日版</footer></main></body></html>`;

  // Searchable cards, with each example linked to the actual generated EPUB.
  const categories = [...new Set(data.map(c=>c.category))];
  let referenceMd = '# egword2EPUB 対応注記リファレンス\n\n対象：'+VERSION+' ／ 2026年12月24日。入力例は現行CLIで実変換したものです。\n\n';
  let cards = '';
  for (const [ci,cat] of categories.entries()) {
    cards += `<h2 class="category" id="cat-${ci}">${esc(cat)}</h2>`;
    referenceMd += `\n## ${cat}\n\n`;
    for (const c of data.filter(c=>c.category===cat)) {
      const result = ver.results.find(v=>v.id===c.id);
      cards += `<article class="entry" id="${c.id}" data-search="${esc(JSON.stringify(c))}"><div class="entry-top"><span>${esc(cat)}</span><span>${esc(c.origin)}</span></div><h3>${esc(c.title)}</h3><p class="effect">${esc(c.effect)}</p><div class="example"><div><h4>入力例</h4><pre><code>${esc(c.text.replaceAll('\f','⟦改ページ記号 U+000C⟧'))}</code></pre>${c.config?`<h4>この例の設定</h4><pre><code>${esc(c.config)}</code></pre>`:''}</div><figure><a href="assets/${c.id}.png"><img src="assets/${c.id}.png" alt="${esc(c.title)}の実生成XHTMLの表示" loading="lazy"></a><figcaption>実生成EPUBのXHTML＋標準CSSをChromeで描画。頁の一部。</figcaption></figure></div><p class="caution"><b>注意</b> ${esc(c.caution)}</p>${c.variants.length?`<details><summary>別形式（${c.variants.length}例・すべて実変換済み）</summary>${c.variants.map(v=>`<pre><code>${esc(v)}</code></pre>`).join('')}</details>`:''}<div class="entry-footer"><a href="reference/${c.id}.txt">入力原稿</a><a href="reference/${c.id}.toml">設定</a><a href="reference/${c.id}.epub">実生成EPUB</a><span>${esc(c.source)}</span></div><p class="result">${c.warnings?'警告を確認した例':'変換成功・警告0件'} ｜ XML・ID・参照検査済み</p>${c.warnings?`<details><summary>実際の警告</summary><pre>${esc(result.warning)}</pre></details>`:''}</article>`;
      referenceMd += `### ${c.title}\n\n分類：${cat} ／ 由来：${c.origin}\n\n${c.effect}\n\n\`\`\`text\n${c.text.replaceAll('\f','⟦改ページ記号 U+000C⟧')}\n\`\`\`\n\n${c.config?'設定：\n\n```toml\n'+c.config+'```\n\n':''}![実生成EPUBの表示例](assets/${c.id}.png)\n\n注意：${c.caution}\n\n${c.variants.map(v=>'別形式：\n\n```text\n'+v+'\n```\n\n').join('')}[入力原稿](reference/${c.id}.txt) ／ [設定](reference/${c.id}.toml) ／ [実生成EPUB](reference/${c.id}.epub)\n\n実装：${c.source}。${c.warnings?'警告を確認した例':'変換成功・警告0件'}。XML・ID・参照検査済み。\n\n`;
    }
  }
  const intro = `<section class="intro"><h2 id="reading">入力と表示を並べて確かめる</h2><p>全${data.length}項目の主例と${ver.variants}件の別形式を、現行CLIで実変換しました。${data.filter(c=>c.warnings).length}項目は失敗時の扱いを示す警告例です。各項目から入力・設定・生成EPUBを開けます。</p><p>由来の「青空文庫」「共通（SoraEPUB・tomBinder）」「このアプリ」は、現行ソースと既存対応表の区分です。姉妹アプリ間のすべての挙動が同じことを保証する区分ではありません。</p><h3>共通の読み方</h3><ul><li>注記の括弧・＃・丸括弧・コロンは全角。字数の数字は半角・全角を扱います。</li><li>文字の注記は同じ行。行注記は行頭。構造の注記や範囲の開始・終了は独立行です。</li><li>後置注記は直前までの同じ行から対象文字を探します。同じ語が繰り返される場合は直近の一致が対象です。</li><li>文字装飾の範囲をルビや他の後置装飾の内部に置くと無視される場合があります。交差させず、単純な形で確認します。</li><li>終了は「終わり」。範囲を章・頁の境界より前で閉じます。範囲名が不一致でも検出されない場合があるため、警告0件だけで対応を判断しません。</li><li>写真は実EPUBから取り出した頁の一部を一定の画面で描画しています。読書アプリでの固定寸法・同じ改行を保証しません。</li></ul><p>見本は各原稿の先頭に検証用の章指定を補い、変換警告が章不足で埋まらないようにしています。表紙の例は画像のみの頁を保持します。図版は同梱samples内のSVGを使用します。</p><p><a href="verification.html">検証方法と制限</a> ／ <a href="annotation-support.csv">注記対応一覧CSV</a> ／ <a href="catalog.json">編集データJSON</a></p></section><div class="filter"><label for="search">注記を探す</label><input id="search" type="search" placeholder="ルビ、脚注、地付き…"><span id="found" aria-live="polite">${data.length}項目</span><button id="reset" type="button">解除</button></div><p id="no-results" hidden>一致する項目がありません。短い語で探してください。</p>`;
  await fs.writeFile(path.join(out,'annotation-reference.md'),referenceMd);
  for (const [slug,title,no,pdf] of volumes) {
    let content, toc;
    if (slug === 'annotation-reference') {
      content = intro + cards;
      toc = `<a href="#reading">共通の読み方</a>` + categories.map((cat,i)=>`<a href="#cat-${i}">${esc(cat)}</a>`).join('');
    } else {
      const md = await fs.readFile(path.join(out,`${slug}.md`),'utf8');
      let i = 0;
      content = marked.parse(md.replace(/^# .+\n/,''));
      const items=[];
      content = content.replace(/<h2>(.*?)<\/h2>/g,(_,t)=>{const id=`chapter-${++i}`; items.push([id,t]);return `<h2 id="${id}">${t}</h2>`;});
      toc = items.map(([id,t])=>`<a href="#${id}">${t}</a>`).join('');
    }
    await fs.writeFile(path.join(out,`${slug}.html`),wrap(title,no,content,toc,pdf,slug==='annotation-reference'));
  }
  const landing = `<section class="intro"><h2>原稿から、一冊へ。</h2><p>egword Universal 2での準備、画面での制作、注記の確認を、三冊でたどれる資料集です。編集できるMarkdown、ブラウザで読めるHTML、印刷用PDFをそろえました。</p><div class="volumes">${volumes.map(([slug,t,no,pdf])=>`<article><p class="eyebrow">GUIDEBOOK / ${no}</p><h2><a href="${slug}.html">${esc(t)}</a></h2><p>${pdfLink(pdf)}　<a href="${slug}.md">Markdown</a></p></article>`).join('')}</div><h2>まず試す</h2><p><a href="samples/practice.txt">注記済み原稿</a> ／ <a href="samples/practice-raw.txt">注記前の原稿</a> ／ <a href="samples/practice.toml">設定</a> ／ <a href="samples/garden.svg">図版</a> ／ <a href="samples/practice.epub">完成EPUB</a></p><p>教材は本資料のために作成した創作・模式図です。</p><h2>この版の範囲</h2><p>対象は${VERSION}、確認したソースは${esc(ver.commit.slice(0,12))}です。SoraEPUBのガイドの構成（手順、入力例、表示例、注意、検証への導線）を参考に、egword2EPUBの現行実装に合わせて書き起こしました。egwordの説明は2.4.7同梱ヘルプを参照しました。</p><p>PDFのフォルダとassets・samples・referenceの構成を保って展開してください。HTMLの目次はJavaScriptなしでも読め、検索・スマホの目次切り替えにはJavaScriptを使います。</p></section>`;
  await fs.writeFile(path.join(out,'index.html'),wrap('制作ガイド集','00',landing,links,''));

  // --no-pdf：HTML だけを作り直す（PDF は Mac の Chrome で作る）
  if (!process.argv.includes('--no-pdf')) {
  const p = await browser.newPage({viewport:{width:1280,height:900}});
  for (const [slug,title,no,pdf] of volumes) {
    if(pdfSelection && !pdfSelection.includes(slug)) continue;
    await p.goto(`${base}/docs/manuals/${slug}.html`);
    await p.evaluate(async()=> { document.querySelectorAll('details').forEach(d=>d.open=true); document.querySelectorAll('img').forEach(i=>i.loading='eager'); await document.fonts.ready; await Promise.all(Array.from(document.images).map(i=>i.complete?Promise.resolve():new Promise(r=>{i.onload=r;i.onerror=r;}))); });
    await p.pdf({path:path.join(out,pdf),format:'A4',printBackground:true,displayHeaderFooter:true,
      headerTemplate:'<div></div>',footerTemplate:`<div style="font-size:8px;color:#5D6D83;width:100%;margin:0 16mm;display:flex;justify-content:space-between"><span>egword2EPUB ${VERSION} ｜ ${esc(title)}</span><span><span class="pageNumber"></span> / <span class="totalPages"></span></span></div>`,
      margin:{top:'16mm',right:'15mm',bottom:'19mm',left:'15mm'},outline:true});
    console.log(`Generated ${pdf}`);
  }
  await p.close();
  }
} finally {await browser.close();await new Promise(r=>server.close(r));}
