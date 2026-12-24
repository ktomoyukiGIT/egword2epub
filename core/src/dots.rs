//! egword が書き出す傍点（文字の後ろの《﹅﹅﹅》）の扱い

use crate::basics::{is_kanji, is_variation_selector};
use crate::editops::decorate;
use crate::py::*;
use std::sync::LazyLock;

static DOTS_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("《(﹅+)》"));
/// 注の行の頭の番号（※1・[1]・1]・注1 と、後ろの空き一つ）
static NOTE_LABEL_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(?:[※＊*注][0-9０-９]+|[\\[［]?[0-9０-９]+[\\]］])[ 　]?"));
/// 字として数えないもの（ルビのよみ・注記・｜）。外字と注の参照は、数えられないので別に見る
static TOKEN_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new(
    "(?P<stop>\\x{0C}|※［＃[^］]*］|《《[^》]*》》|[※＊*注][0-9０-９]+|[\\[［]?[0-9０-９]+[\\]］])|(?P<skip>《[^《》]*》|［＃[^］]*］|｜)"));

/// egword は、注の本文の一番初めに傍点があると、﹅ を注の番号の字数だけ多く書き出す
/// （「[8] ほら《﹅﹅﹅﹅﹅﹅》話」）。番号の分を除いて返す。label は番号の字数、first は番号を除いた一行目
pub fn trim_note_dots(first: &str, label: usize) -> String {
    let Some(m) = DOTS_RE.search(first) else { return first.to_string() };
    let base = &first[..start(&m)];
    let n = base.chars().count();
    if n == 0 || base.contains(['《', '》', '｜', '［', '］']) || g(&m, 1).unwrap().chars().count() != n + label {
        return first.to_string();
    }
    format!("{}《{}》{}", base, "﹅".repeat(n), &first[end(&m)..])
}

/// ルビの形の傍点を、すべて傍点の注記（［＃「X」に傍点］）に直す。
/// 返り値は（直したテキスト, 直した数, 直せずに残した数）。改行と改ページ記号はそのまま
pub fn dots_to_annotations(text: &str) -> (String, usize, usize) {
    let (mut done, mut left) = (0, 0);
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 { out.push('\n'); }
        if line.contains("《﹅") { convert_line(line, &mut out, &mut done, &mut left); } else { out.push_str(line); }
    }
    (out, done, left)
}

fn convert_line(line: &str, out: &mut String, done: &mut usize, left: &mut usize) {
    // 行の頭の改ページ記号は字に数えない
    let body = line.trim_start_matches('\u{0C}');
    out.push_str(&line[..line.len() - body.len()]);
    let label = NOTE_LABEL_RE.match_(body).map(|m| end(&m)).unwrap_or(0);
    out.push_str(&body[..label]);
    let rest = trim_note_dots(&body[label..], body[..label].chars().count());

    let mut pos = 0;
    for m in DOTS_RE.finditer(&rest) {
        let before = &rest[pos..start(&m)];
        match base_start(before, g(&m, 1).unwrap().chars().count()) {
            Some(b) => {
                out.push_str(before[..b].strip_suffix('｜').unwrap_or(&before[..b]));
                out.push_str(&decorate("傍点", &before[b..]).0);
                *done += 1;
            }
            None => {
                out.push_str(before);
                out.push_str(&rest[start(&m)..end(&m)]);
                *left += 1;
            }
        }
        pos = end(&m);
    }
    out.push_str(&rest[pos..]);
}

/// 傍点の付く文字の始まり（before の中の位置）。変換の結果が変わるおそれのあるときは None
fn base_start(before: &str, n: usize) -> Option<usize> {
    // ｜X《﹅》 は、﹅ の数によらず X の全体に付く
    if let Some(i) = before.rfind('｜') {
        let x = &before[i + '｜'.len_utf8()..];
        if !x.is_empty() && !x.contains('《') { return (!x.contains('［')).then_some(i + '｜'.len_utf8()); }
    }
    // 見える字の位置を並べ、後ろから n 字を取る
    let mut seen: Vec<usize> = Vec::new();
    let mut pos = 0;
    let mut push = |from: usize, to: usize| seen.extend(before[from..to].char_indices().map(|(i, _)| from + i));
    let mut stops: Vec<usize> = Vec::new();   // 外字・注の参照（またげない）
    for t in TOKEN_RE.finditer(before) {
        push(pos, start(&t));
        pos = end(&t);
        if has(&t, "stop") { stops.push(pos); }
    }
    push(pos, before.len());
    let at = *seen.get(seen.len().checked_sub(n)?)?;
    if stops.iter().any(|&s| s > at) { return None; }
    let base = &before[at..];
    // 注記をまたぐと、範囲が入れ子にならないことがある
    if base.contains("［＃") { return None; }
    // ルビの親文字の途中から始まると、ルビの付く範囲が変わる
    let kanji = |c: char| is_kanji(c) || is_variation_selector(c);
    if let Some(r) = base.find('《') {
        let own = &base[..r];
        let bar = before[..at].rfind('｜').is_some_and(|i| !before[i..at].contains('《'));
        if bar || (own.chars().all(kanji) && before[..at].chars().last().is_some_and(kanji)) { return None; }
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(t: &str) -> String { dots_to_annotations(t).0 }

    #[test]
    fn note_label_is_not_counted() {
        assert_eq!(trim_note_dots("ほら《﹅﹅﹅﹅﹅﹅》話", 4), "ほら《﹅﹅》話");
        // 番号の分と合わなければ、そのまま（足りないことを警告で知らせる）
        assert_eq!(trim_note_dots("ほら《﹅﹅﹅》話", 4), "ほら《﹅﹅﹅》話");
        assert_eq!(trim_note_dots("ほら《﹅﹅》話", 4), "ほら《﹅﹅》話");
    }

    #[test]
    fn to_annotations() {
        assert_eq!(conv("雨が、しとしと《﹅﹅﹅﹅》降る\n次"), "雨が、しとしと［＃「しとしと」に傍点］降る\n次");
        assert_eq!(conv("\u{0C}[８] ほら《﹅﹅﹅﹅﹅﹅》話"), "\u{0C}[８] ほら［＃「ほら」に傍点］話");
        assert_eq!(conv("甲｜乙丙《﹅》丁"), "甲乙丙［＃「乙丙」に傍点］丁");
        // ルビや「」を含むときは範囲の形
        assert_eq!(conv("朝の庭《にわ》で《﹅﹅﹅》"), "朝［＃傍点］の庭《にわ》で［＃傍点終わり］");
        assert_eq!(conv("一つ《﹅﹅》二つ《﹅﹅》"), "一つ［＃「一つ」に傍点］二つ［＃「二つ」に傍点］");
    }

    #[test]
    fn leaves_what_it_cannot_convert() {
        for t in ["ら《﹅﹅﹅》", "空《そら》[1]だ《﹅﹅﹅﹅》", "朝庭園《ていえん》だ《﹅﹅》"] {
            let (s, done, left) = dots_to_annotations(t);
            assert_eq!((s.as_str(), done, left), (t, 0, 1));
        }
    }
}
