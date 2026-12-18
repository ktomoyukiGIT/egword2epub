//! 目次の道しるべ（landmarks）と、設定の language の反映
use egword_core::*;

fn build(text: &str, conf_text: &str, cover: bool) -> Book {
    struct Imgs(bool);
    impl ImageSource for Imgs {
        fn exists(&self, n: &str) -> bool { self.0 && n == "cover.jpg" }
        fn bytes(&self, n: &str) -> Option<Vec<u8>> { if self.exists(n) { Some(vec![0u8; 4]) } else { None } }
    }
    let imgs = Imgs(cover);
    let conf = parse_config(conf_text).unwrap();
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &imgs, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

#[test]
fn landmarks_point_to_cover_toc_and_body() {
    let b = build("［＃図（cover.jpg）入る］\u{0C}［＃目次］\u{0C}［＃章：一］\n本文\n", "", true);
    assert!(b.nav_xhtml.contains("<nav epub:type=\"landmarks\" id=\"landmarks\" hidden=\"\">"), "{}", b.nav_xhtml);
    assert!(b.nav_xhtml.contains("<a epub:type=\"cover\" href=\"cover.xhtml\">"), "{}", b.nav_xhtml);
    assert!(b.nav_xhtml.contains("<a epub:type=\"toc\" href=\"p001.xhtml\">"), "{}", b.nav_xhtml);
    assert!(b.nav_xhtml.contains("<a epub:type=\"bodymatter\" href=\"p002.xhtml\">"), "{}", b.nav_xhtml);
    // 表紙も目次の頁もなければ、その道しるべは出さない
    let b = build("本文\n", "", false);
    assert!(!b.nav_xhtml.contains("epub:type=\"cover\""), "{}", b.nav_xhtml);
    assert!(!b.nav_xhtml.contains("epub:type=\"toc\" href"), "{}", b.nav_xhtml);
    assert!(b.nav_xhtml.contains("<a epub:type=\"bodymatter\" href=\"p001.xhtml\">"), "{}", b.nav_xhtml);
}

#[test]
fn language_goes_to_xml_lang() {
    let b = build("本文\n", "[book]\nlanguage = \"en\"\n", false);
    assert!(b.files[0].xhtml.contains("xml:lang=\"en\" lang=\"en\""), "{}", b.files[0].xhtml);
    assert!(b.nav_xhtml.contains("xml:lang=\"en\" lang=\"en\""));
    assert!(b.opf.contains("unique-identifier=\"bookid\" xml:lang=\"en\""), "{}", b.opf);
    assert!(b.opf.contains("<dc:language>en</dc:language>"));
    let b = build("本文\n", "", false);
    assert!(b.files[0].xhtml.contains("xml:lang=\"ja\" lang=\"ja\""));
}
