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
        "太字" | "斜体" | "縦中横" | "罫囲み" | "大見出し" | "中見出し" | "小見出し" => (format!("は{}", name), format!("{}終わり", name)),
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

pub fn separator(style: &str) -> String {
    // SoraEPUB・tomBinder と同じ「、」で区切る形で入れる（（…）の形も読める）
    if style.is_empty() { "［＃区切り線］".into() } else { format!("［＃区切り線、{}］", style) }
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
