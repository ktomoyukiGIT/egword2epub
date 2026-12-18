// 別の窓のプレビュー（大きな画面・二画面向け）。中身は本体の窓から受け取る
import { channel } from './channel';
import { platform } from './platform';
import { Preview } from './preview';

const $ = (id: string) => document.getElementById(id)!;
const ch = channel('preview');
const preview = new Preview($('preview') as HTMLIFrameElement);
preview.onNavigate = () => {
  $('pv-name').textContent = preview.pages.length ? `${preview.name}（${preview.index + 1}／${preview.pages.length}）` : 'プレビュー';
  ($('pv-next') as HTMLButtonElement).disabled = preview.index + 1 >= preview.pages.length;
  ($('pv-prev') as HTMLButtonElement).disabled = preview.index <= 0;
};
preview.onSource = (file, needle) => ch.send({ type: 'source', data: { file, needle } });
preview.setBook(null);
$('pv-next').addEventListener('click', () => preview.step(1));
$('pv-prev').addEventListener('click', () => preview.step(-1));
window.addEventListener('egword-open-external', (e) => platform.openExternal((e as CustomEvent).detail));
window.addEventListener('keydown', (e) => {
  if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); preview.step(1); }
  else if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); preview.step(-1); }
});

ch.listen(async (m) => {
  switch (m.type) {
    case 'book': preview.setBook(m.data); break;
    case 'show': preview.show(m.data.file, '', m.data.frac, m.data.needles ?? [], m.data.at ?? []); break;
    case 'zoom': preview.setZoom(m.data); break;
    case 'images': {
      // デスクトップ版はフォルダの場所を受け取って自分で読む。ブラウザ版は中身ごと受け取る
      let files: Map<string, Uint8Array> | null = null;
      if (m.data?.dir && platform.imagesAt) files = (await platform.imagesAt(m.data.dir).catch(() => null))?.files ?? null;
      else if (m.data?.entries) files = new Map(m.data.entries);
      preview.setImages(files ?? new Map());
      if (preview.pages.length) preview.step(0);
      break;
    }
    case 'close': window.close(); break;
  }
});
ch.send({ type: 'ready' });
window.addEventListener('pagehide', () => ch.send({ type: 'closed' }));
