//! 行内の注記（inline.py）

use crate::basics::*;
use crate::context::Context;
use crate::ir::*;
use crate::py::*;
use std::collections::HashSet;
use std::sync::LazyLock;

static URL_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(https?://[A-Za-z0-9\\-._~:/?#\\[\\]@!$&;=%+,]+[A-Za-z0-9/#=_\\-])"));
static MAIL_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("(?<![\\w.@/])([A-Za-z0-9._%+\\-]+@[A-Za-z0-9\\-]+(?:\\.[A-Za-z0-9\\-]+)+)"));
static XH_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("((?:Ｘ|X)\\s*[：:]\\s*)@([A-Za-z0-9_]{1,15})"));
static POSTFIX_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("「([^」]+)」[はに](.+)"));
/// ［＃「X」に「Y」のルビ］［＃「X」の左に「Y」のルビ］［＃「X」に「ママ」の注記］
static LEFT_POSTFIX_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("「([^」]+)」の左に(.+)"));
static NOTE_RUBY_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("「([^」]+)」(の左)?に「([^」]+)」の(ルビ|注記)"));
/// ［＃参照（ID）：表示］［＃外部リンク（URL）：表示］（SoraEPUB の拡張）
static XREF_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("参照（([A-Za-z0-9_\\-]{1,64})）：(.+)"));
static EXTLINK_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("外部リンク（(https?://[A-Za-z0-9\\-._~:/?#\\[\\]@!$&'()*+,;=%]+)）：(.+)"));
/// リンクは Span の class にこの印で href を入れておく（分けたり包んだりは Span と同じに扱える）
pub const LINK_MARK: char = '\u{E003}';
/// 範囲を包んだ印（このあとルビに置き換える）
const RUBY_MARK: &str = "\u{E002}";
pub static SIZE_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new(SIZE_PATTERN));
static GAIJI_UCS_RE: LazyLock<Rx> = LazyLock::new(|| Rx::new("U\\+([0-9A-Fa-f]{4,6})"));
static TAG_SPLIT: LazyLock<Rx> = LazyLock::new(|| Rx::new("(<[^>]+>)"));

/// 割注の中の改行（［＃改行］）を表す一字。割注を閉じるときに右の行と左の行に分ける
const WARI_BREAK: char = '\u{E000}';

/// 割注（［＃割り注］…［＃割り注終わり］）の中身を、右の行と左の行（Span "wr"）に分ける。
/// ［＃改行］があればそこで、なければ字数の半分で分ける
fn warichu(children: Vec<Node>) -> Vec<Node> {
    let p = plain(&children);
    let (a, mut b) = match p.find(WARI_BREAK) {
        Some(k) => {
            let (a, rest) = split_at(&children, k);
            let (_, b) = split_at(&rest, WARI_BREAK.len_utf8());
            (a, b)
        }
        None => {
            let n = p.chars().count();
            let k = p.char_indices().nth(n.div_ceil(2)).map_or(p.len(), |(i, _)| i);
            split_at(&children, k)
        }
    };
    strip_breaks(&mut b);
    vec![Node::Span("wr".into(), a), Node::Span("wr".into(), b)]
}

/// 残った割注の改行の印を取り除く。取り除いたら true
fn strip_breaks(nodes: &mut Vec<Node>) -> bool {
    let mut found = false;
    for n in nodes.iter_mut() {
        match n {
            Node::Text(s) if s.contains(WARI_BREAK) => {
                *s = s.replace(WARI_BREAK, "");
                found = true;
            }
            Node::Span(_, c) | Node::Ruby(c, _) => found |= strip_breaks(c),
            _ => {}
        }
    }
    found
}

fn size_end(body: &str) -> Option<&'static str> {
    match body { "小さな文字終わり" => Some("小さな文字"), "大きな文字終わり" => Some("大きな文字"), _ => None }
}

fn base_pattern() -> String {
    format!(concat!(
        "(?P<gaiji>※［＃(?P<gaiji_body>[^］]*)］)",
        "|(?P<ann>［＃(?P<ann_body>[^］]*)］)",
        "|(?P<per2>《《(?P<pname2>[^》]+)》》)",
        "|｜(?P<xbt>[^｜《]+)《﹅+》",
        "|｜(?P<xrb>[^｜《]+)《(?P<xrt>[^《》﹅]+)》",
        "|(?P<rb>{}+)《(?P<rt>[^《》﹅]+)》",
        "|(?P<bt>《(?P<dots>﹅+)》)",
        "|(?P<per>《(?P<pname>[^》]+)》)"), KANJI)
}

/// 注記の名前（「傍線」「１段階小さな文字」など）→ class
pub fn decoration_class(name: &str) -> Option<String> {
    if let Some(c) = decoration(name) { return Some(c.to_string()); }
    // 左に傍点・左に傍線など（縦書きでは左、横書きでは下に付く）
    if let Some(rest) = name.strip_prefix("左に") {
        if let Some(c) = decoration(rest).filter(|c| c.starts_with("bouten") || c.starts_with("bosen")) {
            return Some(format!("{} left", c));
        }
    }
    SIZE_RE.fullmatch(name).map(|m| size_class(g(&m, 1).unwrap(), g(&m, 2).unwrap()))
}

fn token_re<'c>(ctx: &'c mut Context) -> &'c Rx {
    if ctx.token_re.is_none() {
        let mut pat = base_pattern();
        for s in &ctx.systems { pat.push_str(&format!("|(?P<{}>{})", s.key, s.ref_pattern)); }
        ctx.token_re = Some(Rx::new(&pat));
    }
    ctx.token_re.as_ref().unwrap()
}

// ---------------------------------------------------------------- 解析

fn push_text(nodes: &mut Vec<Node>, s: &str) {
    if s.is_empty() { return; }
    if let Some(Node::Text(t)) = nodes.last_mut() { t.push_str(s); } else { nodes.push(Node::Text(s.to_string())); }
}

fn marks(nodes: &[Node], top: bool, out: &mut Vec<bool>) {
    for n in nodes {
        match n {
            Node::RangeMark { .. } => out.push(top),
            Node::Span(_, c) => marks(c, false, out),
            Node::Ruby(b, _) => marks(b, false, out),
            _ => {}
        }
    }
}

fn strip_marks(nodes: &[Node]) -> Vec<Node> {
    let mut out = Vec::new();
    for n in nodes {
        match n {
            Node::RangeMark { .. } => continue,
            Node::Span(cls, c) => out.push(Node::Span(cls.clone(), strip_marks(c))),
            Node::Ruby(b, rt) => out.push(Node::Ruby(strip_marks(b), rt.clone())),
            _ => out.push(n.clone()),
        }
    }
    out
}

fn resolve_ranges(ctx: &mut Context, nodes: Vec<Node>) -> Vec<Node> {
    let mut ms = Vec::new();
    marks(&nodes, true, &mut ms);
    if ms.is_empty() { return nodes; }
    if !ms.iter().all(|t| *t) {
        ctx.warn("範囲の文字飾りの注記が、ほかの文字飾りやルビの中にあるので無視した");
        return strip_marks(&nodes);
    }
    let mut out: Vec<Node> = Vec::new();
    let mut stack: Vec<(String, String, Vec<Node>)> = Vec::new();
    for n in nodes {
        if let Node::RangeMark { key, open, cls } = &n {
            if *open {
                stack.push((key.clone(), cls.clone(), std::mem::take(&mut out)));
            } else {
                if stack.last().map(|t| &t.0 != key).unwrap_or(true) {
                    ctx.warn(format!("［＃{}終わり］に対応する始まりがない（または入れ子が崩れている）", key));
                    continue;
                }
                let (_, cls, mut outer) = stack.pop().unwrap();
                let inner = std::mem::take(&mut out);
                let inner = if cls == "warichu" { warichu(inner) } else { inner };
                outer.push(Node::Span(cls, inner));
                out = outer;
            }
        } else {
            out.push(n);
        }
    }
    while let Some((key, _, mut outer)) = stack.pop() {
        ctx.warn(format!("［＃{}］が行の終わりまで閉じていない（文字飾りにしなかった）", key));
        outer.append(&mut out);
        out = outer;
    }
    out
}

fn gaiji(ctx: &mut Context, body: &str) -> String {
    if let Some(m) = GAIJI_UCS_RE.search(body) {
        if let Some(c) = u32::from_str_radix(g(&m, 1).unwrap(), 16).ok().and_then(char::from_u32) {
            return c.to_string();
        }
    }
    // JIS X 0213 の面区点番号（「説明」、第3水準1-85-25、…）。説明のあとの欄から探す
    for field in body.split('、').skip(1) {
        if let Some(c) = crate::jisx0213::resolve(field) { return c.to_string(); }
    }
    ctx.warn(format!("外字注記を〓にした（U+ の符号位置も、表にある JIS の面区点番号もない）：※［＃{}］", body));
    "〓".into()
}

/// Span(RUBY_MARK) をルビに置き換える（左のルビは lruby で包む）
fn mark_to_ruby(nodes: Vec<Node>, rt: &str, left: bool, cls: &str) -> Vec<Node> {
    nodes.into_iter().map(|n| match n {
        Node::Span(c, ch) if c == RUBY_MARK => {
            let r = Node::Ruby(ch, rt.to_string());
            let mut classes = vec![];
            if left { classes.push("lruby"); }
            if !cls.is_empty() { classes.push(cls); }
            if classes.is_empty() { r } else { Node::Span(classes.join(" "), vec![r]) }
        }
        Node::Span(c, ch) => Node::Span(c, mark_to_ruby(ch, rt, left, cls)),
        Node::Ruby(b, t) => Node::Ruby(mark_to_ruby(b, rt, left, cls), t),
        other => other,
    }).collect()
}

/// 後置注記の対象を、注記より前の同じ行から後ろ向きに探して包む。見つからなければ警告して None
fn wrap_target(ctx: &mut Context, nodes: &[Node], target: &str, cls: &str) -> Option<Vec<Node>> {
    match plain(nodes).rfind(target) {
        Some(k) => Some(wrap(nodes, k, k + target.len(), cls)),
        None => {
            ctx.warn(format!("後置注記の対象「{}」が、注記より前の同じ行に見つからない", target));
            None
        }
    }
}

fn annotation(ctx: &mut Context, mut nodes: Vec<Node>, body: &str) -> Vec<Node> {
    if let Some(m) = XREF_RE.fullmatch(body) {
        let (id, text) = (g(&m, 1).unwrap(), g(&m, 2).unwrap());
        match ctx.link_targets.get(id).cloned() {
            Some(file) => nodes.push(Node::Span(format!("{}{}#xref-{}{}xref", LINK_MARK, file, id, LINK_MARK), vec![Node::Text(text.into())])),
            None => {
                ctx.warn(format!("参照「{}」の参照先（［＃参照先：{}］）がない（リンクにしなかった）", id, id));
                push_text(&mut nodes, text);
            }
        }
        return nodes;
    }
    if let Some(m) = EXTLINK_RE.fullmatch(body) {
        nodes.push(Node::Span(format!("{}{}{}ext", LINK_MARK, g(&m, 1).unwrap(), LINK_MARK), vec![Node::Text(g(&m, 2).unwrap().into())]));
        return nodes;
    }
    if body.starts_with("参照（") || body.starts_with("外部リンク（") {
        ctx.warn(format!("リンクの書き方が読めない（ID は半角英数字・_・- の 64 字まで、URL は http:// か https:// で始まる半角）：［＃{}］", body));
    }
    if let Some(m) = NOTE_RUBY_RE.fullmatch(body) {
        let target = g(&m, 1).unwrap();
        let left = g(&m, 2).is_some();
        let rt = g(&m, 3).unwrap();
        let cls = if g(&m, 4) == Some("注記") { "chuki" } else { "" };
        return match wrap_target(ctx, &nodes, target, RUBY_MARK) {
            Some(wrapped) => mark_to_ruby(wrapped, rt, left, cls),
            None => nodes,
        };
    }
    if let Some(pm) = POSTFIX_RE.fullmatch(body) {
        if let Some(cls) = decoration_class(g(&pm, 2).unwrap()) {
            let target = g(&pm, 1).unwrap();
            return wrap_target(ctx, &nodes, target, &cls).unwrap_or(nodes);
        }
    }
    // ［＃「X」の左に傍点］など
    if let Some(m) = LEFT_POSTFIX_RE.fullmatch(body) {
        if let Some(cls) = decoration_class(&format!("左に{}", g(&m, 2).unwrap())) {
            let target = g(&m, 1).unwrap();
            return wrap_target(ctx, &nodes, target, &cls).unwrap_or(nodes);
        }
    }
    if let Some(n) = crate::aozora::inline_annotation(ctx, &nodes, body) {
        return n;
    }
    if body == "割り注" {
        nodes.push(Node::RangeMark { key: body.to_string(), open: true, cls: "warichu".into() });
        return nodes;
    }
    if body == "改行" {
        push_text(&mut nodes, &WARI_BREAK.to_string());
        return nodes;
    }
    if let Some(cls) = decoration_class(body) {
        let key = match SIZE_RE.fullmatch(body) {
            Some(m) => format!("{}文字", g(&m, 2).unwrap()),
            None => body.to_string(),
        };
        nodes.push(Node::RangeMark { key, open: true, cls });
        return nodes;
    }
    if let Some(stem) = body.strip_suffix("終わり") {
        let key = size_end(body).unwrap_or(stem);
        if decoration_class(key).is_some() || key == "小さな文字" || key == "大きな文字" || key == "割り注" {
            nodes.push(Node::RangeMark { key: key.to_string(), open: false, cls: String::new() });
            return nodes;
        }
    }
    ctx.warn(format!("未対応の注記を取り除いた：［＃{}］", body));
    nodes
}

/// 一行ぶんのテキストを行内要素の並びにする
pub fn parse_inline(ctx: &mut Context, text: &str) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut pos = 0;
    let caps: Vec<_> = token_re(ctx).finditer(text).collect();
    let keys: Vec<String> = ctx.systems.iter().map(|s| s.key.clone()).collect();
    for m in caps {
        push_text(&mut nodes, &text[pos..start(&m)]);
        pos = end(&m);
        if has(&m, "gaiji") {
            let body = gn(&m, "gaiji_body").unwrap();
            if let Some(n) = crate::aozora::image_gaiji(ctx, body) { nodes.push(n); continue; }
            let s = gaiji(ctx, body);
            push_text(&mut nodes, &s);
        } else if has(&m, "ann") {
            nodes = annotation(ctx, nodes, gn(&m, "ann_body").unwrap());
        } else if has(&m, "per2") {
            push_text(&mut nodes, &format!("《{}》", gn(&m, "pname2").unwrap()));
        } else if has(&m, "xbt") {
            nodes.push(Node::Span("bouten".into(), vec![Node::Text(gn(&m, "xbt").unwrap().into())]));
        } else if has(&m, "xrb") {
            nodes.push(Node::Ruby(vec![Node::Text(gn(&m, "xrb").unwrap().into())], gn(&m, "xrt").unwrap().into()));
        } else if has(&m, "rb") {
            let (rb, rt) = (gn(&m, "rb").unwrap(), gn(&m, "rt").unwrap());
            if ctx.periodicals.contains(rt) {
                push_text(&mut nodes, &format!("{}《{}》", rb, rt));
            } else {
                nodes.push(Node::Ruby(vec![Node::Text(rb.into())], rt.into()));
            }
        } else if has(&m, "bt") {
            let dots = gn(&m, "dots").unwrap();
            let n = dots.chars().count();
            let p = plain(&nodes);
            if p.chars().count() >= n && !suffix_chars(&p, n).contains(OBJ) {
                let k = p.len() - suffix_chars(&p, n).len();
                nodes = wrap(&nodes, k, p.len(), "bouten");
            } else {
                ctx.warn(format!("傍点《{}》の前に、傍点を付ける文字が足りない", dots));
            }
        } else if has(&m, "per") {
            let pname = gn(&m, "pname").unwrap();
            // 凡例の「《　》」のように中が空きだけのものは、記号そのものの話なので知らせない
            if !ctx.periodicals.contains(pname) && !py_strip(pname).is_empty() {
                let before = suffix_chars(&text[..start(&m)], 6);
                let tail = if before.is_empty() { "" } else { suffix_chars(before, 2) };
                ctx.warn(format!(
                    "「{b}《{p}》」はルビにしていない。漢字以外にルビを付けるときは「｜{t}…《{p}》」のように｜で範囲を示し、誌名なら《《{p}》》と書く",
                    b = before, p = pname, t = tail));
            }
            push_text(&mut nodes, &format!("《{}》", pname));
        } else {
            for k in &keys {
                if has(&m, k) {
                    let n = num(gn(&m, &format!("{}_n", k)).unwrap());
                    nodes.push(Node::NoteRef(k.clone(), n.to_string()));
                    break;
                }
            }
        }
    }
    push_text(&mut nodes, &text[pos..]);
    let mut nodes = resolve_ranges(ctx, nodes);
    if strip_breaks(&mut nodes) {
        ctx.warn("［＃改行］は割注（［＃割り注］…［＃割り注終わり］）の中でだけ使える（取り除いた）");
    }
    nodes
}

// ---------------------------------------------------------------- 生成

#[derive(Clone, Copy)]
pub struct RenderPos<'m> { pub pos: usize, pub mode: &'m str }

/// URL・メールアドレス・「X：@name」をリンクにする（既存の <a> の中は触らない）
pub fn autolink(buf: &str, kinds: &HashSet<String>) -> String {
    // URL には「://」、メールと X には「@」が要る。どちらもなければ、そのまま
    if !buf.contains("://") && !buf.contains('@') { return buf.to_string(); }
    let mut out = String::new();
    let mut in_a = false;
    for part in TAG_SPLIT.split(buf) {
        if part.starts_with('<') {
            if part.starts_with("<a ") { in_a = true; }
            if part.starts_with("</a") { in_a = false; }
            out.push_str(&part);
            continue;
        }
        let mut part = part;
        if !in_a && !part.is_empty() {
            if kinds.contains("url") {
                part = URL_RE.sub_fn(&part, 0, |m| { let u = g(m, 1).unwrap(); format!("<a class=\"ext\" href=\"{}\">{}</a>", u, u) });
            }
            if kinds.contains("mail") && !part.contains("<a ") {
                part = MAIL_RE.sub_fn(&part, 0, |m| { let u = g(m, 1).unwrap(); format!("<a class=\"ext\" href=\"mailto:{}\">{}</a>", u, u) });
            }
            if kinds.contains("x") {
                part = XH_RE.sub_fn(&part, 0, |m| format!("{}<a class=\"ext\" href=\"https://x.com/{}\">@{}</a>",
                                                          g(m, 1).unwrap(), g(m, 2).unwrap(), g(m, 2).unwrap()));
            }
        }
        out.push_str(&part);
    }
    out
}

fn render_ref(ctx: &mut Context, system: &str, n: &str, rp: RenderPos) -> String {
    let (cls, disp, popup) = { let s = ctx.system(system); (s.cls.clone(), s.display(n), s.popup) };
    let hit = ctx.resolve(system, n, rp.pos);
    if rp.mode != "body" {
        return match hit {
            Some(h) => format!("<a class=\"{}\" href=\"{}\">{}</a>", cls, ctx.notes_blocks[h].href(system, n), disp),
            None => format!("<span class=\"{}\">{}</span>", cls, disp),
        };
    }
    let scope = hit.map(|h| ctx.notes_blocks[h].scope(system)).unwrap_or_default();
    let mut rid = format!("{}ref{}{}", cls, scope, n);
    if let Some(c) = ctx.seen.get_mut(&rid) {
        *c += 1;
        rid = format!("{}-{}", rid, c);
    } else {
        ctx.seen.insert(rid.clone(), 1);
    }
    match hit {
        None => format!("<span class=\"{}\">{}</span>", cls, disp),
        Some(h) => format!("<a{} class=\"{}\" id=\"{}\" href=\"{}\">{}</a>",
                           if popup { " epub:type=\"noteref\" role=\"doc-noteref\"" } else { "" }, cls, rid,
                           ctx.notes_blocks[h].href(system, n), disp),
    }
}

pub fn render_inline(ctx: &mut Context, nodes: &[Node], rp: RenderPos) -> String {
    let mut out = String::new();
    let mut buf = String::new();
    for n in nodes {
        if let Node::Text(s) = n { buf.push_str(s); continue; }
        if !buf.is_empty() { out.push_str(&autolink(&esc_nq(&buf), &ctx.autolink)); buf.clear(); }
        match n {
            Node::Ruby(base, rt) => {
                let b = render_inline(ctx, base, rp);
                out.push_str(&format!("<ruby>{}<rt>{}</rt></ruby>", b, esc_nq(rt)));
            }
            Node::Span(cls, _) if cls.starts_with(crate::aozora::IMG_MARK) => {
                out.push_str(&crate::aozora::render_image(cls));
            }
            Node::Span(cls, c) if cls.starts_with(LINK_MARK) => {
                // リンクの中は自動リンクにしない
                let mut parts = cls[LINK_MARK.len_utf8()..].splitn(2, LINK_MARK);
                let (href, kind) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
                let saved = std::mem::take(&mut ctx.autolink);
                let b = render_inline(ctx, c, rp);
                ctx.autolink = saved;
                out.push_str(&format!("<a class=\"{}\" href=\"{}\">{}</a>", kind, esc(href), b));
            }
            Node::Span(cls, c) => {
                let b = render_inline(ctx, c, rp);
                out.push_str(&format!("<span class=\"{}\">{}</span>", cls, b));
            }
            Node::NoteRef(sys, num) => { let r = render_ref(ctx, sys, num, rp); out.push_str(&r); }
            _ => {}
        }
    }
    if !buf.is_empty() { out.push_str(&autolink(&esc_nq(&buf), &ctx.autolink)); }
    out
}

pub fn inline(ctx: &mut Context, text: &str, rp: RenderPos) -> String {
    let nodes = parse_inline(ctx, text);
    render_inline(ctx, &nodes, rp)
}
