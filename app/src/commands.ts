// 命令の表から、キーの割り当てとアプリのメニューバーを作る（main.ts の命令の表を使う）
import { PALETTE } from './palette';

export interface Command { label: string; run: () => unknown; key?: string; keys?: string[]; check?: () => boolean }

/** 'Mod-Shift-s' を修飾キーとキーに分ける */
export function parseKey(k: string): { mods: string[]; key: string } {
  const m = /^((?:(?:Ctl|Mod|Alt|Shift)-)*)(.+)$/.exec(k)!;
  return { mods: m[1].split('-').filter(Boolean), key: m[2] };
}

/** 注記の一覧の項目の命令 ID（ルビは edit.ruby） */
export const palId = (si: number, ii: number, key?: string) => (key === 'Mod-r' ? 'edit.ruby' : `pal:${si}:${ii}`);

/** 'Ctl-' は Mac では control キー、ほかでは Ctrl（＝Mod）。キーの書き方をその機械のものに */
export const localKey = (k: string, isMac: boolean) => (isMac ? k : k.replace(/^Ctl-/, 'Mod-'));

/** キーの書き方から命令の ID を引く表 */
export function keyIndex(commands: Record<string, Command>, isMac: boolean): Map<string, string> {
  const ix = new Map<string, string>();
  for (const [id, c] of Object.entries(commands)) for (const k of [c.key, ...(c.keys ?? [])]) if (k) ix.set(k, id);
  PALETTE.forEach((sec, si) => sec.items.forEach((it, ii) => { if (it.key) ix.set(localKey(it.key, isMac), palId(si, ii, it.key)); }));
  return ix;
}

/** 押したキーを 'Mod-Shift-s' の形に（⌥ を押すと Mac では別の字になるので、字と数字は物理キーで読む） */
export function keyName(e: KeyboardEvent, isMac: boolean): string {
  const mod = isMac ? e.metaKey : e.ctrlKey;
  const ctl = isMac && e.ctrlKey;
  let k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  if (e.altKey) {
    const m = /^(?:Key([A-Z])|Digit(\d))$/.exec(e.code);
    if (m) k = (m[1] ?? m[2]).toLowerCase();
  }
  if (k === '+' || k === ';') k = '=';
  return `${ctl ? 'Ctl-' : ''}${mod ? 'Mod-' : ''}${e.altKey ? 'Alt-' : ''}${e.shiftKey ? 'Shift-' : ''}${k}`;
}

/** 画面に出すキーの書き方（⌃⌥K・Ctrl+Alt+K） */
export function keyLabel(k: string, isMac: boolean): string {
  const { mods, key } = parseKey(localKey(k, isMac));
  const kk = key === 'Enter' ? (isMac ? '↩' : 'Enter') : key.length === 1 ? key.toUpperCase() : key;
  if (isMac) return mods.map((m) => ({ Ctl: '⌃', Mod: '⌘', Alt: '⌥', Shift: '⇧' }[m] ?? m)).join('') + kk;
  return [...mods.map((m) => (m === 'Mod' ? 'Ctrl' : m)), kk].join('+');
}

/** メニューのショートカットの書き方（Tauri）に直す */
export function accel(k?: string): string | undefined {
  if (!k) return undefined;
  const { mods, key } = parseKey(k);
  const names: Record<string, string> = { '=': 'Equal', '-': 'Minus', ',': 'Comma', ArrowLeft: 'Left', ArrowRight: 'Right', Enter: 'Enter' };
  return [...mods.map((m) => (m === 'Mod' ? 'CmdOrCtrl' : m === 'Ctl' ? 'Ctrl' : m)), names[key] ?? key.toUpperCase()].join('+');
}

export type MenuSpec = { id?: string; label?: string; accel?: string; role?: string; checked?: boolean; items?: MenuSpec[] };

/** アプリのメニューバーの中身（注記のメニューは、左の注記の一覧から作る） */
export function menuSpec(commands: Record<string, Command>, isMac: boolean, recent: string[] = []): MenuSpec[] {
  const sep: MenuSpec = { role: 'sep' };
  const c = (id: string): MenuSpec => {
    const cmd = commands[id];
    return { id, label: cmd.label, accel: accel(cmd.key), checked: cmd.check ? cmd.check() : undefined };
  };
  const menus: MenuSpec[] = [];
  if (isMac) menus.push({ label: 'egword2EPUB', items: [c('help.about'), sep, c('view.appearance'), sep, { role: 'services' }, sep,
    { role: 'hide' }, { role: 'hideOthers' }, { role: 'showAll' }, sep, { role: 'quit' }] });
  const base = (p: string) => p.slice(Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\')) + 1);
  const recentMenu: MenuSpec = { label: '最近使ったファイル', items: recent.length
    ? [...recent.map((p, i) => ({ id: `recent:${i}`, label: recent.filter((q) => base(q) === base(p)).length > 1 ? `${base(p)}（${p}）` : base(p) })), sep, c('file.clearRecent')]
    : [{ id: 'file.recent', label: '（まだありません）' }] };
  menus.push({ label: 'ファイル', items: [c('file.new'), c('file.open'), recentMenu, sep, c('file.save'), c('file.saveAs'), c('file.saveWork'), sep, c('file.reimport'), c('file.exportBody'), sep,
    c('file.images'), c('file.reloadImages'), c('file.config'), c('file.editConfig'), sep, c('file.export'), sep, c('file.drafts'), c('file.reveal'),
    ...(isMac ? [] : [sep, c('file.quit')])] });
  menus.push({ label: '編集', items: [{ ...c('edit.undo'), accel: 'CmdOrCtrl+Z' }, { ...c('edit.redo'), accel: 'Shift+CmdOrCtrl+Z' }, sep,
    { role: 'cut' }, { role: 'copy' }, { role: 'paste' }, { role: 'selectAll' }, sep, c('edit.chapters'), c('edit.rubyRange'), c('edit.brackets'), c('edit.dots'), c('edit.autoDots'), sep, c('edit.find'), c('view.nextProblem'), c('view.prevProblem')] });
  menus.push({ label: '注記', items: PALETTE.map((sec, si) => ({ label: sec.title, items: sec.items.map((it, ii) => ({
    id: palId(si, ii, it.key), label: it.label, accel: accel(it.key) })) })) });
  menus.push({ label: '表示', items: [c('view.check'), sep, c('view.split'), c('view.editorOnly'), c('view.previewOnly'), sep,
    c('view.outline'), c('view.auto'), c('view.follow'), c('view.proof'), sep,
    c('view.pvNext'), c('view.pvPrev'), c('view.pvZoomIn'), c('view.pvZoomOut'), c('view.pvZoomReset'), c('view.pvWindow'), c('view.reader'), sep,
    c('view.zoomIn'), c('view.zoomOut'),
    ...(isMac ? [] : [sep, c('view.appearance')])] });
  if (isMac) menus.push({ label: 'ウインドウ', items: [{ role: 'minimize' }, { role: 'fullscreen' }] });
  menus.push({ label: 'ヘルプ', items: [c('help.manual'), c('help.docs'), c('help.home'), ...(isMac ? [] : [sep, c('help.about')])] });
  return menus;
}
