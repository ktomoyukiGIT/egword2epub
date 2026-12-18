//! 画像の名前に XML や URL で意味を持つ字があっても、壊れない EPUB を作る。id も重ならない
use egword_core::*;
use std::collections::HashMap;

struct Imgs(HashMap<String, Vec<u8>>);
impl ImageSource for Imgs {
    fn exists(&self, n: &str) -> bool { self.0.contains_key(n) }
    fn bytes(&self, n: &str) -> Option<Vec<u8>> { self.0.get(n).cloned() }
}

fn build(text: &str, names: &[&str], conf_text: &str) -> Book {
    let imgs = Imgs(names.iter().map(|n| (n.to_string(), vec![0u8; 4])).collect());
    let conf = parse_config(conf_text).unwrap();
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &imgs, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

#[test]
fn ampersand_and_space_in_names() {
    let b = build("［＃図（cover&1.jpg）入る］\u{0C}［＃章扉（x&y.jpg）：第一章］\n本文\n［＃図（a b#1.png）入る］\n", &["cover&1.jpg", "x&y.jpg", "a b#1.png"], "cover_image = 'cover&1\\.jpg'");
    let all: String = b.files.iter().map(|f| f.xhtml.clone()).collect::<Vec<_>>().join("\n");
    assert!(all.contains("src=\"images/x&amp;y.jpg\""), "{}", all);
    assert!(all.contains("src=\"images/a%20b%231.png\""), "{}", all);
    assert!(all.contains("xlink:href=\"images/cover&amp;1.jpg\""), "{}", all);
    assert!(!all.contains("x&y"), "{}", all);
    assert!(b.opf.contains("href=\"images/x&amp;y.jpg\""), "{}", b.opf);
    assert!(!b.opf.contains("x&y"), "{}", b.opf);
}

#[test]
fn image_ids_are_unique() {
    let b = build("［＃図（a-b.jpg）入る］\n［＃図（a_b.jpg）入る］\n［＃図（a.b.jpg）入る］\n", &["a-b.jpg", "a_b.jpg", "a.b.jpg"], "");
    assert!(b.opf.contains("id=\"img_a_b_jpg\" href=\"images/a-b.jpg\""), "{}", b.opf);
    assert!(b.opf.contains("id=\"img_a_b_jpg_2\" href=\"images/a_b.jpg\""), "{}", b.opf);
    assert!(b.opf.contains("id=\"img_a_b_jpg_3\" href=\"images/a.b.jpg\""), "{}", b.opf);
}
