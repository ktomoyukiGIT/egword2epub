//! 校正の指摘（tomBinder の校正のうち、OCR に限らず役に立つもの）。
//! 変換とは別に、テキストから怪しい所を探して「問題」の一覧に出す。テキストは書き換えない。
//! 見ないところ：注記（［＃…］）とルビ（《…》）の中
//!
//! - 括弧の対：「」『』（）〔〕【】〈〉《》ではない括弧。何行にもわたる引用（詩・手紙）は、同じ頁の中で対にする。
//!   段落の終わりで開いたままでも、次の段落が同じ括弧で始まるもの（段落をまたぐ会話）は出さない
//! - 句読点の重なり：。。 、、 。、 、。
//! - ｜のあと 20 字以内にルビ（《）がない
//! - ｜のないルビで、よみが漢字の数に足りない（熟語の一部だけのルビが、熟語の全体に付く）
//! - 一つの語の中で全角と半角の英数字が混ざっている（ＯＦF、１２3 など）
//! - ダーシ（―）の続きが 3 字以上の奇数
//! - 三点リーダ（…）の続きが奇数
//! - 「！」「？」のすぐあとに字が続く（空き・閉じ括弧・！？の続き・句読点・行末は除く）
//! - 閉じ括弧の直前の「、」と「。」（別の項目）。
//!   文を引いて言い切る「…。」、二つ以上の文や行にわたる引用の終わりの「。」は出さない
//!
//! 項目ごとに、設定ファイルの [proof] で切れる（`period_before_close = false` など）。
//! ブラウザ版・デスクトップ版・コマンドで同じ設定から同じ指摘を出す

/// 指摘一つ：(行（1 から）, 列の始め, 列の終わり（UTF-16）, 理由)
pub type Finding = (usize, usize, usize, String);

/// 校正の項目：(設定のキー, 画面の名前)。並びは画面の並び
pub const PROOF_ITEMS: [(&str, &str); 10] = [
    ("brackets", "括弧の対"),
    ("punct_double", "句読点の重なり"),
    ("ruby_bar", "「｜」のあとのルビ"),
    ("ruby_range", "ルビの範囲"),
    ("mixed_width", "全角と半角の英数字の混ざり"),
    ("dash", "ダーシ「―」の数"),
    ("ellipsis", "三点リーダ「…」の数"),
    ("space_after_mark", "「！」「？」のあとの空き"),
    ("comma_before_close", "閉じ括弧の前の「、」"),
    ("period_before_close", "閉じ括弧の前の「。」"),
];

/// 切った項目（設定のキー）。既定ではすべて見る
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProofOptions { pub off: Vec<String> }

impl ProofOptions {
    pub fn on(&self, key: &str) -> bool { !self.off.iter().any(|k| k == key) }
    /// 設定の [proof] から。false の項目を切る（知らないキーや真偽でない値は見ない）
    pub fn from_config(conf: &toml::Table) -> Self {
        let off = conf.get("proof").and_then(|v| v.as_table()).map(|t| {
            PROOF_ITEMS.iter().filter(|(k, _)| t.get(*k).and_then(|v| v.as_bool()) == Some(false)).map(|(k, _)| k.to_string()).collect()
        }).unwrap_or_default();
        ProofOptions { off }
    }
}

const CLOSERS: &str = "」』）〕】〉》";
/// 「！」「？」のあとに続いてよい字
const AFTER_MARK_OK: &str = "！？‼⁇⁈⁉」』）〕】〉》”’〟、。，．…‥―—─–〜～：・※＊［[　 ";

const PAIRS: [(char, char); 6] = [('「', '」'), ('『', '』'), ('（', '）'), ('〔', '〕'), ('【', '】'), ('〈', '〉')];

/// 注記とルビの中を空白（同じ長さ）に置き換えた行。位置を保ったまま、見ない所を消す
fn mask(line: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut depth_ann = 0usize;
    let mut in_ruby = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '［' && chars.get(i + 1) == Some(&'＃') { depth_ann += 1; }
        if depth_ann > 0 {
            out.push('\u{0}');
            if c == '］' { depth_ann -= 1; }
            i += 1;
            continue;
        }
        if c == '《' { in_ruby = true; }
        if in_ruby {
            out.push('\u{0}');
            if c == '》' { in_ruby = false; }
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn col(chars: &[char], i: usize) -> usize { chars[..i].iter().map(|c| c.len_utf16()).sum() }

fn is_half_alnum(c: char) -> bool { c.is_ascii_alphanumeric() }
fn is_full_alnum(c: char) -> bool { matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ' | '０'..='９') }

/// 行をまたぐ括弧の対を何行先まで探すか（詩や手紙の引用。離れすぎたものは、別々の書き損じとみる）
const SPAN_LINES: usize = 60;

/// 行の中で対にならなかった括弧を、同じ頁の中で、あとの行の閉じ括弧と対にする（何行にもわたる詩・手紙の引用）。
/// 残ったものを指摘に加える
fn brackets_across_lines(lines: &[&str], masked: &[Vec<char>], open_at_end: &[Vec<(char, usize)>],
                         unopened: &[Vec<(char, usize)>], out: &mut Vec<Finding>) {
    let first_char = |li: usize| masked.get(li).and_then(|n| n.iter().find(|c| !matches!(**c, '　' | ' ' | '\u{0}' | '\u{0C}')).copied());
    let mut waiting: Vec<(usize, char, usize)> = Vec::new();
    let mut unclosed: Vec<(usize, char, usize)> = Vec::new();
    for li in 0..lines.len() {
        // 頁が改まったら、待っている括弧はそこまで
        if lines[li].contains('\u{0C}') || lines[li].trim_start().starts_with("［＃改") { unclosed.append(&mut waiting); }
        // 同じ括弧で始まって、その行で閉じる段落（次の会話）があれば、前の括弧は閉じ忘れとみる
        if let Some(c) = first_char(li) {
            if !open_at_end[li].iter().any(|t| t.0 == c) && unopened[li].is_empty() {
                let (gone, keep) = std::mem::take(&mut waiting).into_iter().partition(|w| w.1 == c);
                waiting = keep;
                unclosed.extend::<Vec<_>>(gone);
            }
        }
        for &(o, i) in &unopened[li] {
            match waiting.iter().rposition(|w| w.1 == o && li - w.0 <= SPAN_LINES) {
                Some(k) => unclosed.extend(waiting.drain(k..).skip(1)),
                None => {
                    let close = PAIRS.iter().find(|p| p.0 == o).unwrap().1;
                    out.push((li + 1, col(&masked[li], i), col(&masked[li], i + 1), format!("校正：閉じ括弧「{}」に対応する開き括弧がない", close)));
                }
            }
        }
        waiting.extend(open_at_end[li].iter().map(|&(o, i)| (li, o, i)));
    }
    unclosed.append(&mut waiting);
    for (li, o, i) in unclosed {
        // 次の段落が同じ括弧で始まるなら、段落をまたぐ会話として見ない
        if first_char(li + 1) == Some(o) { continue; }
        // 連ごとにかぎ括弧で始め、最後の連だけで閉じる詩：空きの行のあとが同じ括弧で始まり、その行で閉じない
        let next_stanza = (li + 1..masked.len().min(li + 1 + SPAN_LINES)).take_while(|&k| !lines[k].contains('\u{0C}'))
            .find(|&k| first_char(k).is_some() && first_char(k - 1).is_none());
        if next_stanza.is_some_and(|k| first_char(k) == Some(o) && open_at_end[k].iter().any(|t| t.0 == o)) { continue; }
        out.push((li + 1, col(&masked[li], i), col(&masked[li], i + 1), format!("校正：括弧「{}」が閉じていない", o)));
    }
}

/// 「。」で終わってよい引用か。at は閉じ括弧の位置。
/// かぎ括弧で、文を引いて言い切るもの（あとに「と」などが続かない）と、いくつかの文や行にわたるもの
fn full_sentence_quote(m: &[char], at: usize) -> bool {
    let close = m[at];
    let Some(&(open, _)) = PAIRS.iter().find(|p| p.1 == close && matches!(close, '」' | '』')) else { return false };
    let mut depth = 0;
    let start = (0..at).rev().find(|&i| {
        if m[i] == close { depth += 1; } else if m[i] == open { if depth == 0 { return true; } depth -= 1; }
        false
    });
    let Some(start) = start else { return true };   // 前の行から続く引用
    let inside = &m[start + 1..at - 1];
    // 「。」の字そのものと、二つ以上の文
    if inside.is_empty() || inside.iter().any(|c| matches!(c, '。' | '！' | '？')) { return true; }
    // 地の文がそのまま続くか（「…。」と言った）。注の番号や、あとの文なら続かない
    let rest: String = m[at + 1..].iter().filter(|c| **c != '\u{0}').collect();
    let starts = |ps: &[&str]| ps.iter().any(|p| rest.starts_with(p));
    !starts(&["と", "って", "は", "が", "を", "に", "の", "で", "など"])
        || starts(&["ところ", "とにかく", "ともあれ", "とはいえ", "でも", "では", "が、", "にもかかわらず"])
}

pub fn proofread(text: &str) -> Vec<Finding> { proofread_with(text, &ProofOptions::default()) }

pub fn proofread_with(text: &str, opts: &ProofOptions) -> Vec<Finding> {
    let lines: Vec<&str> = text.split('\n').collect();
    let masked: Vec<Vec<char>> = lines.iter().map(|l| mask(l)).collect();
    let mut out: Vec<Finding> = Vec::new();
    // 行の中で対にならなかった括弧（開き括弧の種類, 位置）。あとで行をまたぐ対を見る
    let mut open_at_end: Vec<Vec<(char, usize)>> = vec![vec![]; lines.len()];
    let mut unopened: Vec<Vec<(char, usize)>> = vec![vec![]; lines.len()];
    for (li, m) in masked.iter().enumerate() {
        let ln = li + 1;
        // 括弧の対
        if opts.on("brackets") {
            let mut stack: Vec<(char, usize)> = Vec::new();
            for (i, &c) in m.iter().enumerate() {
                if let Some(&(o, _)) = PAIRS.iter().find(|p| p.0 == c) { stack.push((o, i)); continue; }
                if let Some(&(o, _)) = PAIRS.iter().find(|p| p.1 == c) {
                    if stack.last().map(|t| t.0) == Some(o) { stack.pop(); continue; }
                    if let Some(k) = stack.iter().rposition(|t| t.0 == o) {
                        // 間に閉じていない括弧がある
                        for &(oc, oi) in &stack[k + 1..] {
                            out.push((ln, col(m, oi), col(m, oi + 1), format!("校正：括弧「{}」が閉じていない", oc)));
                        }
                        stack.truncate(k);
                    } else {
                        unopened[li].push((o, i));
                    }
                }
            }
            open_at_end[li] = stack;
        }
        // 句読点の重なり
        if opts.on("punct_double") {
            for i in 0..m.len().saturating_sub(1) {
                let (a, b) = (m[i], m[i + 1]);
                if matches!(a, '。' | '、') && matches!(b, '。' | '、') {
                    out.push((ln, col(m, i), col(m, i + 2), format!("校正：句読点が重なっている「{}{}」", a, b)));
                }
            }
        }
        // ｜のあとにルビがない（元の行で見る。マスクではルビが消えているので）
        if opts.on("ruby_bar") && m.contains(&'｜') {
            let orig: Vec<char> = lines[li].chars().collect();
            for (i, &c) in m.iter().enumerate() {
                if c != '｜' { continue; }
                let ok = orig[i + 1..orig.len().min(i + 22)].iter().take_while(|c| **c != '｜' && **c != '［').any(|c| *c == '《');
                if !ok { out.push((ln, col(m, i), col(m, i + 1), "校正：「｜」のあと 20 字以内にルビ（《…》）がない".into())); }
            }
        }
        // 熟語の一部だけに付いていたかもしれないルビ
        if opts.on("ruby_range") && lines[li].contains('《') {
            out.extend(crate::tidy::ruby_range_in_line(lines[li]).into_iter().map(|(a, b, msg)| (ln, a, b, msg)));
        }
        // 全角と半角の英数字の混ざった語
        let mut i = 0;
        while opts.on("mixed_width") && i < m.len() {
            if !(is_half_alnum(m[i]) || is_full_alnum(m[i])) { i += 1; continue; }
            let j = (i..m.len()).find(|&k| !(is_half_alnum(m[k]) || is_full_alnum(m[k]))).unwrap_or(m.len());
            let w = &m[i..j];
            if w.iter().any(|c| is_half_alnum(*c)) && w.iter().any(|c| is_full_alnum(*c)) {
                out.push((ln, col(m, i), col(m, j), format!("校正：全角と半角の英数字が混ざっている「{}」", w.iter().collect::<String>())));
            }
            i = j;
        }
        // ダーシの続きが 3 字以上の奇数
        let mut i = 0;
        while opts.on("dash") && i < m.len() {
            if m[i] != '―' { i += 1; continue; }
            let j = (i..m.len()).find(|&k| m[k] != '―').unwrap_or(m.len());
            if j - i >= 3 && (j - i) % 2 == 1 {
                out.push((ln, col(m, i), col(m, j), format!("校正：ダーシ「―」が {} 字（ふつうは偶数）", j - i)));
            }
            i = j;
        }
        // 三点リーダの続きが奇数
        let mut i = 0;
        while opts.on("ellipsis") && i < m.len() {
            if m[i] != '…' { i += 1; continue; }
            let j = (i..m.len()).find(|&k| m[k] != '…').unwrap_or(m.len());
            if (j - i) % 2 == 1 {
                out.push((ln, col(m, i), col(m, j), format!("校正：三点リーダ「…」が {} 字（ふつうは 2 字ずつ）", j - i)));
            }
            i = j;
        }
        // 「！」「？」のすぐあとに字が続く（注記・ルビは飛ばして、その次の字を見る）
        if opts.on("space_after_mark") {
            for (i, &c) in m.iter().enumerate() {
                if c != '！' && c != '？' { continue; }
                let next = m[i + 1..].iter().find(|c| **c != '\u{0}');
                if let Some(&n) = next {
                    if !AFTER_MARK_OK.contains(n) {
                        out.push((ln, col(m, i), col(m, i + 1), format!("校正：「{}」のあとに空きがない（「{}{}」）", c, c, n)));
                    }
                }
            }
        }
        // 閉じ括弧の直前の句読点
        for i in 0..m.len().saturating_sub(1) {
            let (a, b) = (m[i], m[i + 1]);
            if !CLOSERS.contains(b) { continue; }
            let key = match a { '、' => "comma_before_close", '。' => "period_before_close", _ => continue };
            if opts.on(key) && !(a == '。' && full_sentence_quote(m, i + 1)) {
                out.push((ln, col(m, i), col(m, i + 2), format!("校正：閉じ括弧の前に「{}」がある（「{}{}」）", a, a, b)));
            }
        }
    }
    if opts.on("brackets") { brackets_across_lines(&lines, &masked, &open_at_end, &unopened, &mut out); }
    // 行・字の順に（アプリの一覧とコマンドの出力を同じ並びにする）
    out.sort_by_key(|f| (f.0, f.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn msgs(t: &str) -> Vec<String> { proofread(t).into_iter().map(|f| f.3).collect() }
    #[test]
    fn finds_and_skips() {
        assert!(msgs("「よし」と言った。").is_empty());
        assert_eq!(msgs("「よし、と言った。").len(), 1);
        // 段落をまたぐ会話
        assert!(msgs("「一つ目の段落\n「二つ目の段落」").is_empty());
        assert_eq!(msgs("閉じ」だけ").len(), 1);
        assert_eq!(msgs("おわり。。").len(), 1);
        assert_eq!(msgs("｜ここにルビなし").len(), 1);
        assert!(msgs("｜ここ《ここ》").is_empty());
        assert_eq!(msgs("ＯＦF と １２3").len(), 2);
        assert!(msgs("OK と ＯＫ").is_empty());
        assert_eq!(msgs("あ―――い").len(), 1);
        assert!(msgs("あ――い").is_empty());
        // 注記とルビの中は見ない
        assert!(msgs("本文［＃「（」は太字］と漢字《「かん》").is_empty());
        // 列は UTF-16
        assert_eq!(proofread("𠂉「あ")[0].1, 2);
    }

    #[test]
    fn new_checks() {
        // 三点リーダ
        assert!(msgs("そうか……").is_empty());
        assert_eq!(msgs("そうか…"), vec!["校正：三点リーダ「…」が 1 字（ふつうは 2 字ずつ）"]);
        assert_eq!(msgs("そうか………").len(), 1);
        // 「！」「？」のあとの空き
        assert_eq!(msgs("本当？うそだ。"), vec!["校正：「？」のあとに空きがない（「？う」）"]);
        assert!(msgs("本当？　うそだ。").is_empty());
        assert!(msgs("「本当？」「え！？」").is_empty());
        assert!(msgs("本当？").is_empty());
        assert!(msgs("本当！……と言った").is_empty());
        // 注記のあとの字を見る
        assert_eq!(msgs("本当？［＃「本当」に傍点］うそ").len(), 1);
        assert!(msgs("本当？［＃「本当」に傍点］　うそ").is_empty());
        // 閉じ括弧の前の句読点
        assert_eq!(msgs("「行こう、」"), vec!["校正：閉じ括弧の前に「、」がある（「、」」）"]);
        assert_eq!(msgs("「行こう。」と言った。").len(), 1);
        assert_eq!(msgs("（注。）").len(), 1);
        assert!(msgs("「行こう」。").is_empty());
    }

    #[test]
    fn options_turn_items_off() {
        let t = "「行こう。」とそうか…本当？うそ";
        assert_eq!(msgs(t).len(), 3);
        let conf: toml::Table = "[proof]\nperiod_before_close = false\nellipsis = false\nunknown = false\n".parse().unwrap();
        let o = ProofOptions::from_config(&conf);
        assert_eq!(o.off, vec!["ellipsis".to_string(), "period_before_close".to_string()]);
        let r: Vec<String> = proofread_with(t, &o).into_iter().map(|f| f.3).collect();
        assert_eq!(r, vec!["校正：「？」のあとに空きがない（「？う」）"]);
        // 既存の項目も切れる
        let o = ProofOptions { off: vec!["brackets".into(), "dash".into()] };
        assert!(proofread_with("「よし、と―――", &o).is_empty());
    }

    #[test]
    fn quotes_over_lines() {
        // 何行にもわたる詩・手紙の引用
        assert!(msgs("「雨の朝に\n　庭へ出れば、\n\n　花が咲く……」\n　　——「庭の歌」").is_empty());
        assert!(msgs("彼は笑って、「晴れた日に\n『海』へ行く」と言った。").is_empty());
        // 頁をまたぐもの、あいだに別の会話があるものは、書き損じとみる
        assert_eq!(msgs("「雨の朝に\n\u{0C}　庭へ」").len(), 2);
        assert_eq!(msgs("「行こう\n彼は立った。\n「どこへ」\n　さあ」"),
                   vec!["校正：括弧「「」が閉じていない", "校正：閉じ括弧「」」に対応する開き括弧がない"]);
        // 連ごとに開き、最後だけで閉じる詩
        assert!(msgs("「雨の朝に\n　庭へ出れば\n\n「晴れた日に\n　海へ行く」").is_empty());
        assert_eq!(msgs("「雨の朝に\n　庭へ出れば\n\n「晴れた日」").len(), 1);
        // 種類の違う括弧は対にしない
        assert_eq!(msgs("「雨の\n　朝』").len(), 2);
    }

    #[test]
    fn period_at_the_end_of_a_quotation() {
        for t in ["彼は書いている。「雨が降っている。」庭は静かだ。", "「雨だ。傘がいる。」と言った。", "「雨の朝に\n　花が咲く。」と彼は書いた。",
                  "「雨だ。」[1]", "彼は言った。「雨だ。」ところが晴れた。", "文の終わりには「。」の字を置く。"] {
            assert!(msgs(t).is_empty(), "{} {:?}", t, msgs(t));
        }
        for t in ["「雨だ。」と言った。", "「雨だ。」［＃「雨だ」に傍点］って何。", "（雨だ。）"] { assert_eq!(msgs(t).len(), 1, "{}", t); }
    }

    #[test]
    fn marks_followed_by_symbols() {
        for t in ["なんと！——庭が", "（？〜一五五三）", "本当か？※1", "本当か？[1]そう"] { assert!(msgs(t).is_empty(), "{}", t); }
    }
}
