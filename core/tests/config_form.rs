//! 設定の画面の中身が Python 版（conftoml.py）と同じか（Python 版で記録したもの）
use egword_core::conftoml::{check_config, dump_toml, form_from_config, form_to_config, ConfigForm};
use egword_core::parse_config;
use serde_json::Value as J;

#[test]
fn config_forms_match_python() {
    let fx: Vec<J> = serde_json::from_str(include_str!("fixtures/config.json")).unwrap();
    let css = |n: &str| n == "book.css";
    let mut n = 0;
    for case in &fx {
        let name = case["name"].as_str().unwrap();
        let data = parse_config(case["text"].as_str().unwrap()).unwrap();
        let form = form_from_config(&data);
        let want: ConfigForm = serde_json::from_value(case["form"].clone()).unwrap();
        assert_eq!(form, want, "form {}", name);
        let probs: Vec<String> = serde_json::from_value(case["problems"].clone()).unwrap();
        assert_eq!(check_config(&data, &css), probs, "problems {}", name);
        for e in case["edits"].as_array().unwrap() {
            let mut f = serde_json::to_value(&form).unwrap();
            for (k, v) in e["change"].as_object().unwrap() { f[k] = v.clone(); }
            let f: ConfigForm = serde_json::from_value(f).unwrap();
            let d = form_to_config(&data, &f);
            assert_eq!(dump_toml(&d), e["dump"].as_str().unwrap(), "dump {} / {}", name, e["name"]);
            let probs: Vec<String> = serde_json::from_value(e["problems"].clone()).unwrap();
            assert_eq!(check_config(&d, &css), probs, "problems {} / {}", name, e["name"]);
            // 書き出したものを読み直すと同じ設定になる
            assert_eq!(parse_config(&dump_toml(&d)).unwrap(), d, "reparse {} / {}", name, e["name"]);
            n += 1;
        }
    }
    assert_eq!(n, 42);
}

#[test]
fn json_keeps_dates() {
    let d = parse_config("[book]\ndate = 2026-01-02\nx = 1.5\n").unwrap();
    let j = egword_core::conftoml::table_to_json(&d);
    let back = egword_core::conftoml::table_from_json(&j).unwrap();
    assert_eq!(back, d);
    assert!(dump_toml(&back).contains("date = 2026-01-02"));
}

#[test]
fn proof_items_round_trip() {
    let css = |_: &str| true;
    let d = parse_config("[proof]\nperiod_before_close = false\nellipsis = true\n").unwrap();
    let mut f = form_from_config(&d);
    assert_eq!(f.proof_off, vec!["period_before_close".to_string()]);
    assert!(check_config(&d, &css).is_empty());
    // 切った項目だけ false で書き、見る項目は消す
    f.proof_off = vec!["space_after_mark".into(), "period_before_close".into()];
    let out = dump_toml(&form_to_config(&d, &f));
    assert!(out.ends_with("\n[proof]\nspace_after_mark = false\nperiod_before_close = false\n"), "{out}");
    f.proof_off.clear();
    assert!(!dump_toml(&form_to_config(&d, &f)).contains("[proof]"));
    // 書き損じ
    let bad = parse_config("[proof]\nfoo = false\ndash = \"no\"\n").unwrap();
    assert_eq!(check_config(&bad, &css), vec!["[proof] の項目「dash、foo」は使えません（校正の項目を true か false で書きます）。".to_string()]);
    // [proof] があっても変換できる
    let input = egword_core::ConvertInput { text: "本文\n", encoding: egword_core::TextEncoding::Utf8, config: &d, css: None,
        fallback_title: "t", images: &egword_core::DirImages(std::path::PathBuf::from("/nonexistent")), modified: "2026-01-01T00:00:00Z" };
    assert!(egword_core::build_book(&input).is_ok());
}
