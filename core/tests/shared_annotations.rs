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

#[test]
fn explicit_footnote_and_endnote() {
    let t = "［＃章：一］\n本文［＃注参照：a］と［＃注参照：b］。\n［＃ここから脚注：a］\n脚注の本文。\n二行目。\n［＃ここで脚注終わり］\nもう一度［＃注参照：a］。\n\u{0C}［＃章：二］\n［＃ここから文末注：b］\n文末注の本文。\n［＃ここで文末注終わり］\n二章。\n";
    let b = build(t);
    let x = body(&b);
    // 本文の参照は、egword の注と同じリンクになる
    assert!(x.contains("id=\"gnref1\" href=\"p002.xhtml#gn1\">※<span class=\"tcy\">1</span></a>"), "{}", x);
    assert!(x.contains("id=\"gnref1-2\" href=\"p002.xhtml#gn1\""), "{}", x);
    assert!(x.contains("class=\"tn\" id=\"tnref1\" href=\""), "{}", x);
    // 脚注は参照した頁の終わりに、文末注は本の終わりに
    let n1 = page(&b, "p002.xhtml");
    assert!(n1.contains("　脚注の本文。</p><p class=\"nc\">二行目。</p></aside>"), "{}", n1);
    let last = &b.files.last().unwrap().xhtml;
    assert!(last.contains("epub:type=\"endnotes\"") && last.contains("　文末注の本文。</p></div>"), "{}", last);
    // 定義の行は本文に残らない
    assert!(!x.contains("ここから脚注") && !x.contains("注参照") && x.contains("二章。"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn explicit_notes_continue_after_egword_numbers() {
    let t = "［＃章：一］\n本文※1と［＃注参照：x］。\n［＃ここから脚注：x］\n明示の注。\n［＃ここで脚注終わり］\n※1 egword の注。\n";
    let b = build(t);
    let x = body(&b);
    assert!(x.contains("※<span class=\"tcy\">2</span></a>　明示の注。"), "{}", x);
    assert!(x.contains("※<span class=\"tcy\">1</span></a>　egword の注。"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn explicit_note_problems_are_reported() {
    let b = build("［＃章：一］\n本文［＃注参照：none］。\n［＃ここから脚注：open］\nとじない\n");
    let m = messages(&b).join("\n");
    assert!(m.contains("注参照「none」の注の本文"), "{}", m);
    assert!(m.contains("閉じていない"), "{}", m);
}

#[test]
fn chisoroe_width_and_haichi_end() {
    let b = build("［＃ここから地付き揃え、２０字詰め］\n一行目\n二行目の長い行\n［＃ここで地付き揃え終わり］\n［＃ここから２字下げ、２０字詰め］\nあ\n［＃ここで配置終わり］\n［＃地付き揃え］署名\n");
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<div class=\"chisoroe\">\n<div class=\"chisoroe-in\">\n<p style=\"max-height:20em;text-indent:0em;\">一行目</p>"), "{}", x);
    assert!(x.contains("<p style=\"margin-top:2em;max-height:20em;text-indent:0em;\">あ</p>"), "{}", x);
    assert!(x.contains("<p style=\"text-align:end;text-indent:0em;\">署名</p>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn left_right_justify() {
    let b = build("［＃左揃え］上\n［＃右揃え］下\n［＃ここから両端揃え］\n両端\n［＃ここで両端揃え終わり］\n");
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<p style=\"text-align:start;text-indent:0em;\">上</p>"), "{}", x);
    assert!(x.contains("<p style=\"text-align:end;text-indent:0em;\">下</p>"), "{}", x);
    assert!(x.contains("<p style=\"text-align:justify;text-indent:0em;\">両端</p>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn left_ruby_mama_and_kakomi() {
    let b = build("青空［＃「青空」の左に「あおぞら」のルビ］と誤字［＃「誤字」に「ママ」の注記］と枠［＃「枠」は罫囲み］\n［＃ここから罫囲み］\n囲む\n［＃ここで罫囲み終わり］\n");
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<span class=\"lruby\"><ruby>青空<rt>あおぞら</rt></ruby></span>"), "{}", x);
    assert!(x.contains("<span class=\"chuki\"><ruby>誤字<rt>ママ</rt></ruby></span>"), "{}", x);
    assert!(x.contains("<span class=\"kakomi\">枠</span>"), "{}", x);
    assert!(x.contains("<div class=\"kakomi\">\n<p style=\"text-indent:0em;\">囲む</p>\n</div>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn multiline_caption_joins_the_figure() {
    let b = build_with("本文\n［＃図（a.png）入る］\n\n［＃ここからキャプション］\n一行目の説明\n二行目\n［＃ここでキャプション終わり］\n続き\n［＃ここからキャプション］\n図のない説明\n［＃ここでキャプション終わり］\n", "", &["a.png"]);
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<figcaption>一行目の説明<br/>二行目</figcaption>"), "{}", x);
    assert!(x.contains("<div class=\"caption\">\n<p style=\"text-indent:0em;\">図のない説明</p>\n</div>"), "{}", x);
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn figure_page_with_caption_range_stays_a_figure_page() {
    let b = build_with("［＃図（a.png）入る］\n［＃ここからキャプション］\n説明\n［＃ここでキャプション終わり］\n", "", &["a.png"]);
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<body class=\"figpage\">") && x.contains("<figcaption>説明</figcaption>"), "{}", x);
}

#[test]
fn lists_tables_and_links() {
    let t = "［＃ここから箇条書き］\n一つ目\n\n二つ目\n［＃ここで箇条書き終わり］\n［＃ここから番号付きリスト］\n手順\n次\n［＃ここで番号付きリスト終わり］\n［＃ここから表、先頭行は見出し］\n項目\t内容\n作品\t見本\n［＃ここで表終わり］\n詳しくは［＃参照（fig-1）：図の説明］と［＃外部リンク（https://example.org/?a=1&b=2）：参考］。\n\u{0C}［＃参照先：fig-1］\n図の頁\n";
    let b = build(t);
    let x = page(&b, "p001.xhtml");
    assert!(x.contains("<ul class=\"list\"><li><span class=\"lmark\">・</span>一つ目</li><li class=\"gap\">　</li><li><span class=\"lmark\">・</span>二つ目</li></ul>"), "{}", x);
    assert!(x.contains("<li value=\"2\"><span class=\"lnum\"><span class=\"tcy\">2</span>．</span>次</li></ol>"), "{}", x);
    assert!(x.contains("<table class=\"tbl\"><thead><tr><th scope=\"col\">項目</th><th scope=\"col\">内容</th></tr></thead><tbody><tr><td>作品</td><td>見本</td></tr></tbody></table>"), "{}", x);
    assert!(x.contains("<a class=\"xref\" href=\"p002.xhtml#xref-fig-1\">図の説明</a>"), "{}", x);
    assert!(x.contains("<a class=\"ext\" href=\"https://example.org/?a=1&amp;b=2\">参考</a>"), "{}", x);
    assert!(page(&b, "p002.xhtml").contains("<div class=\"anchor\" id=\"xref-fig-1\"></div>"));
    assert!(messages(&b).is_empty(), "{:?}", messages(&b));
}

#[test]
fn broken_table_and_missing_target_are_reported() {
    let b = build("［＃ここから表］\na\tb\nc\n［＃ここで表終わり］\n［＃参照（nowhere）：どこ］\n");
    let m = messages(&b).join("\n");
    assert!(m.contains("列（タブで区切ったもの）の数がそろっていない") && m.contains("参照「nowhere」の参照先"), "{}", m);
}
