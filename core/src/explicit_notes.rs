//! SoraEPUB・tomBinder と同じ書き方の脚注・文末注（明示の ID で結ぶもの）。
//!
//! ```text
//! 本文［＃注参照：n001］が続く。
//! ［＃ここから脚注：n001］
//! 注の本文。
//! ［＃ここで脚注終わり］
//! ```
//!
//! 変換の初めに、egword が書き出すのと同じ形（本文の ※1 と、注の並びの「※1 本文」）に置き換える。
//! そのあとは egword の注と同じ道を通るので、egword の書き出しの読み方は何も変わらない。
//! - 番号は、本文で初めて参照した順に系統ごとに振る。egword の形の注と同じ本にあるときは、その最大の番号の次から
//! - 脚注は初めて参照した頁の終わりに、文末注は本の終わりの頁にまとめて置く
//! - 定義の行は、印の行（MARK）に置き換える。行の数を変えないためで、頁を組むときに取り除く

use crate::context::{Context, NoteSystem};
use crate::py::*;
use std::collections::HashMap;
use std::sync::LazyLock;

/// 注の定義があった行の印（頁を組むときに取り除く）
pub const MARK: &str = "\u{E001}";

static REF_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("［＃注参照：([^］]*)］"));
static START_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("［＃ここから(脚注|文末注)：([^］]*)］"));
static END_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("［＃ここで(脚注|文末注)終わり］"));
static ID_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("[A-Za-z0-9_\\-]{1,64}"));

struct Def { system: String, lines: Vec<String>, page: usize }

/// 系統（footnote・endnote）の、本文の参照の書き方（番号の位置は {}）
fn ref_text(s: &NoteSystem, n: usize) -> String {
    match s.fmt.as_str() {
        "※1" => format!("※{}", n),
        "＊1" | "*1" => format!("＊{}", n),
        "注1" => format!("注{}", n),
        "[1]" => format!("[{}]", n),
        _ => format!("{}]", n), // 1]
    }
}

fn has_mark(raw: &str) -> bool { raw.contains("［＃注参照：") || START_RE.search(raw).is_some() }

/// 定義の行を取り出して印に置き換え、参照を egword の形にする。明示の注がなければ、そのまま返す
pub fn expand(ctx: &mut Context, raw: &str) -> String {
    if !has_mark(raw) { return raw.to_string(); }
    let mut pages: Vec<Vec<String>> = raw.split('\u{0C}').map(|p| p.split('\n').map(str::to_string).collect()).collect();

    // 1. 定義を集める
    let mut defs: HashMap<String, Def> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for (pi, lines) in pages.iter_mut().enumerate() {
        let mut i = 0;
        while i < lines.len() {
            let s = py_strip(&lines[i]).to_string();
            let Some(m) = START_RE.fullmatch(&s) else {
                if END_RE.is_full(&s) { ctx.warn(format!("{} に対応する始まりがない", s)); }
                i += 1;
                continue;
            };
            let kind = g(&m, 1).unwrap().to_string();
            let id = g(&m, 2).unwrap().to_string();
            let close = format!("［＃ここで{}終わり］", kind);
            let Some(j) = (i + 1..lines.len()).find(|&j| py_strip(&lines[j]) == close || START_RE.is_full(py_strip(&lines[j]))
                                                    || END_RE.is_full(py_strip(&lines[j]))) else {
                ctx.warn(format!("{} が頁の終わりまで閉じていない（注にしなかった）", s));
                i += 1;
                continue;
            };
            if py_strip(&lines[j]) != close {
                ctx.warn(format!("{} の中に、別の注の始まりか違う終わりがある（注にしなかった）", s));
                i = j;
                continue;
            }
            if !ID_RE.is_full(&id) {
                ctx.warn(format!("注の ID「{}」は使えない（半角の英数字・_・- の 64 字まで）：{}", id, s));
                i = j + 1;
                continue;
            }
            let body: Vec<String> = lines[i + 1..j].to_vec();
            for l in lines[i..=j].iter_mut() { *l = MARK.to_string(); }
            if defs.contains_key(&id) {
                ctx.warn(format!("注の ID「{}」が二度定義されている（初めのものを使った）", id));
            } else {
                let system = if kind == "脚注" { "footnote" } else { "endnote" };
                defs.insert(id.clone(), Def { system: system.into(), lines: body, page: pi });
                order.push(id);
            }
            i = j + 1;
        }
    }

    // 2. 系統を決める（設定で使わないことにした系統なら、もう一方に）
    let has_sys = |k: &str| ctx.systems.iter().any(|s| s.key == k);
    for id in &order {
        let d = defs.get_mut(id).unwrap();
        if !has_sys(&d.system) {
            let other = if d.system == "footnote" { "endnote" } else { "footnote" };
            if has_sys(other) { d.system = other.into(); }
        }
    }

    // 3. 番号は egword の形の注の最大の番号の次から
    let mut next: HashMap<String, usize> = HashMap::new();
    for s in &ctx.systems {
        let max = s.ref_re.finditer(raw).filter_map(|m| gn(&m, &format!("{}_n", s.key)).map(num)).max().unwrap_or(0);
        next.insert(s.key.clone(), max.max(0) as usize + 1);
    }

    // 4. 参照を置き換え、番号を振る
    let mut numbers: HashMap<String, usize> = HashMap::new();
    let mut first_page: HashMap<String, usize> = HashMap::new();
    for (pi, lines) in pages.iter_mut().enumerate() {
        for l in lines.iter_mut() {
            if !l.contains("［＃注参照：") { continue; }
            let mut warns: Vec<String> = Vec::new();
            *l = REF_RE.sub_fn(l, 0, |m| {
                let id = g(m, 1).unwrap();
                let Some(d) = defs.get(id) else {
                    warns.push(format!("注参照「{}」の注の本文（［＃ここから脚注：{}］など）がない（取り除いた）", id, id));
                    return String::new();
                };
                let Some(sys) = ctx.systems.iter().find(|s| s.key == d.system) else {
                    warns.push(format!("注参照「{}」：脚注も文末注も、設定で使わないことになっている（取り除いた）", id));
                    return String::new();
                };
                let n = *numbers.entry(id.to_string()).or_insert_with(|| {
                    let c = next.get_mut(&sys.key).unwrap();
                    *c += 1;
                    *c - 1
                });
                first_page.entry(id.to_string()).or_insert(pi);
                ref_text(sys, n)
            });
            for w in warns { ctx.warn(w); }
        }
    }

    // 5. 注の並びを置く。参照のない注も、定義のあった頁に置く（警告は注の並びを組むときに出る）
    let mut endnotes: Vec<String> = Vec::new();
    for id in &order {
        let d = &defs[id];
        let Some(sys) = ctx.systems.iter().find(|s| s.key == d.system) else { continue };
        let n = match numbers.get(id) {
            Some(n) => *n,
            None => {
                let c = next.get_mut(&sys.key).unwrap();
                *c += 1;
                *c - 1
            }
        };
        let mut body: Vec<String> = d.lines.clone();
        while body.first().map(|l| py_strip(l).is_empty()).unwrap_or(false) { body.remove(0); }
        while body.last().map(|l| py_strip(l).is_empty()).unwrap_or(false) { body.pop(); }
        if body.is_empty() { body.push(String::new()); }
        let mut entry = vec![format!("{} {}", ref_text(sys, n), body[0])];
        entry.extend(body[1..].iter().cloned());
        if sys.key == "footnote" {
            let pi = first_page.get(id).copied().unwrap_or(d.page);
            pages[pi].extend(entry);
        } else {
            endnotes.extend(entry);
        }
    }
    let mut out = pages.into_iter().map(|p| p.join("\n")).collect::<Vec<_>>().join("\u{0C}");
    if !endnotes.is_empty() {
        out.push_str("\n\u{0C}\n");
        out.push_str(&endnotes.join("\n"));
        out.push('\n');
    }
    out
}

/// 印の行を取り除く
pub fn drop_marks(text: &str) -> String {
    if !text.contains(MARK) { return text.to_string(); }
    text.split('\n').filter(|l| *l != MARK).collect::<Vec<_>>().join("\n")
}
