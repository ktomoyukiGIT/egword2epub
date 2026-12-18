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
  | { t: 'note'; kind: '脚注' | '文末注' } | { t: 'table' } | { t: 'xref' } | { t: 'anchor' } | { t: 'extlink' };

export interface Item { label: string; hint: string; action: Action; key?: string }
export interface Section { title: string; items: Item[]; open?: boolean }

const deco = (names: string[], hint: string): Item[] => names.map((n) => ({ label: n, hint, action: { t: 'decorate', name: n } }));
const blk = (label: string, open: string, close: string, hint: string): Item => ({ label, hint, action: { t: 'block', open, close } });

export const PALETTE: Section[] = [
  { title: '頁と章', open: true, items: [
    { label: '改ページ', hint: 'ここで頁を改める。', action: { t: 'line', s: '［＃改ページ］' } },
    { label: '章扉…', hint: '画像を章扉として置き、ここから新しい章。題名は目次にだけ使う。', action: { t: 'opener' } },
    { label: '章…', hint: 'この頁を目次に載せ、ここから新しい章（本文には何も出ない）。「補遺／書誌」で階層。', action: { t: 'chapter' } },
    { label: '目次を置く', hint: 'ここに目次を作る。', action: { t: 'line', s: '［＃目次］' } },
    { label: '頁の左右中央', hint: 'この頁を中央に組む（献辞など）。', action: { t: 'line', s: '［＃ページの左右中央］' } },
  ] },
  { title: '見出し', items: deco(['大見出し', '中見出し', '小見出し'], '選んだ文字を見出しに。選ばずに押すと始めと終わりを入れる。') },
  { title: 'ルビ・文字の飾り', open: true, items: [
    { label: 'ルビ…', hint: '選んだ文字にルビ。漢字以外や途中からの語には「｜」を自動で付ける。', action: { t: 'ruby' }, key: 'Mod-r' },
    { label: '誌名《《 》》', hint: '誌名・紙名。ルビと区別するために二重の《《 》》にする。', action: { t: 'periodical' } },
    { label: '外字…', hint: '※［＃「説明」、U+XXXX］ または JIS の面区点番号（第3水準1-85-25）の外字注記。', action: { t: 'gaiji' } },
    { label: '左にルビ…', hint: '選んだ文字の左（横書きでは下）にルビ。［＃「X」の左に「Y」のルビ］', action: { t: 'sideRuby', left: true, kind: 'ルビ' } },
    { label: '「ママ」などの注記…', hint: '選んだ文字の横に小さく「ママ」などを付ける。［＃「X」に「ママ」の注記］', action: { t: 'sideRuby', left: false, kind: '注記' } },
    ...deco(['傍点', '白ゴマ傍点', '丸傍点', '白丸傍点', '傍線', '二重傍線', '鎖線', '破線', '波線', '太字', '斜体', '縦中横', '罫囲み'],
            '選んだ文字に付ける。選ばずに押すと範囲の始めと終わりを入れる。'),
  ] },
  { title: '割注', items: [
    { label: '割注', hint: '選んだ文字を割注（小さな字の2行）にする。右の行と左の行の境目に ［＃改行］ を書く（なければ半分で折る）。', action: { t: 'decorate', name: '割り注' } },
  ] },
  { title: '文字の大小', items: deco(['１段階小さな文字', '２段階小さな文字', '１段階大きな文字', '２段階大きな文字'], '選んだ文字の大きさを変える。') },
  { title: '一行の字下げ・字上げ', items: [
    { label: '字下げ…', hint: '行頭に ［＃N字下げ］。選んだ行すべてに付く。', action: { t: 'indent' } },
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
    { label: '図…', hint: '画像を図版として置く。説明を付けられる（「／」で改行）。', action: { t: 'figure' } },
    blk('キャプション（複数行）', '［＃ここからキャプション］', '［＃ここでキャプション終わり］', '選んだ行を、直前の図版の説明にする（間が空行だけなら同じ図版に付く）。'),
    ...['実線', '破線', '点線', '二重線'].map((s) => ({ label: `区切り線（${s}）`, hint: '一行の区切り線。',
      action: { t: 'line' as const, s: `［＃区切り線、${s}］` } })),
  ] },
  { title: '注（ID で結ぶ）', items: [
    { label: '脚注…', hint: 'カーソルの位置に ［＃注参照：ID］、その行の後ろに注の本文を入れる（SoraEPUB・tomBinder と同じ書き方）。egword の ※1 の形の注はそのままで構わない。', action: { t: 'note', kind: '脚注' } },
    { label: '文末注…', hint: '脚注と同じ形で、本の終わりにまとめる注。', action: { t: 'note', kind: '文末注' } },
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
