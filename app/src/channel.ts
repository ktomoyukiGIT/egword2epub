// プレビューの窓と本体の窓のやりとり。デスクトップ版は Tauri のイベント、ブラウザ版は BroadcastChannel で

export interface Msg { type: string; data?: any }
export interface Channel { send(m: Msg): void; listen(f: (m: Msg) => void): void }

/** side：自分がどちらの窓か。main は 'pv' を送って 'pv-back' を聞き、preview はその逆 */
export function channel(side: 'main' | 'preview'): Channel {
  const out = side === 'main' ? 'pv' : 'pv-back';
  const inn = side === 'main' ? 'pv-back' : 'pv';
  const tauri = (window as any).__TAURI__;
  if (tauri) {
    return {
      send: (m) => { tauri.event.emit(out, m); },
      listen: (f) => { tauri.event.listen(inn, (e: { payload: Msg }) => f(e.payload)); },
    };
  }
  const bc = new BroadcastChannel('egword-preview');
  return {
    send: (m) => bc.postMessage({ to: out, m }),
    listen: (f) => bc.addEventListener('message', (e) => { if (e.data?.to === inn) f(e.data.m); }),
  };
}
