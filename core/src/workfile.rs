//! 作業ファイル（.e2eproj）：本文・書誌（設定の TOML）・CSS・画像フォルダの場所を一つにまとめる。
//! 中身は UTF-8 の TOML。本文や設定はそのまま文字列として持つので、開いて読める。
//! 場所は絶対パスを主にし、作業ファイルからの相対パスも添える（ファイルを動かしても、どちらかで見つかるように）
use serde::{Deserialize, Serialize};

/// 形式の版。上げるのは、前の版で読めなくなる変更をしたときだけ
pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct PathRef {
    /// 絶対パス
    #[serde(default)]
    pub path: String,
    /// 作業ファイルのあるフォルダからの相対パス（分からなければ空）
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rel: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct Named {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct TextMeta {
    /// 本文の名前（書き出すときの既定の名前など）
    #[serde(default)]
    pub name: String,
    /// 本文を取り込んだテキスト（egword の書き出し）。取り込み直すときに使う
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<PathRef>,
    /// 取り込んだときの文字コードと改行（本文をテキストに書き出すときに合わせる）
    #[serde(default)]
    pub encoding: String,
    #[serde(default)]
    pub crlf: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct Body {
    #[serde(default)]
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct WorkFile {
    /// 形式の版（egword2EPUB の作業ファイルの印も兼ねる）
    pub egword2epub_work: u32,
    /// 保存したアプリの版
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub text: TextMeta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<PathRef>,
    /// 書誌など（設定ファイルの TOML をそのまま）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<Named>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css: Option<Named>,
    /// 本文（最後に置く）
    #[serde(default)]
    pub body: Body,
}

impl Default for WorkFile {
    fn default() -> Self {
        WorkFile { egword2epub_work: FORMAT, app: String::new(), text: TextMeta::default(), images: None,
                   config: None, css: None, body: Body::default() }
    }
}

const HEAD: &str = "# egword2EPUB の作業ファイル（本文・書誌・CSS・画像フォルダの場所）\n# 本文は最後の [body] にあります。\n\n";

pub fn dump(w: &WorkFile) -> Result<String, String> {
    let s = toml::to_string_pretty(w).map_err(|e| e.to_string())?;
    Ok(format!("{HEAD}{s}"))
}

pub fn load(text: &str) -> Result<WorkFile, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let w: WorkFile = toml::from_str(text).map_err(|e| format!("作業ファイルとして読めません：{e}"))?;
    if w.egword2epub_work > FORMAT {
        return Err(format!("新しい版の egword2EPUB で作った作業ファイルです（形式 {}）。アプリを新しくしてください", w.egword2epub_work));
    }
    if w.egword2epub_work == 0 { return Err("egword2EPUB の作業ファイルではありません".into()); }
    Ok(w)
}

/// 作業ファイルらしいか（先頭のほうに印があるか）
pub fn looks_like(text: &str) -> bool {
    text.lines().take(20).any(|l| l.trim_start().starts_with("egword2epub_work"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_keeps_everything() {
        let body = "第一章\n［＃改ページ］\n\u{c}頁\t表の列\r\n\"\"\"引用\"\"\"と '''も''' と \\ と ［＃注参照：n001］\n\n末尾の空行\n\n".to_string();
        let w = WorkFile {
            app: "0.4.0".into(),
            text: TextMeta { name: "本文.txt".into(), source: Some(PathRef { path: "/Users/a/本文.txt".into(), rel: "本文.txt".into() }),
                             encoding: "cp932".into(), crlf: true },
            images: Some(PathRef { path: "/Users/a/画像".into(), rel: "画像".into() }),
            config: Some(Named { name: "book.toml".into(), text: "title = \"本\"\n[epub]\ncss = \"a.css\"\n".into() }),
            css: Some(Named { name: "a.css".into(), text: "p { margin: 0; }\n/* \"\"\" */\n".into() }),
            body: Body { text: body },
            ..Default::default()
        };
        let s = dump(&w).unwrap();
        assert!(looks_like(&s));
        assert!(s.find("\n[body]\n").unwrap() > s.find("\n[css]\n").unwrap(), "{s}");
        assert_eq!(load(&s).unwrap(), w);
    }

    #[test]
    fn minimal_and_errors() {
        let w = load("egword2epub_work = 1\n").unwrap();
        assert_eq!(w.body.text, "");
        assert!(w.images.is_none());
        assert!(load("egword2epub_work = 99\n").unwrap_err().contains("新しい版"));
        assert!(load("title = 1\n").is_err());
        assert!(!looks_like("title = 1\n"));
    }
}
