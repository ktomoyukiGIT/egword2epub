//! 変換の本体を、ブラウザ（JavaScript）から使えるようにする

use egword_core::{editops, Book, ImageSource};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

fn js_err(s: impl Into<String>) -> JsValue { JsValue::from_str(&s.into()) }
fn to_js<T: Serialize>(v: &T) -> JsValue {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).unwrap()
}

#[derive(Serialize)]
struct Decoded { text: String, encoding: String, label: String, bom: bool }

/// テキストのバイト列を読む（UTF-8・UTF-16・Shift_JIS を見分ける）
#[wasm_bindgen]
pub fn decode_text(bytes: &[u8]) -> Result<JsValue, JsValue> {
    let (text, enc, bom) = egword_core::decode_text(bytes).map_err(|e| js_err(e.0))?;
    Ok(to_js(&Decoded { text, encoding: enc.name().into(), label: enc.label().into(), bom }))
}

/// テキストをバイト列に。書けない字があれば、その字を投げる
#[wasm_bindgen]
pub fn encode_text(text: &str, encoding: &str, bom: bool) -> Result<Vec<u8>, JsValue> {
    egword_core::encode_text(text, egword_core::TextEncoding::from_name(encoding), bom).map_err(js_err)
}

struct Images {
    data: HashMap<String, Vec<u8>>,
    export: HashMap<String, Vec<u8>>,   // 書き出し用（縮小したもの）。なければ data を使う
    for_export: bool,
}

impl ImageSource for Images {
    fn exists(&self, name: &str) -> bool { self.data.contains_key(name) }
    fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        if self.for_export { if let Some(b) = self.export.get(name) { return Some(b.clone()); } }
        self.data.get(name).cloned()
    }
}

#[derive(Serialize)]
struct FileOut<'a> { name: &'a str, kind: &'a str, xhtml: &'a str }
#[derive(Serialize)]
struct WarnOut<'a> { file: &'a str, message: &'a str }

/// 変換するもの。画像を登録しておき、テキストが変わるたびに build する
#[wasm_bindgen]
pub struct Converter {
    images: RefCell<Images>,
    book: Option<Book>,
}

#[wasm_bindgen]
impl Converter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Converter {
        Converter { images: RefCell::new(Images { data: HashMap::new(), export: HashMap::new(), for_export: false }), book: None }
    }

    pub fn add_image(&self, name: &str, bytes: Vec<u8>) {
        let mut im = self.images.borrow_mut();
        im.export.remove(name);
        im.data.insert(name.to_string(), bytes);
    }
    /// 書き出しのときに使う画像（縮小したもの）
    pub fn set_export_image(&self, name: &str, bytes: Vec<u8>) { self.images.borrow_mut().export.insert(name.to_string(), bytes); }
    pub fn clear_images(&self) { let mut im = self.images.borrow_mut(); im.data.clear(); im.export.clear(); }

    /// 変換する。設定の誤りなどは投げる
    pub fn build(&mut self, text: &str, encoding: &str, config: Option<String>, css: Option<String>,
                 title: &str, modified: &str) -> Result<(), JsValue> {
        let conf = match config.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(c) => egword_core::parse_config(c).map_err(|e| js_err(e.0))?,
            None => egword_core::Table::new(),
        };
        let images = self.images.borrow();
        let input = egword_core::ConvertInput {
            text, encoding: egword_core::TextEncoding::from_name(encoding), config: &conf, css: css.as_deref(),
            fallback_title: title, images: &*images, modified,
        };
        let book = egword_core::build_book(&input).map_err(|e| js_err(e.0))?;
        drop(images);
        self.book = Some(book);
        Ok(())
    }

    fn book(&self) -> Result<&Book, JsValue> { self.book.as_ref().ok_or_else(|| js_err("まだ変換していません")) }

    pub fn files(&self) -> Result<JsValue, JsValue> {
        let b = self.book()?;
        Ok(to_js(&b.files.iter().map(|f| FileOut { name: &f.name, kind: &f.kind, xhtml: &f.xhtml }).collect::<Vec<_>>()))
    }
    pub fn warnings(&self) -> Result<JsValue, JsValue> {
        let b = self.book()?;
        Ok(to_js(&b.warnings.iter().map(|w| WarnOut { file: &w.file, message: &w.message }).collect::<Vec<_>>()))
    }
    pub fn css(&self) -> Result<String, JsValue> { Ok(self.book()?.css.clone()) }
    pub fn nav_xhtml(&self) -> Result<String, JsValue> { Ok(self.book()?.nav_xhtml.clone()) }
    pub fn used_images(&self) -> Result<Vec<String>, JsValue> { Ok(self.book()?.images.clone()) }
    pub fn cover(&self) -> Result<Option<String>, JsValue> { Ok(self.book()?.cover.clone()) }

    /// 出力ファイル → 元のテキストの何行目（1 から）から始まるか
    pub fn src_lines(&self) -> Result<JsValue, JsValue> {
        let b = self.book()?;
        let m: std::collections::BTreeMap<&str, usize> = b.src_lines.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        Ok(to_js(&m))
    }

    /// すべての警告の場所。警告の並びと同じ順に [行, 列の始め, 列の終わり]（分からなければ null）。
    /// 一つずつ locate を呼ぶと、警告の数だけテキスト全体を数え直すので、こちらを使う
    pub fn locate_all(&self, text: &str) -> Result<JsValue, JsValue> {
        let b = self.book()?;
        let loc = editops::WarningLocator::new(text);
        let out: Vec<Option<[u32; 3]>> = b.warnings.iter()
            .map(|w| loc.locate(&b.src_pages, &w.file, &w.message).map(|(l, a, e)| [l as u32, a as u32, e as u32]))
            .collect();
        Ok(to_js(&out))
    }

    /// その頁から作った出力ファイル
    pub fn file_for_page(&self, page: usize) -> Result<Option<String>, JsValue> {
        Ok(editops::file_for_page(&self.book()?.src_pages, page))
    }

    /// カーソルの行から、プレビューで出すファイルと、そのファイルの中での位置（0.0〜1.0）。
    /// [ファイル名, 位置] か、まだ変換していなければ null
    pub fn preview_target(&self, text: &str, line: usize) -> Result<JsValue, JsValue> {
        let starts = editops::page_start_lines(text);
        let total = text.split('\n').count();
        let b = self.book()?;
        Ok(to_js(&editops::preview_target(&b.src_lines, &b.src_pages, &starts, total, line)))
    }

    /// EPUB のバイト列
    pub fn epub(&self) -> Result<Vec<u8>, JsValue> {
        let b = self.book()?;
        self.images.borrow_mut().for_export = true;
        let out = b.to_epub(&*self.images.borrow());
        self.images.borrow_mut().for_export = false;
        Ok(out)
    }
}

impl Default for Converter { fn default() -> Self { Self::new() } }

// ---------------------------------------------------------------- エディタの中身

/// 校正の指摘。[行, 列の始め, 列の終わり（UTF-16）, 理由] の並び。
/// config は設定ファイル（TOML）の文字列で、[proof] で切った項目は見ない（読めなければすべて見る）
#[wasm_bindgen]
pub fn proofread(text: &str, config: Option<String>) -> JsValue {
    let opts = config.and_then(|c| egword_core::parse_config(&c).ok())
        .map(|c| egword_core::proof::ProofOptions::from_config(&c)).unwrap_or_default();
    let v: Vec<(u32, u32, u32, String)> = egword_core::proof::proofread_with(text, &opts).into_iter()
        .map(|(l, a, b, m)| (l as u32, a as u32, b as u32, m)).collect();
    to_js(&v)
}

/// 校正の項目：[設定のキー, 画面の名前] の並び
#[wasm_bindgen]
pub fn proof_items() -> JsValue {
    let v: Vec<(&str, &str)> = egword_core::proof::PROOF_ITEMS.to_vec();
    to_js(&v)
}

/// 目次の横欄：[段階, 題名, 行] の並び（段階 0 は章、1〜3 は大・中・小見出し）
#[wasm_bindgen]
pub fn outline(text: &str) -> JsValue {
    let v: Vec<(i32, String, u32)> = editops::outline(text).into_iter().map(|(l, t, n)| (l as i32, t, n as u32)).collect();
    to_js(&v)
}

/// プレビューを原稿のカーソルに合わせる手がかり（その行の見える文字の、先頭と末尾）
#[wasm_bindgen]
pub fn line_needles(text: &str, line: u32) -> Vec<String> { editops::line_needles(text, line as usize) }

/// カーソルのある所の見える文字 [後ろの数文字, 前の数文字]（col は UTF-16）
#[wasm_bindgen]
pub fn cursor_needles(text: &str, line: u32, col: u32) -> Vec<String> { editops::cursor_needles(text, line as usize, col as usize) }

/// プレビューで押した文字の、原稿での場所 [行, 列（UTF-16）]。from〜to 行（to は含まない）を探す
#[wasm_bindgen]
pub fn source_position(text: &str, from: u32, to: u32, needle: &str) -> Option<Vec<u32>> {
    editops::source_position(text, from as usize, to as usize, needle).map(|(l, c)| vec![l as u32, c as u32])
}

#[wasm_bindgen] pub fn ruby(base: &str, reading: &str, prev: &str) -> String { editops::ruby(base, reading, prev) }

/// ルビの形の傍点（《﹅﹅》）を傍点の注記に直す（[直したテキスト, 直した数, 残した数]）
#[wasm_bindgen]
pub fn dots_to_annotations(text: &str) -> JsValue { to_js(&egword_core::dots::dots_to_annotations(text)) }

/// 目次の頁から、章の題と始まりの頁を推定する
#[wasm_bindgen]
pub fn chapter_plan(text: &str) -> JsValue { to_js(&egword_core::tidy::chapter_plan(text)) }
/// 範囲が広すぎるかもしれないルビ
#[wasm_bindgen]
pub fn ruby_ranges(text: &str) -> JsValue { to_js(&egword_core::tidy::ruby_ranges(text)) }
/// ルビにも誌名にもなっていない《…》のまとまり
#[wasm_bindgen]
pub fn brackets(text: &str) -> JsValue { to_js(&egword_core::tidy::brackets(text)) }

/// 飾りを付けた文字列とカーソルの位置（[文字列, 位置]）
#[wasm_bindgen]
pub fn decorate(name: &str, selection: &str) -> JsValue { to_js(&editops::decorate(name, selection)) }
#[wasm_bindgen]
pub fn block(open: &str, close: &str, selection: &str) -> JsValue { to_js(&editops::block(open, close, selection)) }
#[wasm_bindgen]
pub fn indent_block(first: i32, rest: Option<i32>) -> JsValue { to_js(&editops::indent_block(first as i64, rest.map(|r| r as i64))) }
#[wasm_bindgen] pub fn gaiji(description: &str, code: &str) -> String { editops::gaiji(description, code) }
#[wasm_bindgen] pub fn figure(img: &str, caption: &str) -> String { editops::figure(img, caption) }
#[wasm_bindgen] pub fn opener(img: &str, title: &str) -> String { editops::opener(img, title) }
#[wasm_bindgen] pub fn fullwidth(n: i32) -> String { editops::fullwidth(n as i64) }
/// エディタに頁の区切りを出す行（改ページの注記の次の行から）
#[wasm_bindgen]
pub fn page_display_lines(text: &str) -> Vec<u32> { editops::page_display_lines(text).into_iter().map(|x| x as u32).collect() }
#[wasm_bindgen] pub fn version() -> String { env!("CARGO_PKG_VERSION").into() }

// ---------------------------------------------------------------- 設定の画面（中身は core の conftoml）
// 設定そのものは JSON の文字列で画面に持たせる（日付の形を失わないため）

use egword_core::conftoml;

fn data_of(json: &str) -> Result<egword_core::Table, JsValue> { conftoml::table_from_json(json).map_err(|e| JsValue::from_str(&e)) }

/// 設定ファイルを読む：{ data: 設定の JSON, form: 欄の値 }。書き方の誤りは例外（説明の文）
#[wasm_bindgen]
pub fn config_load(text: &str) -> Result<JsValue, JsValue> {
    let conf = egword_core::parse_config(text).map_err(|e| JsValue::from_str(&e.0))?;
    #[derive(serde::Serialize)]
    struct Loaded { data: String, form: conftoml::ConfigForm }
    Ok(to_js(&Loaded { data: conftoml::table_to_json(&conf), form: conftoml::form_from_config(&conf) }))
}

/// 設定の欄の値
#[wasm_bindgen]
pub fn config_form(data: &str) -> Result<JsValue, JsValue> { Ok(to_js(&conftoml::form_from_config(&data_of(data)?))) }

/// 元の設定に欄の値を重ねたもの（JSON）
#[wasm_bindgen]
pub fn config_apply(data: &str, form: JsValue) -> Result<String, JsValue> {
    let form: conftoml::ConfigForm = serde_wasm_bindgen::from_value(form).map_err(|e| JsValue::from_str(&e.to_string()))?;
    Ok(conftoml::table_to_json(&conftoml::form_to_config(&data_of(data)?, &form)))
}

/// 二つの設定が同じか（並びは問わない）
#[wasm_bindgen]
pub fn config_same(a: &str, b: &str) -> Result<bool, JsValue> { Ok(data_of(a)? == data_of(b)?) }

/// 設定を TOML のテキストにする
#[wasm_bindgen]
pub fn config_dump(data: &str) -> Result<String, JsValue> { Ok(conftoml::dump_toml(&data_of(data)?)) }

/// 直したほうがよいところ（説明の文の一覧）。css_exists：設定の CSS が見つかるか（分からなければ true）
#[wasm_bindgen]
pub fn config_problems(data: &str, css_exists: bool) -> Result<Vec<String>, JsValue> {
    Ok(conftoml::check_config(&data_of(data)?, &|_| css_exists))
}

/// 新しい設定の雛形（JSON）
#[wasm_bindgen]
pub fn config_new(title: &str, identifier: &str, date: &str) -> String {
    conftoml::table_to_json(&conftoml::new_config(title, identifier, date))
}

/// 作業ファイル（.tom）を書く。data は WorkFile の JSON
#[wasm_bindgen]
pub fn work_dump(data: &str) -> Result<String, JsValue> {
    let w: egword_core::workfile::WorkFile = serde_json::from_str(data).map_err(|e| JsValue::from_str(&e.to_string()))?;
    egword_core::workfile::dump(&w).map_err(|e| JsValue::from_str(&e))
}

/// 作業ファイル（.tom）を読む。WorkFile の JSON を返す
#[wasm_bindgen]
pub fn work_load(text: &str) -> Result<String, JsValue> {
    let w = egword_core::workfile::load(text).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&w).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// 作業ファイルらしいか
#[wasm_bindgen]
pub fn work_looks_like(text: &str) -> bool { egword_core::workfile::looks_like(text) }
