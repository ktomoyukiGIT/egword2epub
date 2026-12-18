// ファイルのドロップ：窓のどこに落としても、中身をエディタに差し込んだり、画面がファイルに切り替わったりしないようにし、
// 落としたファイル（フォルダなら、その直下のファイル）を受け取る。エディタの中で選んだ文字を動かすドラッグは、そのまま
export interface DroppedFile { name: string; bytes: Uint8Array }

const hasFiles = (e: DragEvent) => !!e.dataTransfer && Array.from(e.dataTransfer.types).includes('Files');

function readEntryFile(entry: any): Promise<File> {
  return new Promise((res, rej) => entry.file(res, rej));
}

function readDir(entry: any): Promise<any[]> {
  const reader = entry.createReader();
  const all: any[] = [];
  return new Promise((res) => {
    const next = () => reader.readEntries((batch: any[]) => {
      if (!batch.length) { res(all); return; }
      all.push(...batch); next();
    }, () => res(all));
    next();
  });
}

async function collect(dt: DataTransfer): Promise<{ files: DroppedFile[]; folder: string | null }> {
  const out: DroppedFile[] = [];
  let folder: string | null = null;
  const entries = Array.from(dt.items ?? []).map((it) => (it as any).webkitGetAsEntry?.()).filter(Boolean);
  if (entries.length) {
    for (const en of entries) {
      if (en.isDirectory) {
        folder ??= en.name;
        for (const c of await readDir(en)) {
          if (!c.isFile || c.name.startsWith('.')) continue;
          const f = await readEntryFile(c);
          out.push({ name: f.name, bytes: new Uint8Array(await f.arrayBuffer()) });
        }
      } else if (en.isFile) {
        const f = await readEntryFile(en);
        out.push({ name: f.name, bytes: new Uint8Array(await f.arrayBuffer()) });
      }
    }
    return { files: out, folder };
  }
  for (const f of Array.from(dt.files)) out.push({ name: f.name, bytes: new Uint8Array(await f.arrayBuffer()) });
  return { files: out, folder };
}

/** 窓全体でファイルのドロップを受ける。エディタ（CodeMirror）より先に受け取り、中身の差し込みを止める */
export function installFileDrop(onFiles: (files: DroppedFile[], folder: string | null) => void) {
  let depth = 0;
  const on = (v: boolean) => document.body.classList.toggle('file-drag', v);
  window.addEventListener('dragenter', (e) => { if (!hasFiles(e)) return; depth++; on(true); }, true);
  window.addEventListener('dragleave', (e) => { if (!hasFiles(e)) return; depth = Math.max(0, depth - 1); if (!depth) on(false); }, true);
  window.addEventListener('dragover', (e) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    e.stopPropagation();
    e.dataTransfer!.dropEffect = 'copy';
  }, true);
  window.addEventListener('drop', (e) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    e.stopPropagation();
    depth = 0; on(false);
    collect(e.dataTransfer!).then(({ files, folder }) => { if (files.length) onFiles(files, folder); });
  }, true);
  window.addEventListener('dragend', () => { depth = 0; on(false); }, true);
}
