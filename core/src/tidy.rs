//! egword の書き出しを整える手助け：目次の頁から章を付ける・ルビの範囲を確かめる・《…》を誌名とルビに仕分ける。
//! ここでは候補を出すだけで、テキストは書き換えない。位置は、画面に合わせて頭からの UTF-16 の数。
//! 改行は \n にそろえてあるものとする

use crate::basics::{is_kanji, is_variation_selector, SECTION_RE};
use crate::py::*;
use serde::Serialize;
use std::sync::LazyLock;

/// バイトの位置を UTF-16 の位置に直す（前から順に尋ねる）
struct Utf16<'a> { text: &'a str, byte: usize, at: usize }
impl<'a> Utf16<'a> {
    fn new(text: &'a str) -> Self { Utf16 { text, byte: 0, at: 0 } }
    fn pos(&mut self, byte: usize) -> usize {
        if byte < self.byte { self.byte = 0; self.at = 0; }
        self.at += self.text[self.byte..byte].encode_utf16().count();
        self.byte = byte;
        self.at
    }
}

fn line_of(text: &str, byte: usize) -> usize { text[..byte].matches('\n').count() + 1 }

// ---------------------------------------------------------------- 目次の頁から章を付ける

/// 章の始まりになりうる頁
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PageStart { pub at: usize, pub line: usize, pub head: String }

/// 目次の項目と、推定した頁（pages の番号）。why は推定の根拠：title（同じ題がある）・notes（注の並びの次）・guess（頁の数から）・done（もう章がある）
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Chapter { pub title: String, pub page: Option<usize>, pub why: &'static str }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct ChapterPlan {
    pub chapters: Vec<Chapter>,
    pub pages: Vec<PageStart>,
    /// 目次の頁の項目の範囲（［＃目次］に差し替える所）
    pub toc: Option<(usize, usize)>,
}

static BREAK_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("\u{0C}|(?m:^[ \\t　]*［＃改(?:ページ|丁|段|見開き)］[ \\t　]*$)"));
/// 目次の一行：題、つなぎ（タブ・点線・空き）、頁の番号
static TOC_ENTRY_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(.*?[^\\t 　.．…‥・])[\\t 　.．…‥・]*[\\t.．…‥・　][\\t 　.．…‥・]*([0-9０-９]+)"));
static GAP_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("[\\t 　]+"));
static NOTE_START_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(?m)^(?:[※＊*注][0-9０-９]+|[\\[［]?[0-9０-９]+[\\]］])[ 　]"));

struct RawPage<'a> { start: usize, text: &'a str }

fn raw_pages(text: &str) -> Vec<RawPage<'_>> {
    let mut out = Vec::new();
    let mut pos = 0;
    for m in BREAK_RE.finditer(text) {
        out.push(RawPage { start: pos, text: &text[pos..start(&m)] });
        pos = end(&m);
    }
    out.push(RawPage { start: pos, text: &text[pos..] });
    out
}

/// 比べるための題（空きを除く）
fn squash(s: &str) -> String { s.chars().filter(|c| !c.is_whitespace()).collect() }

struct TocEntry { title: String, leaf: String, number: f64 }

/// 目次の頁を読む。返り値は項目と、項目の範囲（バイト）
fn read_toc(p: &RawPage) -> Option<(Vec<TocEntry>, usize, usize)> {
    let mut entries: Vec<TocEntry> = Vec::new();
    let mut group: Option<(String, usize)> = None;
    let (mut from, mut to) = (None, p.start);
    let mut at = p.start;
    let mut first = true;
    for l in p.text.split('\n') {
        let line_start = at;
        at += l.len() + 1;
        let s = py_strip(l);
        if s.is_empty() { continue; }
        if first {
            if squash(s) != "目次" { return None; }
            first = false;
            continue;
        }
        let indent = l.chars().take_while(|c| matches!(c, ' ' | '　' | '\t')).count();
        let clean = |t: &str| GAP_RE.sub(py_strip(t), "　").replace(['［', '］', '／'], "・");
        if let Some(m) = TOC_ENTRY_RE.fullmatch(s) {
            let leaf = clean(g(&m, 1).unwrap());
            if group.as_ref().is_some_and(|(_, i)| indent <= *i) { group = None; }
            let title = match &group { Some((n, _)) => format!("{}／{}", n, leaf), None => leaf.clone() };
            entries.push(TocEntry { title, leaf, number: num(g(&m, 2).unwrap()) as f64 });
        } else {
            // 番号のない行は、下げて続く項目のまとまりの名
            group = Some((clean(s), indent));
        }
        from.get_or_insert(line_start);
        to = line_start + l.len();
    }
    (!entries.is_empty()).then(|| (entries, from.unwrap(), to))
}

/// 目次の頁を読み、それぞれの項目がどの頁から始まるかを推定する
pub fn chapter_plan(text: &str) -> ChapterPlan {
    let raw = raw_pages(text);
    let Some((ti, (entries, from, to))) = raw.iter().enumerate().find_map(|(i, p)| read_toc(p).map(|t| (i, t))) else {
        return ChapterPlan::default();
    };
    let mut u = Utf16::new(text);
    let toc = Some((u.pos(from), u.pos(to)));

    // 候補の頁。位置は、一行 40 字とみた行の数で測る
    struct Cand { page: PageStart, rows: f64, notes_before: bool, key: String, done: Option<String> }
    let mut cands: Vec<Cand> = Vec::new();
    let (mut rows, mut after_notes) = (0.0, false);
    let mut u = Utf16::new(text);
    for (i, p) in raw.iter().enumerate() {
        let has_notes = NOTE_START_RE.search(p.text).is_some();
        let head = p.text.split('\n').find(|l| !py_strip(l).is_empty());
        if let (Some(h), true) = (head, i != ti) {
            // 本文から始まる頁だけ（注の並びだけの頁は除く）
            let before = NOTE_START_RE.search(p.text).map(|m| py_strip(&p.text[..start(&m)]).to_string());
            let only_notes = before.is_some_and(|b| b.is_empty() || (!b.contains('\n') && is_note_heading(&b)));
            if !only_notes {
                let at = p.start + (h.as_ptr() as usize - p.text.as_ptr() as usize);
                let s = py_strip(h);
                cands.push(Cand {
                    page: PageStart { at: u.pos(at), line: line_of(text, at), head: prefix_chars(s, 24).to_string() },
                    rows, notes_before: after_notes, key: squash(s),
                    done: SECTION_RE.fullmatch(s).map(|m| squash(g(&m, 1).unwrap())),
                });
                after_notes = false;
            }
        }
        if has_notes { after_notes = true; }
        rows += p.text.split('\n').map(|l| (l.chars().count() as f64 / 40.0).ceil().max(1.0)).sum::<f64>();
    }

    // 一頁あたりの行の数を、目次の番号の幅から見積もる
    let span = entries.last().unwrap().number - entries[0].number;
    let per_page = if span > 0.0 { rows / span } else { 0.0 };
    let n = cands.len();
    let mut why = vec![vec![("guess", 40.0); n]; entries.len()];
    for (i, e) in entries.iter().enumerate() {
        for (j, c) in cands.iter().enumerate() {
            let leaf = squash(&e.leaf);
            if c.done.as_deref().is_some_and(|d| d == squash(&e.title) || d.ends_with(&format!("／{}", leaf)) || d == leaf) { why[i][j] = ("done", -1000.0); }
            else if c.key == leaf { why[i][j] = ("title", -500.0); }
            else if c.done.is_some() { why[i][j] = ("guess", 400.0); }
            else if c.notes_before { why[i][j] = ("notes", 0.0); }
        }
    }
    // 順番を保って割り当てる：前の項目からの行の数が、目次の番号の差に近いものを選ぶ（動的計画法）
    let mut chapters: Vec<Chapter> = entries.iter().map(|e| Chapter { title: e.title.clone(), page: None, why: "none" }).collect();
    if n >= entries.len() {
        let inf = f64::INFINITY;
        let mut cost: Vec<f64> = (0..n).map(|j| why[0][j].1).collect();
        let mut back: Vec<Vec<usize>> = vec![vec![0; n]];
        for i in 1..entries.len() {
            let want = (entries[i].number - entries[i - 1].number).max(0.0);
            let mut next = vec![inf; n];
            let mut from = vec![0; n];
            for j in i..n {
                for k in (i - 1)..j {
                    if cost[k] == inf { continue; }
                    let gap = if per_page > 0.0 { ((cands[j].rows - cands[k].rows) / per_page - want).abs() } else { 0.0 };
                    let c = cost[k] + gap + why[i][j].1;
                    if c < next[j] { next[j] = c; from[j] = k; }
                }
            }
            cost = next;
            back.push(from);
        }
        if let Some(mut j) = (0..n).filter(|&j| cost[j] < inf).min_by(|a, b| cost[*a].total_cmp(&cost[*b])) {
            for i in (0..entries.len()).rev() {
                chapters[i].page = Some(j);
                chapters[i].why = why[i][j].0;
                j = back[i][j];
            }
        }
    }
    ChapterPlan { chapters, pages: cands.into_iter().map(|c| c.page).collect(), toc }
}

/// 「＊訳注」「注」「原注」など、注の並びの見出しだけの行か
pub fn is_note_heading(s: &str) -> bool {
    static RE: LazyLock<Rx> = LazyLock::new(|| Rx::new(
        "[＊*※◆◇■□●○・【〔［\\[\\s]*(?:(?:原|訳|訳者|原著者|著者|編|編者|校|脚|補|後|巻末|章末|文末)?[\\s]*(?:注|註)(?:記|釈)?|(?:注|註)(?:記|釈)?一覧)[】〕］\\]\\s]*"));
    RE.is_full(s)
}

// ---------------------------------------------------------------- ルビの範囲

/// 熟語の一部だけに付いていたかもしれないルビ。at は熟語の始まり、keep は推定した親文字の字数（後ろから）
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct RubyRange { pub at: usize, pub line: usize, pub base: Vec<String>, pub reading: String, pub keep: usize, pub before: String, pub after: String }

/// よみを、漢字一字ぶんの音らしいまとまりに分けた数（しょう・ちん → 2、き・か → 2）
fn reading_units(rt: &str) -> usize {
    let c: Vec<char> = rt.chars().collect();
    let (mut i, mut n) = (0, 0);
    while i < c.len() {
        n += 1;
        i += 1;
        while i < c.len() && "ぁぃぅぇぉゃゅょゎ".contains(c[i]) { i += 1; }
        if i < c.len() && "ういんくきつちっー".contains(c[i]) { i += 1; }
    }
    n
}

/// ｜のないルビのうち、よみ（ひらがな）が漢字の数に足りないもの。カタカナのよみは外来語が多く、数では分からないので見ない。
/// egword は範囲を書き出さないので、漢字の続き全体に付いてしまう
pub fn ruby_ranges(text: &str) -> Vec<RubyRange> {
    static RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("《([ぁ-ゖー]+)》"));
    let mut u = Utf16::new(text);
    let mut out = Vec::new();
    for m in RE.finditer(text) {
        let head = &text[..start(&m)];
        let mut at = head.len();
        // 漢字ごとの切れ目（異体字を選ぶ符号は前の字に付ける）
        let mut base: Vec<String> = Vec::new();
        let mut tail = String::new();
        for c in head.chars().rev() {
            if is_variation_selector(c) { tail.insert(0, c); at -= c.len_utf8(); continue; }
            if !is_kanji(c) { break; }
            at -= c.len_utf8();
            base.insert(0, format!("{}{}", c, std::mem::take(&mut tail)));
        }
        let (n, rt) = (base.len(), g(&m, 1).unwrap());
        if n < 2 || text[..at].ends_with('｜') { continue; }
        let units = reading_units(rt);
        // 二字の熟語は、よみが一字のときだけ（今日《きょう》などを避ける）
        if units >= n || (n == 2 && rt.chars().count() > 1) { continue; }
        let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let rest = &text[end(&m)..];
        let rest = &rest[..rest.find('\n').unwrap_or(rest.len())];
        out.push(RubyRange { at: u.pos(at), line: line_of(text, at), reading: rt.to_string(), keep: units, base,
                             before: suffix_chars(&text[line_start..at], 10).to_string(), after: prefix_chars(rest, 8).to_string() });
    }
    out
}

// ---------------------------------------------------------------- 《…》の仕分け

/// 《…》の現れる所。at は《の位置。base は推定した親文字（なければ空）、kanji は直前が漢字で、いまはルビになる所、
/// name は誌名らしいか（漢字の直後では、雑誌《…》・文芸誌《…》のような所だけ）
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BracketUse { pub at: usize, pub line: usize, pub before: String, pub base: String, pub kanji: bool, pub name: bool }

/// 同じ《…》のまとまり。ruby は、ルビらしいとみたか
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BracketGroup { pub name: String, pub ruby: bool, pub uses: Vec<BracketUse> }

/// 親文字の推定：英数字の続き・カタカナの続き・漢字に始まり送り仮名の続く語
fn guess_base(before: &str) -> &str {
    let run = |s: &str, f: &dyn Fn(char) -> bool| s.trim_end_matches(f).len();
    let latin = |c: char| c.is_ascii_alphanumeric() || matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ' | '０'..='９');
    let kata = |c: char| matches!(c, 'ァ'..='ヺ' | 'ー');
    let hira = |c: char| matches!(c, 'ぁ'..='ゖ' | 'ゝ' | 'ゞ');
    let kanji = |c: char| is_kanji(c) || is_variation_selector(c);
    let Some(last) = before.chars().last() else { return "" };
    if latin(last) { return &before[run(before, &latin)..]; }
    if kata(last) { return &before[run(before, &kata)..]; }
    if hira(last) { let k = run(before, &hira); return &before[run(&before[..k], &kanji)..]; }
    ""
}

/// 誌名の前に来やすい字か（助詞・句読点・括弧・行の頭）
fn before_name(before: &str) -> bool {
    if before.ends_with("もの") { return false; }
    match before.chars().last() {
        None => true,
        Some(c) => "はがをにのとやもで".contains(c) || !(c.is_alphanumeric() || c == 'ー'),
    }
}

/// ルビにも誌名（《《…》》）にもなっていない《…》を、中の文字ごとにまとめる。
/// 同じ名が漢字の直後にもあれば（雑誌《…》）、知らないうちにルビになっているので、それも加える
pub fn brackets(text: &str) -> Vec<BracketGroup> {
    // 注記の中と、もう決まっているもの（《《…》》、｜X《…》）は先に読み飛ばす
    static RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("［＃[^］]*］|《《[^》]*》》|｜[^｜《\\n]+《[^《》\\n]*》|《([^《》\\n]+)》"));
    let mut u = Utf16::new(text);
    let mut groups: indexmap::IndexMap<String, BracketGroup> = indexmap::IndexMap::new();
    for m in RE.finditer(text) {
        let Some(name) = g(&m, 1) else { continue };
        if name.contains('﹅') || py_strip(name).is_empty() { continue; }
        let s = start(&m);
        let line_start = text[..s].rfind(['\n', '\u{0C}']).map_or(0, |i| i + 1);
        let before = &text[line_start..s];
        let kanji = before.chars().last().is_some_and(|c| is_kanji(c) || is_variation_selector(c));
        groups.entry(name.to_string()).or_insert_with(|| BracketGroup { name: name.into(), ruby: false, uses: vec![] })
            .uses.push(BracketUse { at: u.pos(s), line: line_of(text, s), before: suffix_chars(before, 16).to_string(),
                                    base: guess_base(before).to_string(), kanji,
                                    name: if kanji { before.ends_with(['誌', '紙', '刊']) } else { before_name(before) } });
    }
    let mut out: Vec<BracketGroup> = groups.into_values().filter(|x| x.uses.iter().any(|y| !y.kanji)).collect();
    for x in &mut out {
        let latin = x.name.chars().all(|c| c.is_ascii_lowercase() || c == ' ');
        x.ruby = latin || !x.uses.iter().any(|y| !y.kanji && y.name);
    }
    out
}

/// ルビの範囲を校正の指摘として出すための、怪しいルビの行と列（UTF-16）
pub fn ruby_range_in_line(line: &str) -> Vec<(usize, usize, String)> {
    ruby_ranges(line).into_iter().map(|r| {
        let word = r.base.concat();
        let len = word.encode_utf16().count() + r.reading.encode_utf16().count() + 2;
        (r.at, r.at + len, format!("校正：ルビの範囲が広すぎるかもしれない「{}《{}》」（一部だけなら「｜」で範囲を示す）", word, r.reading))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice(t: &str, at: usize) -> String { String::from_utf16(&t.encode_utf16().skip(at).collect::<Vec<_>>()).unwrap() }

    #[test]
    fn chapters_from_the_toc_page() {
        let body = |k: &str| format!("　{}の話。\n{}", k, "本文が続く。\n".repeat(30));
        let t = format!("雨の本\n\u{0C}序\n\n　はじめに。\n\u{0C}目　次\n\n　　序\t.\t.\t2\n第一章\t\t朝の庭\t.\t.\t5\n第二章\t\t昼の庭\t.\t6\n補遺\n　　年譜\t.\t8\n\nあとがき\t.\t9\n\u{0C}凡例\n\n　短い。\n\u{0C}{}\u{0C}＊訳注\n※1 注。\n\u{0C}{}\u{0C}＊訳注\n[1] 注。\n\u{0C}\u{0C}{}\u{0C}＊訳注\n[1] 注。\n\u{0C}{}",
            body("朝"), body("昼"), body("年"), body("後"));
        let p = chapter_plan(&t);
        let got: Vec<(&str, &str, &str)> = p.chapters.iter().map(|c| (c.title.as_str(), p.pages[c.page.unwrap()].head.as_str(), c.why)).collect();
        assert_eq!(got, vec![("序", "序", "title"), ("第一章　朝の庭", "朝の話。", "guess"), ("第二章　昼の庭", "昼の話。", "notes"),
                             ("補遺／年譜", "年の話。", "notes"), ("あとがき", "後の話。", "notes")]);
        let c = &p.pages[p.chapters[1].page.unwrap()];
        assert!(slice(&t, c.at).starts_with("　朝の話"));
        let (a, b) = p.toc.unwrap();
        assert!(slice(&t, a).starts_with("　　序\t") && slice(&t, b).starts_with("\n\u{0C}凡例"));
        assert_eq!(chapter_plan("目次のない\n本文"), ChapterPlan::default());
    }

    #[test]
    fn note_headings() {
        for s in ["＊訳注", "注", "原注", "【註】", "訳者注"] { assert!(is_note_heading(s), "{}", s); }
        for s in ["注意", "＊", "注文の多い", "[1] 注"] { assert!(!is_note_heading(s), "{}", s); }
    }

    #[test]
    fn ruby_ranges_that_look_too_wide() {
        let found = |t: &str| ruby_ranges(t).into_iter().map(|r| (r.base.concat(), r.keep)).collect::<Vec<_>>();
        assert_eq!(found("𠮷は意気消沈《しょうちん》し、見栄《ば》えと独立自尊《じそん》"),
                   vec![("意気消沈".into(), 2), ("見栄".into(), 1), ("独立自尊".into(), 2)]);
        for t in ["今日《きょう》", "紫陽花《あじさい》", "意気｜消沈《しょうちん》", "｜意気消沈《しょうちん》", "庭《にわ》", "百日紅《さるすべり》"] {
            assert!(found(t).is_empty(), "{}", t);
        }
        assert!(slice("𠮷は意気消沈《しょうちん》", ruby_ranges("𠮷は意気消沈《しょうちん》")[0].at).starts_with("意気"));
    }

    #[test]
    fn brackets_are_grouped() {
        let t = "人を驚かせる《サプライズ》。彼は《庭園》に書き、雑誌《庭園》を出した。Ｎ《ニュー》《《決まり》》｜もう《ルビ》［＃「《庭園》」に傍点］しとしと《﹅﹅﹅﹅》";
        let b = brackets(t);
        let got: Vec<(&str, bool, usize)> = b.iter().map(|x| (x.name.as_str(), x.ruby, x.uses.len())).collect();
        assert_eq!(got, vec![("サプライズ", true, 1), ("庭園", false, 2), ("ニュー", true, 1)]);
        assert_eq!(b[0].uses[0].base, "驚かせる");
        assert_eq!(b[2].uses[0].base, "Ｎ");
        assert!(b[1].uses[1].kanji);
        assert!(slice(t, b[1].uses[1].at).starts_with("《庭園》を"));
    }
}
