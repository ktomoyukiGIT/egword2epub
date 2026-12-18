//! 青空文庫の注記のうち、egword の書き出しには出てこないが、書き足して使うもの。
//! くの字点・アクセント分解・青空文庫の形の図・返り点と訓点送り仮名・行内の画像・
//! 校訂の注記（底本では／ママ。本文には出さない）・本文終わり

use crate::basics::image_href;
use crate::context::Context;
use crate::ir::Node;
use crate::py::*;
use std::sync::LazyLock;

/// 行内の画像は Span の class にこの印で「名前・説明・種類」を入れておく
pub const IMG_MARK: char = '\u{E004}';

const IMAGE_EXT: &str = "(?:png|PNG|jpe?g|JPE?G|gif|GIF|svg|SVG|webp|WEBP)";

/// 青空文庫の形の図：［＃説明（fig.png、横322×縦250）入る］、［＃「キャプション」のキャプション付きの説明（fig.png）入る］
static STD_FIG_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new(&format!(
    "［＃(?:「([^」]*)」のキャプション付きの)?([^（「］]*)（([^、）]+?\\.{})(?:、[^）]*)?）入る］", IMAGE_EXT)));
/// 行の中の図（行の中に置いたときは、文字と並べて小さく出す）
static INLINE_FIG_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new(&format!(
    "(?:「([^」]*)」のキャプション付きの)?([^（「］]*)（([^、）]+?\\.{})(?:、[^）]*)?）入る(?:：(.*))?", IMAGE_EXT)));
/// 画像外字（SoraEPUB の書き方）：※［＃画像外字（a.png）：説明］
static IMG_GAIJI_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("画像外字（([^）]+)）(?:：(.*))?"));
/// 返り点：一二三四・上中下・甲乙丙丁・天地人とレ点（一レ・上レ など）
static KAERITEN_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(?:[一二三四上中下甲乙丙丁天地人]レ?|レ)"));
/// 訓点送り仮名：［＃（ヲ）］
static OKURI_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("（([^（）]+)）"));
static ACCENT_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("〔([\\x20-\\x7E]+)〕"));

/// 変換の前に、テキスト全体に施す（行の数は変えない）
pub fn preprocess(text: &str) -> String {
    let t = text.replace("／″＼", "〴〵").replace("／＼", "〳〵");
    let t = ACCENT_RE.sub_fn(&t, 0, |m| {
        let s = g(m, 1).unwrap();
        let out = decompose(s);
        if out == s { format!("〔{}〕", s) } else { out }
    });
    // 一行だけの青空文庫の形の図を、このアプリの形（［＃図（名前）入る：キャプション］）にする
    t.split('\n').map(|l| {
        let s = py_strip(l.trim_end_matches('\r'));
        match STD_FIG_RE.fullmatch(s) {
            Some(m) => {
                let name = g(&m, 3).unwrap();
                // 前後の空白や改ページ記号は残す（頁の区切りを変えないため）
                let new = match g(&m, 1).filter(|c| !c.is_empty()) {
                    Some(cap) => format!("［＃図（{}）入る：{}］", name, cap),
                    None => format!("［＃図（{}）入る］", name),
                };
                l.replacen(s, &new, 1)
            }
            _ => l.to_string(),
        }
    }).collect::<Vec<_>>().join("\n")
}

/// アクセント分解（〔cafe'〕→ café）。分かる組み合わせがなければそのまま
pub fn decompose(s: &str) -> String {
    const PAIRS: &[(&str, &str)] = &[
        ("AE&", "Æ"), ("ae&", "æ"), ("OE&", "Œ"), ("oe&", "œ"), ("s&", "ß"), ("!@", "¡"), ("?@", "¿"),
        ("A`", "À"), ("E`", "È"), ("I`", "Ì"), ("O`", "Ò"), ("U`", "Ù"), ("a`", "à"), ("e`", "è"), ("i`", "ì"), ("o`", "ò"), ("u`", "ù"),
        ("A'", "Á"), ("E'", "É"), ("I'", "Í"), ("O'", "Ó"), ("U'", "Ú"), ("Y'", "Ý"), ("a'", "á"), ("e'", "é"), ("i'", "í"), ("o'", "ó"), ("u'", "ú"), ("y'", "ý"),
        ("A^", "Â"), ("E^", "Ê"), ("I^", "Î"), ("O^", "Ô"), ("U^", "Û"), ("a^", "â"), ("e^", "ê"), ("i^", "î"), ("o^", "ô"), ("u^", "û"),
        ("A:", "Ä"), ("E:", "Ë"), ("I:", "Ï"), ("O:", "Ö"), ("U:", "Ü"), ("a:", "ä"), ("e:", "ë"), ("i:", "ï"), ("o:", "ö"), ("u:", "ü"), ("y:", "ÿ"),
        ("A~", "Ã"), ("N~", "Ñ"), ("O~", "Õ"), ("a~", "ã"), ("n~", "ñ"), ("o~", "õ"),
        ("A&", "Å"), ("a&", "å"), ("C,", "Ç"), ("c,", "ç"), ("O/", "Ø"), ("o/", "ø"),
        ("A_", "Ā"), ("E_", "Ē"), ("I_", "Ī"), ("O_", "Ō"), ("U_", "Ū"), ("a_", "ā"), ("e_", "ē"), ("i_", "ī"), ("o_", "ō"), ("u_", "ū"),
    ];
    let mut out = String::new();
    let mut rest = s;
    'outer: while !rest.is_empty() {
        for (k, v) in PAIRS {
            if let Some(r) = rest.strip_prefix(k) { out.push_str(v); rest = r; continue 'outer; }
        }
        let c = rest.chars().next().unwrap();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

fn image_node(ctx: &mut Context, name: &str, alt: &str, kind: &str) -> Node {
    if !ctx.images_src.exists(name) {
        ctx.missing.push(name.into());
        ctx.warn(format!("画像が見つからない：{}", name));
        return Node::Text(format!("［図版未着：{}］", name));
    }
    ctx.add_image(name);
    Node::Span(format!("{m}{}{m}{}{m}{}", name, alt, kind, m = IMG_MARK), vec![Node::Text("〓".into())])
}

/// ※［＃画像外字（a.png）：説明］なら、行の中の画像
pub fn image_gaiji(ctx: &mut Context, body: &str) -> Option<Node> {
    let m = IMG_GAIJI_RE.fullmatch(body)?;
    Some(image_node(ctx, g(&m, 1).unwrap(), g(&m, 2).unwrap_or(""), "gaiji"))
}

pub fn render_image(cls: &str) -> String {
    let mut p = cls[IMG_MARK.len_utf8()..].split(IMG_MARK);
    let (name, alt, kind) = (p.next().unwrap_or(""), p.next().unwrap_or(""), p.next().unwrap_or(""));
    format!("<img class=\"{}\" src=\"{}\" alt=\"{}\"/>", kind, image_href(name), esc(alt))
}

/// このモジュールで受け持つ行内の注記。受け持たなければ None
pub fn inline_annotation(ctx: &mut Context, nodes: &[Node], body: &str) -> Option<Vec<Node>> {
    let mut out = nodes.to_vec();
    // 校訂の注記：本文には出さない
    if body == "本文終わり" || body == "ママ" || body.contains("底本では") || body.ends_with("はママ") {
        return Some(out);
    }
    if KAERITEN_RE.is_full(body) {
        out.push(Node::Span("kaeriten".into(), vec![Node::Text(body.into())]));
        return Some(out);
    }
    if let Some(m) = OKURI_RE.fullmatch(body) {
        out.push(Node::Span("kunten".into(), vec![Node::Text(g(&m, 1).unwrap().into())]));
        return Some(out);
    }
    if let Some(m) = INLINE_FIG_RE.fullmatch(body) {
        let alt = g(&m, 1).filter(|c| !c.is_empty()).or(g(&m, 5)).or(g(&m, 2)).unwrap_or("");
        let alt = if alt == "図" || alt == "挿絵" { "" } else { alt };
        out.push(image_node(ctx, g(&m, 3).unwrap(), alt, "inline-fig"));
        return Some(out);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kunoji_and_accent() {
        assert_eq!(preprocess("いろ／＼と、ぶら／″＼"), "いろ〳〵と、ぶら〴〵");
        assert_eq!(preprocess("〔cafe'〕と〔Ma:dchen〕"), "caféとMädchen");
        assert_eq!(preprocess("〔注〕と〔abc〕"), "〔注〕と〔abc〕");
        assert_eq!(decompose("oe&uvre, Espan~a, s&"), "œuvre, España, ß");
    }

    #[test]
    fn standard_figure_lines() {
        assert_eq!(preprocess("［＃挿絵（fig1.png、横322×縦250）入る］"), "［＃図（fig1.png）入る］");
        assert_eq!(preprocess("［＃「猫の絵」のキャプション付きの図（cat.jpg、横100×縦80）入る］\n次"), "［＃図（cat.jpg）入る：猫の絵］\n次");
        assert_eq!(preprocess("［＃図（a.png）入る：説明］"), "［＃図（a.png）入る：説明］");
    }
}
