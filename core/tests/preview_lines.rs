//! プレビューを原稿に合わせるための、出力ファイルごとの元の行（src_lines）
mod common;
use common::*;

#[test]
fn src_lines_point_at_first_content_line() {
    // ［＃改ページ］の行、行だけの改ページ記号、行頭の改ページ記号、注の並び
    let t = "表紙の頁\n［＃改ページ］\n二頁目\n\u{0C}\n三頁目\n本文※1です。\n※1 注の本文。\n\u{0C}四頁目\n";
    let b = build(t);
    let lines: Vec<(String, usize)> = b.src_lines.iter().map(|(f, l)| (f.clone(), *l)).collect();
    let want: Vec<(String, usize)> = [("p001.xhtml", 1), ("p002.xhtml", 3), ("p003.xhtml", 5), ("p004.xhtml", 7), ("p005.xhtml", 8)]
        .iter().map(|(f, l)| (f.to_string(), *l)).collect();
    assert_eq!(lines, want);
}
