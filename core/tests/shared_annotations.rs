//! SoraEPUB・tomBinder と共通にした注記（SoraEPUB の注記連携仕様に合わせたもの）。
//! egword の書き出しの読み方（tests/egword_notes.rs）は変えずに、読める書き方を足している
use egword_core::*;

struct Imgs(&'static [&'static str]);
impl ImageSource for Imgs {
    fn exists(&self, n: &str) -> bool { self.0.contains(&n) }
    fn bytes(&self, n: &str) -> Option<Vec<u8>> { if self.exists(n) { Some(vec![0u8; 4]) } else { None } }
}

fn build_with(text: &str, conf: &str, images: &'static [&'static str]) -> Book {
    let conf = parse_config(conf).unwrap();
    let imgs = Imgs(images);
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &imgs, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

fn build(text: &str) -> Book { build_with(text, "", &[]) }

fn page<'a>(b: &'a Book, name: &str) -> &'a str {
    &b.files.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("{} がない", name)).xhtml
}

fn body(b: &Book) -> String { b.files.iter().map(|f| f.xhtml.as_str()).collect::<Vec<_>>().join("\n") }

/// 警告（章がないという警告は、ここでは見ない）
fn messages(b: &Book) -> Vec<String> {
    b.warnings.iter().map(|w| w.message.clone()).filter(|m| !m.starts_with("章が見つからなかった")).collect()
}

#[test]
fn separator_in_soraepub_form() {
    let b = build("［＃区切り線、破線、１０字］\n［＃区切り線（点線、５字）］\n");
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("height:10em;border-left:1px dashed"), "{}", x);
    assert!(x.contains("height:5em;border-left:1px dotted"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn gaiji_by_jis_code() {
    let b = build("※［＃「日／咅」、第3水準1-85-25］と※［＃「口＋世」、U+546D］と※［＃「？」、第4水準2-94-94］\n");
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("\u{664c}と\u{546d}と〓"), "{}", x);
    assert_eq!(messages(&b).len(), 1, "{:?}", messages(&b));
}
