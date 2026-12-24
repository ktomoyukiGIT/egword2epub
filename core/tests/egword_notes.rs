//! egword Universal 2 が書き出す脚注・文末注を、そのまま再現できるか（このアプリの核）。
//! egword の書き出しの形ごとに、本文の参照と注の本文が相互にリンクされることを確かめる。
//! ここが崩れる変更は、意図したものでも必ず先に知らせること。
use egword_core::*;

fn build(text: &str, conf: &str) -> Book {
    let conf = parse_config(conf).unwrap();
    let input = ConvertInput { text, encoding: TextEncoding::Utf8, config: &conf, css: None, fallback_title: "t",
                               images: &NoImages, modified: "2026-01-01T00:00:00Z" };
    build_book(&input).unwrap()
}

fn page<'a>(b: &'a Book, name: &str) -> &'a str {
    &b.files.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("{} がない", name)).xhtml
}

fn messages(b: &Book) -> Vec<String> { b.warnings.iter().map(|w| w.message.clone()).collect() }

#[test]
fn footnote_and_endnote_link_both_ways() {
    let b = build("［＃章：一］\n　本文※1と文末[1]。\n※1 脚注の本文。\n[1] 文末注の本文。\n", "");
    let body = page(&b, "p001.xhtml");
    let notes = page(&b, "p002.xhtml");
    // 本文 → 注（脚注は小窓で出せるよう noteref）
    assert!(body.contains("<a epub:type=\"noteref\" role=\"doc-noteref\" class=\"gn\" id=\"gnref1\" href=\"p002.xhtml#gn1\">※<span class=\"tcy\">1</span></a>"), "{}", body);
    assert!(body.contains("<a class=\"tn\" id=\"tnref1\" href=\"p002.xhtml#tn1\">［<span class=\"tcy\">1</span>］</a>"), "{}", body);
    // 注 → 本文
    assert!(notes.contains("<aside epub:type=\"footnote\" role=\"doc-footnote\" id=\"gn1\" class=\"note\"><p class=\"nh\"><a class=\"back\" href=\"p001.xhtml#gnref1\">※<span class=\"tcy\">1</span></a>　脚注の本文。</p></aside>"), "{}", notes);
    assert!(notes.contains("<div class=\"note\" id=\"tn1\"><p class=\"nh\"><a class=\"back\" href=\"p001.xhtml#tnref1\">［<span class=\"tcy\">1</span>］</a>　文末注の本文。</p></div>"), "{}", notes);
    assert!(notes.contains("role=\"heading\" aria-level=\"2\">脚注</div>") && notes.contains("aria-level=\"2\">文末注</div>"));
    // tomReader・tomViewer などが注のまとまりと見分けられるように
    assert!(notes.contains("<section class=\"notes gnotes\" epub:type=\"footnotes\">") && notes.contains("<section class=\"notes tnotes\" epub:type=\"endnotes\" role=\"doc-endnotes\">"), "{}", notes);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn continued_lines_belong_to_the_note() {
    let b = build("［＃章：一］\n　本文※1。\n※1 一行目\n二行目に続く。\n", "");
    let notes = page(&b, "p002.xhtml");
    assert!(notes.contains("　一行目</p><p class=\"nc\">二行目に続く。</p></aside>"), "{}", notes);
}

#[test]
fn numbering_per_section_links_to_the_next_notes() {
    // egword の連番が「セクションごと」：番号が頁ごとに 1 から始まる。参照は、後に続く最初の注の並びに結びつく
    let b = build("［＃章：一］\n　一章※1。\n※1 一章の注。\n\u{0C}［＃章：二］\n　二章※1。\n※1 二章の注。\n", "");
    assert!(page(&b, "p001.xhtml").contains("href=\"p002.xhtml#gn1-1\""));
    assert!(page(&b, "p003.xhtml").contains("href=\"p004.xhtml#gn2-1\""));
    assert!(page(&b, "p002.xhtml").contains("href=\"p001.xhtml#gnref1-1\""));
    assert!(page(&b, "p004.xhtml").contains("href=\"p003.xhtml#gnref2-1\""));
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn numbering_through_the_document() {
    // 連番が「文書全体」：番号が重ならないので id に並びの番号は付けない
    let b = build("［＃章：一］\n　一章※1。\n※1 一。\n\u{0C}［＃章：二］\n　二章※2。\n※2 二。\n", "");
    assert!(page(&b, "p003.xhtml").contains("id=\"gnref2\" href=\"p004.xhtml#gn2\""), "{}", page(&b, "p003.xhtml"));
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn fullwidth_numbers_are_read() {
    let b = build("［＃章：一］\n　本文※１。\n※１ 注。\n", "");
    assert!(page(&b, "p001.xhtml").contains("href=\"p002.xhtml#gn1\""));
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn every_format_egword_can_write() {
    // egword の書式のうち対応しているもの。脚注と文末注は違う書式にする
    for (foot, foot_ref, foot_entry, end, end_ref, end_entry) in [
        ("＊1", "＊1", "＊1 脚注。", "注1", "注1", "注1 文末注。"),
        ("注1", "注1", "注1 脚注。", "1]", "1]", "1] 文末注。"),
        ("[1]", "[1]", "[1] 脚注。", "※1", "※1", "※1 文末注。"),
    ] {
        let conf = format!("[notes.footnote]\nformat = \"{}\"\n[notes.endnote]\nformat = \"{}\"\n", foot, end);
        let text = format!("［＃章：一］\n　本文{}と{}。\n{}\n{}\n", foot_ref, end_ref, foot_entry, end_entry);
        let b = build(&text, &conf);
        let body = page(&b, "p001.xhtml");
        assert!(body.contains("href=\"p002.xhtml#gn1\"") && body.contains("href=\"p002.xhtml#tn1\""), "{}：{}", foot, body);
        let notes = page(&b, "p002.xhtml");
        assert!(notes.contains("脚注。") && notes.contains("文末注。"), "{}：{}", foot, notes);
        assert!(messages(&b).is_empty(), "{}：{:?}", foot, messages(&b));
    }
}

#[test]
fn heading_lines_are_removed() {
    let b = build("［＃章：一］\n　本文※1。\n＊訳注\n※1 注。\n", "[notes.footnote]\nheading_lines = [\"＊訳注\"]\n");
    let notes = page(&b, "p002.xhtml");
    assert!(!notes.contains("訳注") , "{}", notes);
    assert!(notes.contains("id=\"gn1\""), "{}", notes);
}

#[test]
fn unmatched_notes_are_reported() {
    let b = build("［＃章：一］\n　本文※2。\n※1 参照のない注。\n", "");
    let m = messages(&b);
    assert!(m.iter().any(|x| x.contains("※1") && x.contains("参照している本文が見つからない")), "{:?}", m);
    // 結びつく注のない参照は、リンクにせずそのまま出す
    assert!(page(&b, "p001.xhtml").contains("<span class=\"gn\">※<span class=\"tcy\">2</span></span>"));
}

#[test]
fn same_number_referenced_twice() {
    let b = build("［＃章：一］\n　一度目※1、二度目※1。\n※1 注。\n", "");
    let body = page(&b, "p001.xhtml");
    assert!(body.contains("id=\"gnref1\"") && body.contains("id=\"gnref1-2\""), "{}", body);
}

#[test]
fn dots_at_the_head_of_a_note() {
    // egword は、注の番号（「[1] 」の 4 字）の分だけ ﹅ を多く書き出す
    let b = build("［＃章：一］\n　本文※1と文末[1]。\n※1 しとしと《﹅﹅﹅﹅﹅﹅﹅》降る。\n[1] ほら《﹅﹅﹅﹅﹅﹅》話。\n", "");
    let notes = page(&b, "p002.xhtml");
    assert!(notes.contains("<span class=\"bouten\">しとしと</span>降る") && notes.contains("<span class=\"bouten\">ほら</span>話"), "{}", notes);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn a_heading_before_the_notes_is_not_a_page() {
    // 「＊訳注」だけの頁は作らず、注の頁の見出しにする
    let b = build("［＃章：一］\n　本文※1。\n\u{0C}＊訳注\n※1 注。\n", "");
    let names: Vec<&str> = b.files.iter().map(|f| f.name.as_str()).filter(|n| n.starts_with('p')).collect();
    assert_eq!(names, vec!["p001.xhtml", "p002.xhtml"]);
    let notes = page(&b, "p002.xhtml");
    assert!(notes.contains("role=\"heading\" aria-level=\"2\">＊訳注</div>") && notes.contains("id=\"gn1\""), "{}", notes);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
    // 見出しのほかに本文があれば、いままでどおり
    let b = build("［＃章：一］\n　本文※1。\n\u{0C}　続き。\n＊訳注\n※1 注。\n", "");
    assert!(page(&b, "p002.xhtml").contains("＊訳注") && page(&b, "p003.xhtml").contains("id=\"gn1\""));
}
