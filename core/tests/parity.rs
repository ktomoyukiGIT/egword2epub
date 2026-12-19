//! 記録した変換の例（tests/fixtures/fixtures.json）をやり直し、同じ結果になるか確かめる。
//!
//! 記録は、もとは Python 版で取ったもの。いまはこの版の出力の記録として扱う。
//! 出力を意図して変えたときは、次で記録を取り直し、差分（git diff）を見て確かめてからコミットする。
//!   cargo test -p egword_core --test parity -- --ignored update_records
//! ただし脚注・文末注の出力が変わるときは、必ず先に知らせること（tests/egword_notes.rs も見る）。

use base64::Engine;
use egword_core::context::{build_systems, Context, Table, Value};
use egword_core::inline::{inline, RenderPos};
use egword_core::*;
use serde_json::Value as J;
use std::path::{Path, PathBuf};

fn fixtures() -> Vec<J> {
    serde_json::from_str::<J>(&std::fs::read_to_string(records_path()).unwrap()).unwrap().as_array().unwrap().clone()
}

fn to_toml(v: &J) -> Value {
    match v {
        J::String(s) => Value::String(s.clone()),
        J::Bool(b) => Value::Boolean(*b),
        J::Number(n) => n.as_i64().map(Value::Integer).unwrap_or_else(|| Value::Float(n.as_f64().unwrap())),
        J::Array(a) => Value::Array(a.iter().map(to_toml).collect()),
        J::Object(o) => Value::Table(o.iter().map(|(k, v)| (k.clone(), to_toml(v))).collect()),
        J::Null => Value::String(String::new()),
    }
}

fn to_table(v: &J) -> Table {
    match to_toml(v) { Value::Table(t) => t, _ => Table::new() }
}

fn warnings_json(ws: &[Warning]) -> Vec<Vec<String>> { ws.iter().map(|w| vec![w.file.clone(), w.message.clone()]).collect() }

fn make_ctx<'a>(r: &J, images: &'a dyn ImageSource) -> Context<'a> {
    let conf = to_table(&r["conf"]);
    let mut ctx = Context::new(images, build_systems(&conf).unwrap());
    let kw = r["kw"].as_object().unwrap();
    for (k, v) in kw {
        match k.as_str() {
            "periodicals" => ctx.periodicals = v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect(),
            "autolink" => ctx.autolink = v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect(),
            "horizontal" => ctx.horizontal = v.as_bool().unwrap(),
            "imgdir" => {}
            _ => panic!("記録にない引数：{}", k),
        }
    }
    ctx
}

fn norm_opf(s: &str) -> String {
    let id = fancy_regex::Regex::new("<dc:identifier id=\"bookid\">[^<]*</dc:identifier>").unwrap();
    let md = fancy_regex::Regex::new("<meta property=\"dcterms:modified\">[^<]*</meta>").unwrap();
    // アクセシビリティの情報は Python 版になかったもの（tests の epub_access で確かめる）
    let ac = fancy_regex::Regex::new("<meta property=\"schema:[^\"]*\">[^<]*</meta>\n").unwrap();
    ac.replace_all(&md.replace_all(&id.replace_all(s, "<id/>"), "<modified/>"), "").into_owned()
}

/// コマンドと同じ手順で変換する（設定の css は設定ファイルの場所から読む）
fn convert_like_cli(dir: &Path, src: &Path, config: Option<&Path>, css: Option<&Path>) -> Result<Book, String> {
    let data = std::fs::read(src).unwrap();
    let (text, enc, _) = decode_text(&data).map_err(|e| e.0)?;
    let conf = match config {
        Some(p) => parse_config(&std::fs::read_to_string(p).unwrap()).map_err(|e| e.0)?,
        None => Table::new(),
    };
    let css_path = css.map(|p| p.to_path_buf()).or_else(|| {
        let c = conf.get("css").and_then(|v| v.as_str()).filter(|s| !s.is_empty())?;
        Some(config.unwrap().parent().unwrap().join(c))
    });
    let css_text = css_path.map(|p| std::fs::read_to_string(p).unwrap());
    let title = src.file_stem().unwrap().to_string_lossy().into_owned();
    let images = DirImages(dir.to_path_buf());
    let input = ConvertInput { text: &text, encoding: enc, config: &conf, css: css_text.as_deref(), fallback_title: &title,
                               images: &images, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).map_err(|e| e.0)
}

fn records_path() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fixtures.json") }

fn render_pos(r: &J) -> RenderPos<'_> { RenderPos { pos: r["pos"].as_u64().unwrap() as usize, mode: r["mode"].as_str().unwrap() } }

/// 行内の例をやり直した結果（記録と同じ形）
fn run_inline(r: &J) -> serde_json::Map<String, J> {
    let imgs = DirImages(PathBuf::from("."));
    let mut ctx = make_ctx(r, &imgs);
    let out = inline(&mut ctx, r["text"].as_str().unwrap(), render_pos(r));
    let mut m = serde_json::Map::new();
    m.insert("out".into(), J::String(out));
    m.insert("warnings".into(), serde_json::to_value(warnings_json(&ctx.warnings)).unwrap());
    m
}

/// 一頁の例をやり直した結果
fn run_lines(r: &J) -> serde_json::Map<String, J> {
    let imgs = DirImages(PathBuf::from("."));
    let mut ctx = make_ctx(r, &imgs);
    let lines: Vec<String> = r["lines"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let out = egword_core::blocks::lines_html(&mut ctx, &lines, render_pos(r));
    let hs: Vec<J> = ctx.headings.iter()
        .map(|h| serde_json::json!([h.pos, h.level, h.title, h.file, h.anchor])).collect();
    let mut m = serde_json::Map::new();
    m.insert("out".into(), J::String(out));
    m.insert("warnings".into(), serde_json::to_value(warnings_json(&ctx.warnings)).unwrap());
    m.insert("headings".into(), J::Array(hs));
    m
}

/// 変換全体の例をやり直した結果
fn run_convert(i: usize, r: &J) -> serde_json::Map<String, J> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let dir = std::env::temp_dir().join(format!("egword-records-{}-{}", std::process::id(), i));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join(r["src_name"].as_str().unwrap());
    std::fs::write(&src, b64.decode(r["src"].as_str().unwrap()).unwrap()).unwrap();
    if let Some(imgs) = r["images"].as_object() {
        for (name, data) in imgs { std::fs::write(dir.join(name), b64.decode(data.as_str().unwrap()).unwrap()).unwrap(); }
    }
    let config = r["config"].as_str().map(|c| { let p = dir.join("book.toml"); std::fs::write(&p, c).unwrap(); p });
    let css = r["css"].as_str().map(|c| { let p = dir.join("given.css"); std::fs::write(&p, c).unwrap(); p });
    let mut m = serde_json::Map::new();
    match convert_like_cli(&dir, &src, config.as_deref(), css.as_deref()) {
        Err(e) => { m.insert("error".into(), J::String(e)); }
        Ok(book) => {
            let files: Vec<J> = book.files.iter().map(|f| serde_json::json!([f.name, f.xhtml, f.kind])).collect();
            m.insert("files".into(), J::Array(files));
            m.insert("nav".into(), J::String(book.nav_xhtml.clone()));
            m.insert("opf".into(), J::String(norm_opf(&book.opf)));
            m.insert("css_out".into(), J::String(css_marks(&book.css)));
            m.insert("warnings".into(), serde_json::to_value(warnings_json(&book.warnings)).unwrap());
            m.insert("images_used".into(), serde_json::to_value(&book.images).unwrap());
            m.insert("cover".into(), book.cover.clone().map(J::String).unwrap_or(J::Null));
            let sp: serde_json::Map<String, J> = book.src_pages.iter().map(|(k, v)| (k.clone(), J::from(*v))).collect();
            m.insert("src_pages".into(), J::Object(sp));
            m.insert("encoding_out".into(), J::String(book.encoding.clone()));
            m.insert("zip_names".into(), serde_json::to_value(zip_names(&book.to_epub(&DirImages(dir.clone())))).unwrap());
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    m
}

/// 同梱の CSS は記録に毎回写さず、印に置き換えて比べる（CSS そのものは css_is_default_plus_mode で確かめる）
fn css_marks(css: &str) -> String {
    css.replacen(DEFAULT_CSS, "〈同梱の CSS〉", 1).replacen(egword_core::epub::HORIZONTAL_CSS, "〈横書きの追加〉", 1)
}

#[test]
fn css_is_default_plus_mode() {
    // 設定のない変換の CSS は、同梱の CSS そのもの。横書きでは横書きの追加が後ろに付く
    let conf = parse_config("").unwrap();
    let input = ConvertInput { text: "本文\n", encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &NoImages, modified: "2026-01-01T00:00:00Z" };
    assert_eq!(css_marks(&build_book(&input).unwrap().css), "〈同梱の CSS〉");
    let conf = parse_config("writing_mode = \"horizontal\"").unwrap();
    let input = ConvertInput { config: &conf, ..input };
    assert_eq!(css_marks(&build_book(&input).unwrap().css), "〈同梱の CSS〉〈横書きの追加〉");
}

fn label(r: &J) -> String {
    match r["type"].as_str().unwrap() {
        "convert" => {
            let b64 = base64::engine::general_purpose::STANDARD;
            String::from_utf8_lossy(&b64.decode(r["src"].as_str().unwrap()).unwrap()).chars().take(40).collect()
        }
        "lines" => format!("{:?}", r["lines"]),
        _ => r["text"].to_string(),
    }
}

/// 記録と比べる。OPF は識別子と日時を除いて比べる
fn check(kind: &str, run: impl Fn(usize, &J) -> serde_json::Map<String, J>) -> usize {
    let mut n = 0;
    for (i, r) in fixtures().iter().enumerate().filter(|(_, r)| r["type"] == kind) {
        let got = run(i, r);
        for (k, v) in &got {
            let want = if k == "opf" { J::String(norm_opf(r[k].as_str().unwrap_or(""))) } else { r[k].clone() };
            assert_eq!(v, &want, "{} {}（{}）：{}", kind, i, k, label(r));
        }
        if !got.contains_key("error") { assert!(r.get("error").is_none(), "{} {}：記録では誤りになるはずだった：{}", kind, i, label(r)); }
        n += 1;
    }
    n
}

#[test]
fn inline_same_as_records() { assert!(check("inline", |_, r| run_inline(r)) > 20); }

#[test]
fn lines_same_as_records() { assert!(check("lines", |_, r| run_lines(r)) > 5); }

#[test]
fn convert_same_as_records() { assert!(check("convert", run_convert) > 20); }

/// 記録を、この版の出力で取り直す（ふだんは動かさない）
#[test]
#[ignore]
fn update_records() {
    let mut all = fixtures();
    for (i, r) in all.iter_mut().enumerate() {
        let got = match r["type"].as_str().unwrap() {
            "inline" => run_inline(r),
            "lines" => run_lines(r),
            "convert" => run_convert(i, r),
            _ => continue,
        };
        let obj = r.as_object_mut().unwrap();
        if got.contains_key("error") {
            for k in ["files", "nav", "opf", "css_out", "warnings", "images_used", "cover", "src_pages", "encoding_out", "zip_names"] { obj.remove(k); }
        } else { obj.remove("error"); }
        for (k, v) in got { obj.insert(k, v); }
    }
    let text = serde_json::to_string(&J::Array(all)).unwrap();
    std::fs::write(records_path(), text).unwrap();
}

/// zip の中央ディレクトリから名前を読む（並べて返す）
fn zip_names(z: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut i = 0;
    while i + 46 <= z.len() {
        if z[i..i + 4] == [0x50, 0x4b, 0x01, 0x02] {
            let n = u16::from_le_bytes([z[i + 28], z[i + 29]]) as usize;
            names.push(String::from_utf8(z[i + 46..i + 46 + n].to_vec()).unwrap());
            i += 46 + n;
        } else { i += 1; }
    }
    names.sort();
    names
}

// ---------------------------------------------------------------- 設定ファイル

fn same(v: &Value, e: &J, path: &str) -> Result<(), String> {
    let t = e["t"].as_str().unwrap();
    match (v, t) {
        (Value::String(s), "string") if J::String(s.clone()) == e["v"] => Ok(()),
        (Value::Integer(i), "int") if e["v"].as_i64() == Some(*i) => Ok(()),
        (Value::Float(f), "double") if e["v"].as_f64() == Some(*f) => Ok(()),
        (Value::Boolean(b), "bool") if e["v"].as_bool() == Some(*b) => Ok(()),
        (Value::Datetime(_), "date") => Ok(()),
        (Value::Array(a), "array") => {
            let ev = e["v"].as_array().unwrap();
            if a.len() != ev.len() { return Err(format!("{}：要素の数", path)); }
            for (i, (x, y)) in a.iter().zip(ev).enumerate() { same(x, y, &format!("{}[{}]", path, i))?; }
            Ok(())
        }
        (Value::Table(tb), "table") => {
            let keys: Vec<&str> = e["keys"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
            let mine: Vec<&str> = tb.keys().map(|k| k.as_str()).collect();
            if mine != keys { return Err(format!("{}：項目 {:?} ≠ {:?}", path, mine, keys)); }
            for k in keys { same(&tb[k], &e["v"][k], &format!("{}.{}", path, k))?; }
            Ok(())
        }
        _ => Err(format!("{}：{:?} ≠ {}", path, v, e)),
    }
}

#[test]
fn toml_same_as_tomllib() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/toml.json");
    let j: J = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    for gd in j["good"].as_array().unwrap() {
        let t = parse_config(gd["text"].as_str().unwrap()).unwrap();
        same(&Value::Table(t), &gd["expected"], "").unwrap();
    }
    for b in j["bad"].as_array().unwrap() { assert!(parse_config(b.as_str().unwrap()).is_err(), "{}", b); }
}

// ---------------------------------------------------------------- エディタの中身・文字コード

#[test]
fn editops() {
    use egword_core::editops::*;
    assert_eq!(ruby("漢字", "かんじ", ""), "漢字《かんじ》");
    assert_eq!(ruby("漢字", "かんじ", "大"), "｜漢字《かんじ》");
    assert_eq!(ruby("にんにく", "ガーリック", ""), "｜にんにく《ガーリック》");
    assert_eq!(ruby("𠮟", "しつ", ""), "𠮟《しつ》");
    assert_eq!(decorate("傍点", "強調"), ("強調［＃「強調」に傍点］".into(), 12));
    assert_eq!(decorate("太字", ""), ("［＃太字］［＃太字終わり］".into(), 5));
    assert_eq!(decorate("傍点", "「行く」").0, "［＃傍点］「行く」［＃傍点終わり］");
    assert_eq!(decorate("傍点", "見当《けんとう》").0, "［＃傍点］見当《けんとう》［＃傍点終わり］");
    assert_eq!(indent_block(2, Some(2)).0, "［＃ここから２字下げ、折り返して２字下げ］");
    assert_eq!(indent_block(2, None).0, "［＃ここから２字下げ］");
    assert_eq!(gaiji("木＋世", "Ｕ＋６３１８"), "※［＃「木＋世」、U+6318］");
    assert_eq!(decorate("１段階小さな文字", "x").0, "x［＃「x」は１段階小さな文字］");
    assert_eq!(block("［＃A］", "［＃B］", "a\nb").0, "［＃A］\na\nb\n［＃B］\n");
    assert_eq!(indent_block(12, Some(3)).0, "［＃ここから１２字下げ、折り返して３字下げ］");
    assert_eq!(indent_block(0, Some(2)).0, "［＃ここから改行天付き、折り返して２字下げ］");
    assert_eq!(gaiji("木＋世", "u+6318"), "※［＃「木＋世」、U+6318］");
    let text = "p1\n\u{0C}\np2 a\np2 b\n［＃改ページ］\np3 「探す」語\n";
    let starts = page_start_lines(text);
    assert_eq!(starts, vec![1, 2, 5]);
    let src: indexmap::IndexMap<String, usize> = [("p001.xhtml", 0), ("p002.xhtml", 1), ("p003.xhtml", 2)].iter().map(|(a, b)| (a.to_string(), *b)).collect();
    let empty: indexmap::IndexMap<String, usize> = indexmap::IndexMap::new();
    // プレビューの同期：カーソルの行から、出すファイルと頁の中での位置を返す
    assert_eq!(preview_target(&empty, &src, &starts, 7, 3), Some(("p002.xhtml".into(), 1.0 / 3.0)));
    assert_eq!(preview_target(&empty, &src, &starts, 7, 5), Some(("p003.xhtml".into(), 0.0)));
    // 改ページがなく、見出しで分かれた章でも、行から別のファイルへ移れる
    let lines: indexmap::IndexMap<String, usize> = [("p001.xhtml", 1), ("p002.xhtml", 5)].iter().map(|(a, b)| (a.to_string(), *b)).collect();
    assert_eq!(preview_target(&lines, &src, &starts, 7, 2), Some(("p001.xhtml".into(), 0.25)));
    assert_eq!(preview_target(&lines, &src, &starts, 7, 6), Some(("p002.xhtml".into(), 1.0 / 3.0)));
    // 空行は 1 行ぶんの空白として見える（height: 0 だと見えなくなる）
    assert!(DEFAULT_CSS.contains("p.blank { block-size: 1.8em; }"));
    assert_eq!(locate_warning(text, &src, "p003.xhtml", "後置注記の対象「探す」が見つからない"), Some((6, 4, 6)));
    assert_eq!(locate_warning(text, &src, "images", "画像"), None);
    assert_eq!(file_for_page(&src, 2).as_deref(), Some("p003.xhtml"));
}

#[test]
fn shift_jis_round_trip() {
    let bytes = [0x8a, 0xbf, 0x8e, 0x9a, 0x81, 0x73, 0x82, 0xa9, 0x82, 0xf1, 0x82, 0xb6, 0x81, 0x74, 0x81, 0x60, 0x87, 0x40];
    let (s, enc, _) = decode_text(&bytes).unwrap();
    assert_eq!(enc, TextEncoding::Cp932);
    assert_eq!(s, "漢字《かんじ》～①");
    assert_eq!(encode_text(&s, enc, false).unwrap(), bytes.to_vec());
    assert_eq!(encode_text("𠮟", TextEncoding::Cp932, false), Err("𠮟".into()));
}
