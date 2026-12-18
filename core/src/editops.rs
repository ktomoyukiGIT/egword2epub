//! エディタの中身（editops.py）：注記の組み立て・頁の位置・警告の位置
//! 位置は、画面の側（JavaScript）に合わせて UTF-16 で数える

use crate::convert::normalize;
use crate::py::*;
use indexmap::IndexMap;
use std::sync::LazyLock;

fn is_kanji(c: char) -> bool {
    matches!(c as u32, 0x3005 | 0x3007 | 0x303B | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
}

pub fn fullwidth(n: i64) -> String {
    n.to_string().chars().map(|c| match c.to_digit(10) { Some(d) => char::from_u32(0xFF10 + d).unwrap(), None => c }).collect()
}

/// ルビの注記。親文字が漢字だけで、直前が漢字でなければ「｜」を省く
pub fn ruby(base: &str, reading: &str, prev: &str) -> String {
    let all_kanji = !base.is_empty() && base.chars().all(is_kanji);
    let prev_kanji = prev.chars().last().map(is_kanji).unwrap_or(false);
    if all_kanji && !prev_kanji { format!("{}《{}》", base, reading) } else { format!("｜{}《{}》", base, reading) }
}

/// 行内の飾り：名前 → (後ろから付ける形の述語, 範囲の始め, 範囲の終わり)
pub fn decoration_forms(name: &str) -> Option<(String, String, String)> {
    let (post, end) = match name {
        "傍点" | "白ゴマ傍点" | "丸傍点" | "白丸傍点" | "傍線" | "二重傍線" | "鎖線" | "破線" | "波線" =>
            (format!("に{}", name), format!("{}終わり", name)),
        "黒三角傍点" | "白三角傍点" | "二重丸傍点" | "蛇の目傍点" | "ばつ傍点" => (format!("に{}", name), format!("{}終わり", name)),
        "左に傍点" | "左に傍線" => (format!("の{}", name), format!("{}終わり", name)),
        "太字" | "斜体" | "縦中横" | "罫囲み" | "大見出し" | "中見出し" | "小見出し"
        | "上付き小文字" | "下付き小文字" | "行右小書き" | "行左小書き"
        | "同行大見出し" | "同行中見出し" | "同行小見出し" | "窓大見出し" | "窓中見出し" | "窓小見出し" => (format!("は{}", name), format!("{}終わり", name)),
        "１段階小さな文字" | "２段階小さな文字" => (format!("は{}", name), "小さな文字終わり".into()),
        "１段階大きな文字" | "２段階大きな文字" => (format!("は{}", name), "大きな文字終わり".into()),
        "割り注" => (format!("は{}", name), "割り注終わり".into()),
        _ => return None,
    };
    Some((post, name.to_string(), end))
}

fn u16len(s: &str) -> usize { s.encode_utf16().count() }

/// 選んだ文字に飾りを付けた文字列と、カーソルを置く位置（UTF-16）
pub fn decorate(name: &str, selection: &str) -> (String, usize) {
    let (post, start, end) = decoration_forms(name).expect("知らない飾り");
    // 「」や《》（ルビ）などを含むと後ろから付ける形では対象を指せないので、範囲の形にする
    // 割注は範囲の形だけ（後ろから付ける形はない）
    if !selection.is_empty() && (name == "割り注" || selection.contains(['「', '」', '《', '》', '｜', '［', '］'])) {
        let t = format!("［＃{}］{}［＃{}］", start, selection, end);
        let n = u16len(&t);
        return (t, n);
    }
    if !selection.is_empty() {
        let t = format!("{}［＃「{}」{}］", selection, selection, post);
        let n = u16len(&t);
        return (t, n);
    }
    let head = format!("［＃{}］", start);
    let n = u16len(&head);
    (format!("{}［＃{}］", head, end), n)
}

/// 選んだ行を範囲の注記で囲む
pub fn block(open: &str, close: &str, selection: &str) -> (String, usize) {
    if !selection.is_empty() {
        let body = if selection.ends_with('\n') { selection.to_string() } else { format!("{}\n", selection) };
        let t = format!("{}\n{}{}\n", open, body, close);
        let n = u16len(&t);
        return (t, n);
    }
    let head = format!("{}\n", open);
    (format!("{}\n{}\n", head, close), u16len(&head))
}

pub fn indent_block(first: i64, rest: Option<i64>) -> (String, String) {
    // 一行目が 0 字（天付き）のときは「ここから改行天付き、折り返してN字下げ」
    let mut parts = vec![if first == 0 { "ここから改行天付き".to_string() } else { format!("ここから{}字下げ", fullwidth(first)) }];
    // 折り返しを指定したときは、一行目と同じ数でも省かずに書く
    if let Some(r) = rest { parts.push(format!("折り返して{}字下げ", fullwidth(r))); }
    (format!("［＃{}］", parts.join("、")), "［＃ここで字下げ終わり］".into())
}

pub fn gaiji(description: &str, code: &str) -> String {
    // 全角で書いた符号位置（Ｕ＋６３１８ など）も読む
    let half: String = code.trim().chars().map(|c| match c as u32 { 0xFF01..=0xFF5E => char::from_u32(c as u32 - 0xFEE0).unwrap(), _ => c }).collect();
    let c = half.to_uppercase().replace("U+", "");
    if c.is_empty() { format!("※［＃「{}」］", description) } else { format!("※［＃「{}」、U+{}］", description, c) }
}

pub fn figure(img: &str, caption: &str) -> String {
    let cap = caption.trim().replace('\n', "／");
    if cap.is_empty() { format!("［＃図（{}）入る］", img) } else { format!("［＃図（{}）入る：{}］", img, cap) }
}

pub fn opener(img: &str, title: &str) -> String {
    if title.trim().is_empty() { format!("［＃章扉（{}）］", img) } else { format!("［＃章扉（{}）：{}］", img, title) }
}

/// 各頁の始まりの行番号（1 から）
pub fn page_start_lines(text: &str) -> Vec<usize> {
    // CR を含むときは、改行をそろえてから数える（CR だけの改行は行の数が変わるため）
    if text.contains('\r') { return page_start_lines_slow(text); }
    // エディタでは打つたびに呼ばれるので、テキスト全体を作り直さずに行ごとに見る
    let mut starts = vec![1];
    for (i, l) in text.split('\n').enumerate() {
        let line = i + 1;
        if is_pagebreak_line(l) { starts.push(line); continue; }
        for _ in l.matches('\u{0C}') { starts.push(line); }
    }
    starts
}

/// エディタに頁の区切りを出す行（1 から）。改ページの注記や、行の終わりの改ページ記号のときは、
/// その次の行から新しい頁とみなす（注記の後で頁が改まる）。行の頭や途中の改ページ記号は、その行から
pub fn page_display_lines(text: &str) -> Vec<usize> {
    let norm;
    let text = if text.contains('\r') { norm = text.replace("\r\n", "\n").replace('\r', "\n"); norm.as_str() } else { text };
    let mut starts = vec![1];
    for (i, l) in text.split('\n').enumerate() {
        let line = i + 1;
        if is_pagebreak_line(l) { starts.push(line + 1); continue; }
        let n = l.matches('\u{0C}').count();
        if n == 0 { continue; }
        let after = l.rsplit('\u{0C}').next().unwrap_or("");
        let tail_empty = after.trim_matches(|c| c == ' ' || c == '\t' || c == '　').is_empty();
        for k in 0..n { starts.push(if k + 1 == n && tail_empty { line + 1 } else { line }); }
    }
    starts
}

/// 一行の［＃改ページ］［＃改丁］［＃改段］［＃改見開き］（前後の空白は許す）。normalize と同じ決まり
fn is_pagebreak_line(l: &str) -> bool {
    let t = l.trim_matches(|c| c == ' ' || c == '\t' || c == '　');
    matches!(t, "［＃改ページ］" | "［＃改丁］" | "［＃改段］" | "［＃改見開き］")
}

fn page_start_lines_slow(text: &str) -> Vec<usize> {
    let norm = normalize(text);
    let mut starts = vec![1];
    let mut line = 1;
    for c in norm.chars() {
        if c == '\n' { line += 1; } else if c == '\u{0C}' { starts.push(line); }
    }
    starts
}

pub fn page_of_line(starts: &[usize], line: usize) -> usize {
    let mut page = 0;
    for (i, s) in starts.iter().enumerate() { if *s <= line { page = i; } }
    page
}

/// カーソルの行から、プレビューで出すファイルと、そのファイルの中での位置（0.0〜1.0）を返す。
/// 各出力ファイルの開始行（src_lines）から引くので、改ページのない章でも、見出しで分かれた
/// 別のファイルへ移れる。位置は、そのファイルの始まりから次のファイルの始まりまでを行で割る。
/// src_lines が空のとき（古い作りの本）は、従来の頁単位の対応に切り替える。
/// line・total_lines ともに行番号（1 から）。
pub fn preview_target(src_lines: &IndexMap<String, usize>, src_pages: &IndexMap<String, usize>, starts: &[usize], total_lines: usize, line: usize) -> Option<(String, f64)> {
    if !src_lines.is_empty() {
        let mut files: Vec<(&String, usize)> = src_lines.iter().map(|(f, l)| (f, *l)).collect();
        files.sort_by_key(|(_, l)| *l);
        let mut cur: Option<(&String, usize)> = None;
        let mut next: Option<usize> = None;
        for (f, l) in &files {
            if *l <= line { cur = Some((f, *l)); } else { next = Some(*l); break; }
        }
        if let Some((file, start)) = cur {
            let end = next.unwrap_or(total_lines + 1);
            let span = end.saturating_sub(start).max(1) as f64;
            let frac = ((line.saturating_sub(start)) as f64 / span).clamp(0.0, 1.0);
            return Some((file.clone(), frac));
        }
    }
    let page = page_of_line(starts, line);
    let file = file_for_page(src_pages, page)?;
    let start = starts.get(page).copied().unwrap_or(1);
    let end = starts.get(page + 1).copied().unwrap_or(total_lines + 1);
    let span = end.saturating_sub(start).max(1) as f64;
    let frac = ((line.saturating_sub(start)) as f64 / span).clamp(0.0, 1.0);
    Some((file, frac))
}

/// その頁から作った出力ファイル。なければ前の頁のもの
pub fn file_for_page(src_pages: &IndexMap<String, usize>, page: usize) -> Option<String> {
    let mut names: Vec<&String> = src_pages.keys().collect();
    names.sort();
    let mut best: Option<&String> = None;
    for f in names {
        let p = src_pages[f];
        if p == page { return Some(f.clone()); }
        if p < page && best.map(|b| src_pages[b] <= p).unwrap_or(true) { best = Some(f); }
    }
    best.cloned()
}

static NEEDLES: LazyLock<Vec<Rx>> = LazyLock::new(|| vec![
    Rx::new("「([^「」]+)」"), Rx::new("(［＃[^］]+］)"), Rx::new("注 (\\S+) を"), Rx::new("：(\\S+)$"),
]);

/// 警告の場所を (行, 列の始め, 列の終わり) で返す（列は UTF-16）。列が分からなければ (行, 0, 0)
pub fn locate_warning(text: &str, src_pages: &IndexMap<String, usize>, file: &str, msg: &str) -> Option<(usize, usize, usize)> {
    WarningLocator::new(text).locate(src_pages, file, msg)
}

/// 警告の場所を探す道具。行と頁の始まりを一度だけ数えておき、警告がたくさんあっても速く引けるようにする
pub struct WarningLocator<'t> {
    lines: Vec<&'t str>,
    starts: Vec<usize>,
}

impl<'t> WarningLocator<'t> {
    pub fn new(text: &'t str) -> Self {
        WarningLocator { lines: text.split('\n').collect(), starts: page_start_lines(text) }
    }

    /// 警告の場所を (行, 列の始め, 列の終わり) で返す（列は UTF-16）。列が分からなければ (行, 0, 0)
    pub fn locate(&self, src_pages: &IndexMap<String, usize>, file: &str, msg: &str) -> Option<(usize, usize, usize)> {
        let page = *src_pages.get(file)?;
        let lines = &self.lines;
        let first = *self.starts.get(page)?;
        let last = if page + 1 < self.starts.len() { self.starts[page + 1] - 1 } else { lines.len() };
        for rx in NEEDLES.iter() {
            for m in rx.finditer(msg) {
                let mut needle = g(&m, 1).unwrap().trim().to_string();
                if needle.contains('…') { needle = needle.split('…').next().unwrap().to_string(); }
                if needle.is_empty() { continue; }
                for ln in first..=last.max(first) {
                    if ln == 0 || ln > lines.len() { continue; }
                    if let Some(col) = lines[ln - 1].find(&needle) {
                        let a = u16len(&lines[ln - 1][..col]);
                        return Some((ln, a, a + u16len(&needle)));
                    }
                }
            }
        }
        Some((first, 0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_starts_fast_same_as_slow() {
        for t in ["", "a", "a\u{0C}b", "a\n［＃改ページ］\nb", "a\n　［＃改丁］ \nb\u{0C}\u{0C}c\n［＃改段］x\n［＃改見開き］",
                  "\u{0C}\n\u{0C}", "x［＃改ページ］\n［＃改ページ］"] {
            assert_eq!(page_start_lines(t), page_start_lines_slow(t), "{:?}", t);
        }
    }
}

// ---------------------------------------------------------------- 目次の横欄・プレビューから原稿へ

/// 目次の横欄に出す項目：(段階, 題名, 行)。段階 0 は章（章扉・章）、1〜3 は大・中・小見出し。
/// 行は 1 から数える
pub fn outline(text: &str) -> Vec<(i64, String, usize)> {
    use crate::basics::{heading_of_line, level_of, plain_title, BLOCK_HEAD_END_RE, BLOCK_HEAD_START_RE, OPENER_RE, SECTION_RE};
    let mut out = Vec::new();
    let mut block: Option<(i64, usize, String)> = None;
    for (i, raw) in text.split('\n').enumerate() {
        let n = i + 1;
        let line = py_strip(raw.trim_matches(|c| c == '\r' || c == '\u{0C}'));
        if let Some((lv, at, mut acc)) = block.take() {
            if let Some(m) = BLOCK_HEAD_END_RE.search(line) {
                acc.push_str(&line[..start(&m)]);
                out.push((lv, plain_title(&acc), at));
            } else {
                if !acc.is_empty() && !line.is_empty() { acc.push('　'); }
                acc.push_str(line);
                block = Some((lv, at, acc));
            }
            continue;
        }
        // 注記のない行（ほとんどの行）は正規表現にかけない
        if !line.contains("［＃") { continue; }
        if let Some(m) = OPENER_RE.search(line) {
            let t = g(&m, 2).map(plain_title).unwrap_or_default();
            out.push((0, if t.is_empty() { format!("（章扉：{}）", g(&m, 1).unwrap_or("")) } else { t }, n));
        } else if let Some(m) = SECTION_RE.search(line) {
            out.push((0, plain_title(g(&m, 1).unwrap_or("")), n));
        } else if let Some((lv, t)) = heading_of_line(line) {
            out.push((lv, plain_title(&t), n));
        } else if let Some(m) = BLOCK_HEAD_START_RE.search(line) {
            let lv = level_of(g(&m, 1).unwrap());
            let rest = &line[end(&m)..];
            if let Some(e) = BLOCK_HEAD_END_RE.search(rest) {
                out.push((lv, plain_title(&rest[..start(&e)]), n));
            } else {
                block = Some((lv, n, rest.to_string()));
            }
        }
    }
    out.retain(|(_, t, _)| !t.is_empty());
    out
}

/// 一行を、プレビューに出る文字だけにする。出た文字ごとに、元の行での位置（UTF-16）を添える。
/// 注記［＃…］・ルビの読み《…》・｜・外字の※を除く
fn visible_chars(line: &str) -> Vec<(char, usize)> {
    let cs: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut i = 0;
    let skip_to = |i: usize, close: char| -> usize {
        let mut j = i;
        while j < cs.len() && cs[j] != close { j += 1; }
        (j + 1).min(cs.len())
    };
    while i < cs.len() {
        let c = cs[i];
        let next = cs.get(i + 1).copied();
        let j = if c == '［' && next == Some('＃') { skip_to(i, '］') }
            else if c == '※' && next == Some('［') && cs.get(i + 2) == Some(&'＃') { i + 1 }
            else if c == '《' && next == Some('《') { i + 2 }
            else if c == '》' && next == Some('》') { i + 2 }
            else if c == '《' { skip_to(i, '》') }
            else if c == '｜' || c.is_whitespace() { i + 1 }
            else { out.push((c, pos)); i + 1 };
        for k in i..j { pos += cs[k].len_utf16(); }
        i = j;
    }
    out
}

/// プレビューを原稿のカーソルに合わせる手がかり。カーソルの行（見える文字がなければ、前の行）の
/// 見える文字（注記・ルビの読み・空白を除く）の、先頭と末尾の数文字。見つからなければ空
pub fn line_needles(text: &str, line: usize) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut n = line.min(lines.len());
    while n >= 1 && line - n <= 50 {
        let v: Vec<char> = visible_chars(lines[n - 1]).into_iter().map(|x| x.0).collect();
        if !v.is_empty() {
            let k = v.len().min(10);
            let head: String = v[..k].iter().collect();
            let tail: String = v[v.len() - k..].iter().collect();
            return if head == tail { vec![head] } else { vec![head, tail] };
        }
        n -= 1;
    }
    Vec::new()
}

/// カーソルのある所の見える文字：[カーソルの後ろの数文字, 前の数文字]。col は行の中の位置（UTF-16）。
/// プレビューの段落の中で、カーソルの所を探すのに使う
pub fn cursor_needles(text: &str, line: usize, col: usize) -> Vec<String> {
    let Some(l) = text.split('\n').nth(line.saturating_sub(1)) else { return Vec::new() };
    let v = visible_chars(l);
    let k = v.iter().position(|x| x.1 >= col).unwrap_or(v.len());
    let after: String = v[k..(k + 6).min(v.len())].iter().map(|x| x.0).collect();
    let before: String = v[k.saturating_sub(6)..k].iter().map(|x| x.0).collect();
    vec![after, before]
}

/// プレビューで押した文字（needle：押した所から後ろの数文字）が、原稿のどこにあるか。
/// from〜to 行（1 から、to は含まない）の中を探し、(行, 列（UTF-16）) を返す。
/// 見つからなければ、needle を短くしてもう一度探す
pub fn source_position(text: &str, from: usize, to: usize, needle: &str) -> Option<(usize, usize)> {
    let lines: Vec<&str> = text.split('\n').collect();
    let want: Vec<char> = needle.chars().filter(|c| !c.is_whitespace()).collect();
    if want.is_empty() { return None; }
    let from = from.max(1);
    let to = to.min(lines.len() + 1).max(from);
    let vis: Vec<(usize, Vec<(char, usize)>)> = (from..to).map(|n| (n, visible_chars(lines[n - 1]))).collect();
    let mut len = want.len().min(12);
    while len >= 1 {
        let w = &want[..len];
        for (n, v) in &vis {
            if v.len() < len { continue; }
            if let Some(k) = (0..=v.len() - len).find(|&k| v[k..k + len].iter().map(|x| x.0).eq(w.iter().copied())) {
                return Some((*n, v[k].1));
            }
        }
        if len <= 2 { break; }
        len = (len / 2).max(2);
    }
    None
}

#[cfg(test)]
mod outline_tests {
    use super::*;

    #[test]
    fn needles_skip_annotations_and_blank_lines() {
        let t = "朝の庭［＃「朝の庭」は中見出し］\n\n　紫陽花《あじさい》が咲いた。雨上がりの庭は静かだ。\n［＃改ページ］";
        assert_eq!(line_needles(t, 1), vec!["朝の庭"]);
        assert_eq!(line_needles(t, 3), vec!["紫陽花が咲いた。雨上", "上がりの庭は静かだ。"]);
        // 中身のない行は前の行
        assert_eq!(line_needles(t, 4), line_needles(t, 3));
        assert_eq!(line_needles(t, 2), vec!["朝の庭"]);
    }

    #[test]
    fn cursor_needles_around_the_cursor() {
        let t = "　紫陽花《あじさい》が咲いた。雨上がりの庭。";
        // 「が」の前（UTF-16 で 10。全角空白・紫陽花・《あじさい》の後ろ）
        assert_eq!(cursor_needles(t, 1, 10), vec!["が咲いた。雨", "紫陽花"]);
        assert_eq!(cursor_needles(t, 1, 0), vec!["紫陽花が咲い", ""]);
        assert_eq!(cursor_needles(t, 1, 99), vec!["", "上がりの庭。"]);
    }

    #[test]
    fn page_marks_after_breaks() {
        assert_eq!(page_display_lines("a\n［＃改ページ］\nb"), vec![1, 3]);
        assert_eq!(page_display_lines("a\u{0C}\nb\n\u{0C}c"), vec![1, 2, 3]);
        assert_eq!(page_display_lines("a\r\n［＃改丁］\r\nb"), vec![1, 3]);
    }

    #[test]
    fn outline_finds_chapters_and_headings() {
        let t = "［＃章：はじめに］\n本文\n［＃大見出し］第一章［＃大見出し終わり］\n見出し《みだし》［＃「見出し」は中見出し］\n\
                 ［＃ここから小見出し］\n長い\n見出し\n［＃ここで小見出し終わり］\n［＃章扉（a.png）：補遺］";
        let o = outline(t);
        assert_eq!(o, vec![(0, "はじめに".into(), 1), (1, "第一章".into(), 3), (2, "見出し".into(), 4),
                           (3, "長い　見出し".into(), 5), (0, "補遺".into(), 9)]);
    }

    #[test]
    fn source_position_skips_annotations() {
        let t = "一行目\n｜吾輩《わがはい》は猫［＃「猫」に傍点］である。\n三行目";
        assert_eq!(source_position(t, 1, 4, "は猫である"), Some((2, 9)));
        assert_eq!(source_position(t, 1, 4, "吾輩は"), Some((2, 1)));
        assert_eq!(source_position(t, 3, 4, "吾輩は"), None);
    }
}
