//! ｜なしのルビ：拡張漢字・互換漢字・異体字の付いた字も、漢字として親文字に含める
mod common;
use common::*;
use egword_core::editops::ruby;

fn html(text: &str) -> String {
    let b = build(text);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
    body(&b)
}

#[test]
fn extended_kanji_take_ruby_without_a_bar() {
    for (text, want) in [
        ("𠮟《しか》る。\n", "<ruby>𠮟<rt>しか</rt></ruby>る。"),
        ("𠮷野家《よしのや》へ。\n", "<ruby>𠮷野家<rt>よしのや</rt></ruby>へ。"),
        ("山\u{FA11}《やまざき》氏。\n", "<ruby>山\u{FA11}<rt>やまざき</rt></ruby>氏。"),
        ("この葛\u{E0100}城《かつらぎ》市。\n", "この<ruby>葛\u{E0100}城<rt>かつらぎ</rt></ruby>市。"),
        ("この葛\u{E0100}《くず》。\n", "この<ruby>葛\u{E0100}<rt>くず</rt></ruby>。"),
        // これまで通り
        ("この漢字《かんじ》と関ヶ原《せきがはら》。\n", "この<ruby>漢字<rt>かんじ</rt></ruby>と<ruby>関ヶ原<rt>せきがはら</rt></ruby>。"),
        ("お𠮟｜り《り》。\n", "お𠮟<ruby>り<rt>り</rt></ruby>。"),
    ] {
        let h = html(text);
        assert!(h.contains(want), "{}：{}", text, h);
    }
}

#[test]
fn kana_still_needs_a_bar() {
    let b = build("かな《カナ》。\n");
    assert!(!body(&b).contains("<ruby>"), "{}", body(&b));
    assert_eq!(messages(&b).len(), 1);
}

#[test]
fn periodicals_are_not_guessed_after_extended_kanji() {
    let found = egword_core::context::guess_periodicals("𠮟《しか》る。葛\u{E0100}《くず》。雑誌《世界》。「《中央公論》」\n");
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort();
    assert_eq!(found, vec!["中央公論"]);
}

#[test]
fn ruby_from_the_editor_reads_back_the_same() {
    // エディタが｜を省いて入れたルビは、選んだ親文字だけに付く
    for (prev, base) in [("", "𠮟"), ("お", "𠮷野家"), ("葛\u{E0100}", "城"), ("関ヶ", "原"), ("𠮟", "責"), ("この", "葛\u{E0100}城")] {
        let h = html(&format!("{}{}。\n", prev, ruby(base, "よみ", prev)));
        assert!(h.contains(&format!("{}<ruby>{}<rt>よみ</rt></ruby>。", prev, base)), "{}＋{}：{}", prev, base, h);
    }
}
