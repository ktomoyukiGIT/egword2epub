// 最終HTMLの配色・画像・画面幅・検索・モバイル目次を確認する。
import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import http from 'node:http';
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..');
const out=path.join(root,'docs/manuals');
const entryCount=JSON.parse(await fs.readFile(path.join(out,'catalog.json'),'utf8')).length;
const runtime=process.env.MANUAL_NODE_MODULES||path.join(os.homedir(),'.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules');
const req=createRequire(path.join(runtime,'__manuals__.cjs'));
const {chromium}=req('playwright');
const server=http.createServer(async(r,res)=>{
  try{
    const f=path.resolve(out,'.'+decodeURIComponent(new URL(r.url,'http://localhost').pathname));
    if(!f.startsWith(out+path.sep))throw Error('outside manual folder');
    const mime={'.html':'text/html; charset=utf-8','.css':'text/css','.js':'text/javascript','.png':'image/png','.svg':'image/svg+xml'}[path.extname(f)];
    const bytes=await fs.readFile(f);
    res.writeHead(200,{'Content-Type':mime||'application/octet-stream'});res.end(bytes);
  }catch{res.writeHead(404);res.end();}
});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
const base=`http://127.0.0.1:${server.address().port}`;
const browser=await chromium.launch({headless:true,executablePath:process.env.MANUAL_CHROME||'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',args:['--disable-gpu']});
const results=[];
try{
  const p=await browser.newPage();
  for(const width of [1280,390]){
    await p.setViewportSize({width,height:900});
    for(const slug of ['user-manual','annotation-reference','egword-preparation','verification']){
      await p.goto(`${base}/${slug}.html`);
      await p.evaluate(async()=>{document.querySelectorAll('img').forEach(i=>i.loading='eager');await document.fonts.ready;await Promise.all(Array.from(document.images).map(i=>i.complete?Promise.resolve():new Promise(r=>{i.onload=r;i.onerror=r})));});
      const state=await p.evaluate(()=>({
        accent:getComputedStyle(document.querySelector('h1')).color,
        overflow:document.documentElement.scrollWidth>document.documentElement.clientWidth,
        missing:Array.from(document.images).filter(i=>!i.naturalWidth).map(i=>i.getAttribute('src'))
      }));
      assert.equal(state.accent,'rgb(31, 58, 96)',`${slug} color`);
      assert.equal(state.overflow,false,`${slug} horizontal overflow at ${width}`);
      assert.deepEqual(state.missing,[],`${slug} missing images`);
      if(width===390){
        await p.click('#menu');assert.equal(await p.getAttribute('#menu','aria-expanded'),'true');
        await p.locator('#sidebar nav a').first().click();assert.equal(await p.getAttribute('#menu','aria-expanded'),'false');
      }
      if(slug==='annotation-reference'){
        await p.fill('#search','地付き揃え');
        const matches=await p.locator('.entry:visible').count();assert(matches>0&&matches<entryCount);
        await p.click('#reset');assert.equal(await p.locator('.entry:visible').count(),entryCount);
      }
      await p.screenshot({path:path.join(root,`tmp/manuals/final-${slug}-${width}.png`)});
      results.push({slug,width,...state});
    }
  }
  await fs.writeFile(path.join(root,'tmp/manuals/final-layout-check.json'),JSON.stringify(results,null,2)+'\n');
  console.log('Passed: 4 documents × desktop/mobile; indigo color, images, width, search, menu.');
}finally{await browser.close();await new Promise(r=>server.close(r));}
