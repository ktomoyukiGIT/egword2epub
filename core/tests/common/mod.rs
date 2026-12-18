//! 注記のテストで共通に使う道具
#![allow(dead_code)]
use egword_core::*;

pub struct Imgs(pub &'static [&'static str]);
impl ImageSource for Imgs {
    fn exists(&self, n: &str) -> bool { self.0.contains(&n) }
    fn bytes(&self, n: &str) -> Option<Vec<u8>> { if self.exists(n) { Some(vec![0u8; 4]) } else { None } }
}

pub fn build_with(text: &str, conf: &str, images: &'static [&'static str]) -> Book {
    let conf = parse_config(conf).unwrap();
    let imgs = Imgs(images);
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &imgs, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

pub fn build(text: &str) -> Book { build_with(text, "", &[]) }

pub fn page<'a>(b: &'a Book, name: &str) -> &'a str {
    &b.files.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("{} がない", name)).xhtml
}

pub fn body(b: &Book) -> String { b.files.iter().map(|f| f.xhtml.as_str()).collect::<Vec<_>>().join("\n") }

/// 警告（章がないという警告は、ここでは見ない）
pub fn messages(b: &Book) -> Vec<String> {
    b.warnings.iter().map(|w| w.message.clone()).filter(|m| !m.starts_with("章が見つからなかった")).collect()
}
