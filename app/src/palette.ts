// 注記の一覧（左の欄とメニューの「挿入」）

export type Action =
  | { t: 'line'; s: string }                 // 一行として入れる
  | { t: 'prefix'; s: string }               // 選んだ行の頭に付ける
  | { t: 'decorate'; name: string }          // 文字の飾り
  | { t: 'block'; open: string; close: string }
  | { t: 'here'; s: string }                 // カーソルの位置に入れる（選んでいれば、その前に）
  | { t: 'opener' } | { t: 'chapter' } | { t: 'indent' } | { t: 'raise' } | { t: 'raiseHere' } | { t: 'raiseBlock' } | { t: 'indentBlock' }
  | { t: 'ruby' } | { t: 'periodical' } | { t: 'gaiji' } | { t: 'figure' }
  | { t: 'sideRuby'; left: boolean; kind: 'ルビ' | '注記' } | { t: 'widthBlock' }
  | { t: 'note'; kind: '脚注' | '文末注' } | { t: 'table' } | { t: 'xref' } | { t: 'anchor' } | { t: 'extlink' }
  | { t: 'kaeriten' } | { t: 'okuri' } | { t: 'accent' } | { t: 'imageGaiji' } | { t: 'teisei'; mama: boolean };

export interface Item { label: string; hint: string; action: Action; key?: string }
export interface Section { title: string; items: Item[]; open?: boolean }

/** よく使う飾りのキー（Mac は ⌃⌥、ほかは Ctrl+Alt） */
const DECO_KEYS: Record<string, string> = {
  大見出し: 'Ctl-Alt-1', 中見出し: 'Ctl-Alt-2', 小見出し: 'Ctl-Alt-3',
  傍点: 'Ctl-Alt-k', 傍線: 'Ctl-Alt-l', 太字: 'Ctl-Alt-b', 縦中横: 'Ctl-Alt-t',
};
const deco = (names: string[], hint: string): Item[] => names.map((n) => ({ label: n, hint, action: { t: 'decorate', name: n }, key: DECO_KEYS[n] }));
const blk = (label: string, open: string, close: string, hint: string): Item => ({ label, hint, action: { t: 'block', open, close } });

export const PALETTE: Section[] = [
  { title: '頁と章', open: true, items: [
    { label: '改ページ', hint: 'ここで頁を改める。', action: { t: 'line', s: '［＃改ページ］' }, key: 'Ctl-Alt-Enter' },
    { label: '章扉…', hint: '画像を章扉として置き、ここから新しい章。題名は目次にだけ使う。', action: { t: 'opener' } },
    { label: '章…', hint: 'この頁を目次に載せ、ここから新しい章（本文には何も出ない）。「補遺／書誌」で階層。', action: { t: 'chapter' } },
    { label: '目次を置く', hint: 'ここに目次を作る。', action: { t: 'line', s: '［＃目次］' } },
    { label: '頁の左右中央', hint: 'この頁を中央に組む（献辞など）。', action: { t: 'line', s: '［＃ページの左右中央］' } },
    { label: '本文終わり', hint: '本文の終わりの印 ［＃本文終わり］。本には何も出ない（このあとに底本などを書く）。', action: { t: 'line', s: '［＃本文終わり］' } },
  ] },
  { title: '見出し', items: [
    ...deco(['大見出し', '中見出し', '小見出し'], '選んだ文字を見出しに。選ばずに押すと始めと終わりを入れる。'),
    ...deco(['同行大見出し', '同行中見出し', '同行小見出し'], '選んだ文字を、本文と同じ行に続く見出しに。'),
    ...deco(['窓大見出し', '窓中見出し', '窓小見出し'], '選んだ文字を、本文の行の頭に囲んで置く見出し（窓見出し）に。'),
  ] },
  { title: 'ルビ・文字の飾り', open: true, items: [
    { label: 'ルビ…', hint: '選んだ文字にルビ。漢字以外や途中からの語には「｜」を自動で付ける。', action: { t: 'ruby' }, key: 'Mod-r' },
    { label: '誌名《《 》》', hint: '誌名・紙名。ルビと区別するために二重の《《 》》にする。', action: { t: 'periodical' } },
    { label: '外字…', hint: '※［＃「説明」、U+XXXX］ または JIS の面区点番号（第3水準1-85-25）の外字注記。', action: { t: 'gaiji' }, key: 'Ctl-Alt-g' },
    { label: '左にルビ…', hint: '選んだ文字の左（横書きでは下）にルビ。［＃「X」の左に「Y」のルビ］', action: { t: 'sideRuby', left: true, kind: 'ルビ' } },
    { label: '「ママ」などの注記…', hint: '選んだ文字の横に小さく「ママ」などを付ける。［＃「X」に「ママ」の注記］', action: { t: 'sideRuby', left: false, kind: '注記' } },
    ...deco(['傍点', '白ゴマ傍点', '丸傍点', '白丸傍点', '黒三角傍点', '白三角傍点', '二重丸傍点', '蛇の目傍点', 'ばつ傍点',
             '傍線', '二重傍線', '鎖線', '破線', '波線', '太字', '斜体', '縦中横', '罫囲み'],
            '選んだ文字に付ける。選ばずに押すと範囲の始めと終わりを入れる。'),
    ...deco(['左に傍点', '左に傍線'], '選んだ文字の左（横書きでは下）に付ける。'),
    ...deco(['上付き小文字', '下付き小文字', '行右小書き', '行左小書き'], '選んだ文字を小さく上・下（行の右・左）に寄せる。数式・化学式・注の記号など。'),
    { label: '画像外字…', hint: '外字を画像で入れる。※［＃画像外字（画像）：説明］（SoraEPUB と同じ書き方）。', action: { t: 'imageGaiji' } },
  ] },
  { title: '漢文・踊り字・欧文', items: [
    { label: '返り点…', hint: 'カーソルの位置に返り点 ［＃レ］［＃一］［＃上レ］ など。字の左下に小さく出る。', action: { t: 'kaeriten' } },
    { label: '訓点送り仮名…', hint: 'カーソルの位置に ［＃（ヲ）］。字の右下に小さく出る。', action: { t: 'okuri' } },
    { label: 'くの字点（／＼）', hint: '二字分の踊り字 〳〵 を、青空文庫の書き方 ／＼ で入れる。', action: { t: 'here', s: '／＼' } },
    { label: '濁点付きくの字点（／″＼）', hint: '濁点付きの踊り字 〴〵 を、青空文庫の書き方 ／″＼ で入れる。', action: { t: 'here', s: '／″＼' } },
    { label: 'アクセント分解…', hint: '欧文のアクセント付きの字を 〔cafe\'〕 の形で入れる（é になる）。選んだ文字を 〔〕 で囲む。', action: { t: 'accent' } },
  ] },
  { title: '割注', items: [
    { label: '割注', hint: '選んだ文字を割注（小さな字の2行）にする。右の行と左の行の境目に ［＃改行］ を書く（なければ半分で折る）。', action: { t: 'decorate', name: '割り注' } },
  ] },
  { title: '文字の大小', items: deco(['１段階小さな文字', '２段階小さな文字', '１段階大きな文字', '２段階大きな文字'], '選んだ文字の大きさを変える。') },
  { title: '一行の字下げ・字上げ', items: [
    { label: '字下げ…', hint: '行頭に ［＃N字下げ］。選んだ行すべてに付く。', action: { t: 'indent' }, key: 'Ctl-Alt-i' },
    { label: '地付き', hint: '行を地付きに。', action: { t: 'prefix', s: '［＃地付き］' } },
    { label: '地から字上げ…', hint: '地付きにして N 字上げる。', action: { t: 'raise' } },
    { label: '中央揃え', hint: '行を中央揃えに（縦書きでは天地の中央）。', action: { t: 'prefix', s: '［＃中央揃え］' } },
    { label: '左揃え', hint: '行を行頭に揃える（縦書きでは天）。', action: { t: 'prefix', s: '［＃左揃え］' } },
    { label: '右揃え', hint: '行を行末に揃える（縦書きでは地）。', action: { t: 'prefix', s: '［＃右揃え］' } },
    { label: '両端揃え', hint: '行を両端揃えに。', action: { t: 'prefix', s: '［＃両端揃え］' } },
    { label: 'ここから後ろを地付き', hint: 'カーソルの位置に ［＃地付き］。行の後ろの部分（署名・日付など）だけを地に寄せる。入らなければ次の行の地に。', action: { t: 'here', s: '［＃地付き］' } },
    { label: 'ここから後ろを字上げ…', hint: 'カーソルの位置に ［＃地からN字上げ］。行の後ろの部分だけを地に寄せて N 字上げる。', action: { t: 'raiseHere' } },
  ] },
  { title: '範囲', items: [
    { label: '範囲の字下げ…', hint: '選んだ行を ［＃ここからN字下げ］…［＃ここで字下げ終わり］ で囲む。', action: { t: 'indentBlock' } },
    blk('範囲の地付き', '［＃ここから地付き］', '［＃ここで地付き終わり］', '選んだ行を地付きに。'),
    { label: '範囲の字上げ（地寄せ）…', hint: '選んだ行を ［＃ここから地からN字上げ］…［＃ここで字上げ終わり］ で囲む。地に寄せて N 字上げる。', action: { t: 'raiseBlock' } },
    blk('範囲の中央揃え', '［＃ここから中央揃え］', '［＃ここで中央揃え終わり］', '選んだ行を中央揃えに。'),
    blk('範囲の地付き揃え', '［＃ここから地付き揃え］', '［＃ここで地付き揃え終わり］', '選んだ行をまとめて地に寄せ、行の頭は揃える（署名や引用など）。'),
    { label: '範囲の字詰め…', hint: '選んだ行を ［＃ここからN字詰め］…［＃ここで字詰め終わり］ で囲む。一行を N 字までにする。', action: { t: 'widthBlock' } },
    blk('範囲の罫囲み', '［＃ここから罫囲み］', '［＃ここで罫囲み終わり］', '選んだ行を罫で囲む。'),
    blk('範囲の１段階小さな文字', '［＃ここから１段階小さな文字］', '［＃ここで小さな文字終わり］', '選んだ行の文字を小さく。'),
    blk('範囲の１段階大きな文字', '［＃ここから１段階大きな文字］', '［＃ここで大きな文字終わり］', '選んだ行の文字を大きく。'),
    blk('横組み', '［＃ここから横組み］', '［＃ここで横組み終わり］', '縦書きの本の中で、選んだ行を横組みに（原詩など）。'),
  ] },
  { title: '図版・区切り', items: [
    { label: '図…', hint: '画像を図版として置く。説明を付けられる（「／」で改行）。', action: { t: 'figure' }, key: 'Ctl-Alt-p' },
    blk('キャプション（複数行）', '［＃ここからキャプション］', '［＃ここでキャプション終わり］', '選んだ行を、直前の図版の説明にする（間が空行だけなら同じ図版に付く）。'),
    ...['実線', '破線', '点線', '二重線'].map((s) => ({ label: `区切り線（${s}）`, hint: '一行の区切り線。',
      action: { t: 'line' as const, s: `［＃区切り線、${s}］` } })),
  ] },
  { title: '注（ID で結ぶ）', items: [
    { label: '脚注…', hint: 'カーソルの位置に ［＃注参照：ID］、その行の後ろに注の本文を入れる（SoraEPUB・tomBinder と同じ書き方）。egword の ※1 の形の注はそのままで構わない。', action: { t: 'note', kind: '脚注' }, key: 'Ctl-Alt-f' },
    { label: '文末注…', hint: '脚注と同じ形で、本の終わりにまとめる注。', action: { t: 'note', kind: '文末注' }, key: 'Ctl-Alt-e' },
  ] },
  { title: '校訂（本には出ない）', items: [
    { label: '底本では…', hint: '選んだ文字が底本では違っていたことを書き残す ［＃「X」は底本では「Y」］。本には出ない。', action: { t: 'teisei', mama: false } },
    { label: 'ママ', hint: '選んだ文字は底本のまま、と書き残す ［＃「X」はママ］。本には出ない（横に小さく出すなら「「ママ」などの注記…」）。', action: { t: 'teisei', mama: true } },
  ] },
  { title: 'リスト・表・リンク', items: [
    blk('箇条書き', '［＃ここから箇条書き］', '［＃ここで箇条書き終わり］', '選んだ行を箇条書きに（一行が一項目）。'),
    blk('番号付きリスト', '［＃ここから番号付きリスト］', '［＃ここで番号付きリスト終わり］', '選んだ行を番号付きのリストに（一行が一項目）。'),
    { label: '表…', hint: '選んだ行（列はタブで区切る）を表にする。縦書きの本でも表は横組み。', action: { t: 'table' } },
    { label: '参照先…', hint: 'リンクで飛んで来る先の印 ［＃参照先：ID］ を一行で置く。', action: { t: 'anchor' } },
    { label: '参照…', hint: '選んだ文字を、参照先へのリンクにする。［＃参照（ID）：表示］', action: { t: 'xref' } },
    { label: '外部リンク…', hint: '選んだ文字を、ウェブのページへのリンクにする。［＃外部リンク（URL）：表示］', action: { t: 'extlink' } },
  ] },
];
