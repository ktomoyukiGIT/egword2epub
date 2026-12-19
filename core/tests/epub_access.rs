//! アクセシビリティの情報（schema:accessMode など）は、本の中身と合うものだけを付ける
use egword_core::*;

fn build(text: &str, names: &'static [&'static str]) -> Book {
    struct Imgs(&'static [&'static str]);
    impl ImageSource for Imgs {
        fn exists(&self, n: &str) -> bool { self.0.contains(&n) }
        fn bytes(&self, n: &str) -> Option<Vec<u8>> { if self.exists(n) { Some(vec![0u8; 4]) } else { None } }
    }
    let imgs = Imgs(names);
    let conf = parse_config("").unwrap();
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &imgs, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

fn has(b: &Book, k: &str, v: &str) -> bool { b.opf.contains(&format!("<meta property=\"schema:{}\">{}</meta>", k, v)) }

#[test]
fn text_only_book() {
    let b = build("［＃章：一］\n本文\n", &[]);
    assert!(has(&b, "accessMode", "textual"), "{}", b.opf);
    assert!(!has(&b, "accessMode", "visual"));
    assert!(has(&b, "accessModeSufficient", "textual"));
    assert!(has(&b, "accessibilityFeature", "readingOrder"));
    assert!(has(&b, "accessibilityFeature", "displayTransformability"));
    assert!(has(&b, "accessibilityFeature", "tableOfContents"));
    assert!(!has(&b, "accessibilityFeature", "rubyAnnotations"));
    assert!(!has(&b, "accessibilityFeature", "alternativeText"));
    assert!(has(&b, "accessibilityHazard", "none"));
    assert!(b.opf.contains("<meta property=\"schema:accessibilitySummary\">リフロー型の縦書きのテキスト。"), "{}", b.opf);
    // 書誌情報のあと、dcterms:modified の前
    assert!(b.opf.find("schema:accessMode").unwrap() < b.opf.find("dcterms:modified").unwrap());
}

#[test]
fn ruby_and_headings() {
    let b = build("［＃大見出し］はじめに［＃大見出し終わり］\n漢字《かんじ》\n", &[]);
    assert!(has(&b, "accessibilityFeature", "rubyAnnotations"), "{}", b.opf);
    assert!(has(&b, "accessibilityFeature", "structuralNavigation"), "{}", b.opf);
    assert!(b.opf.contains("ルビは ruby 要素で付けてある。"));
}

#[test]
fn figures_with_and_without_alt() {
    // 説明のある画像外字だけ：代替テキストがそろっている
    let b = build("本文※［＃画像外字（g.png）：くさかんむりに土］\n", &["g.png"]);
    assert!(has(&b, "accessMode", "visual"), "{}", b.opf);
    assert!(has(&b, "accessModeSufficient", "textual"));
    assert!(has(&b, "accessibilityFeature", "alternativeText"));
    // 説明のない図版を含む：textual で足りるとは言わない
    let b = build("［＃図（a.png）入る］\n本文\n", &["a.png"]);
    assert!(b.files.iter().any(|f| f.xhtml.contains("alt=\"\"")), "{:?}", b.files.iter().map(|f| &f.xhtml).collect::<Vec<_>>());
    assert!(has(&b, "accessMode", "visual"));
    assert!(!has(&b, "accessModeSufficient", "textual"), "{}", b.opf);
    assert!(!has(&b, "accessibilityFeature", "alternativeText"));
    assert!(b.opf.contains("代替テキストのない図版を含む。"));
}

#[test]
fn gif_hazard_unknown() {
    let b = build("本文※［＃画像外字（g.gif）：説明］\n", &["g.gif"]);
    assert!(has(&b, "accessibilityHazard", "unknown"), "{}", b.opf);
    assert!(!has(&b, "accessibilityHazard", "none"));
}

#[test]
fn horizontal_summary() {
    let conf = "writing_mode = \"horizontal\"\n";
    struct No;
    impl ImageSource for No { fn exists(&self, _: &str) -> bool { false } fn bytes(&self, _: &str) -> Option<Vec<u8>> { None } }
    let conf = parse_config(conf).unwrap();
    let input = ConvertInput { text: "本文\n", encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &No, modified: "2026-01-01T00:00:00Z" };
    let b = build_book(&input).unwrap();
    assert!(b.opf.contains("リフロー型の横書きのテキスト。"), "{}", b.opf);
}
