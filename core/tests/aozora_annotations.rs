//! 青空文庫の注記のうち、egword の書き出しには出てこないが、書き足して使うもの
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

fn body(b: &Book) -> String { b.files.iter().map(|f| f.xhtml.as_str()).collect::<Vec<_>>().join("\n") }

fn messages(b: &Book) -> Vec<String> {
    b.warnings.iter().map(|w| w.message.clone()).filter(|m| !m.starts_with("章が見つからなかった")).collect()
}

#[test]
fn more_emphasis_marks_and_left_side() {
    let b = build_with("あいう［＃「あいう」に蛇の目傍点］かき［＃「かき」の左に傍点］さし［＃「さし」の左に二重傍線］［＃左に傍線］たち［＃左に傍線終わり］\n", "", &[]);
    let x = body(&b);
    assert!(x.contains("<span class=\"bouten-janome\">あいう</span>"), "{}", x);
    assert!(x.contains("<span class=\"bouten left\">かき</span>"), "{}", x);
    assert!(x.contains("<span class=\"bosen-double left\">さし</span>"), "{}", x);
    assert!(x.contains("<span class=\"bosen left\">たち</span>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn small_letters_and_inline_headings() {
    let b = build_with("H2［＃「2」は下付き小文字］O、x2［＃「2」は上付き小文字］\n第一［＃「第一」は同行中見出し］本文\n", "", &[]);
    let x = body(&b);
    assert!(x.contains("H<span class=\"sub\">2</span>O"), "{}", x);
    assert!(x.contains("x<span class=\"sup\">2</span>"), "{}", x);
    assert!(x.contains("<span class=\"dogyo dogyo-naka\">第一</span>本文"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn kanbun_marks() {
    let b = build_with("学［＃レ］而時習［＃（フ）］［＃二］之［＃一］\n", "", &[]);
    let x = body(&b);
    assert!(x.contains("学<span class=\"kaeriten\">レ</span>而時習<span class=\"kunten\">フ</span><span class=\"kaeriten\">二</span>之<span class=\"kaeriten\">一</span>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn kunoji_accent_and_editorial_notes() {
    let b = build_with("いろ／＼、〔cafe'〕で、誤り［＃「誤り」は底本では「誤」］とママ［＃「ママ」はママ］\n［＃本文終わり］\n底本：なにがし\n", "", &[]);
    let x = body(&b);
    assert!(x.contains("いろ〳〵、caféで、誤りとママ"), "{}", x);
    assert!(!x.contains("本文終わり"), "{}", x);
    assert!(x.contains("底本：なにがし"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn aozora_figures_and_inline_images() {
    let b = build_with("［＃「猫の絵」のキャプション付きの図（cat.png、横100×縦80）入る］\n記号※［＃画像外字（mark.png）：星印］と［＃矢印（arrow.png、横20×縦20）入る］の行\n", "", &["cat.png", "mark.png", "arrow.png"]);
    let x = body(&b);
    assert!(x.contains("<img src=\"images/cat.png\" alt=\"猫の絵\"/><figcaption>猫の絵</figcaption>"), "{}", x);
    assert!(x.contains("記号<img class=\"gaiji\" src=\"images/mark.png\" alt=\"星印\"/>と<img class=\"inline-fig\" src=\"images/arrow.png\" alt=\"矢印\"/>の行"), "{}", x);
    for n in ["cat.png", "mark.png", "arrow.png"] { assert!(b.images.iter().any(|i| i == n), "{:?}", b.images); }
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}
