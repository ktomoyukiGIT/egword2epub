//! JIS X 0213 の面区点番号から文字を引く（外字注記 ※［＃「…」、第3水準1-85-25］のため）。
//! 表は SoraEPUB と同じもの（Project X0213 の対応表の標準の Unicode の列だけ）。予約の位置や表にない位置は引けない
include!("jisx0213_table.rs");

/// 「1-85-25」「第3水準1-85-25」「第4水準2-12-34」を文字にする。読めない・表にないときは None
pub fn resolve(code: &str) -> Option<&'static str> {
    let code = code.trim();
    let (code, expected_plane) = if let Some(c) = code.strip_prefix("第3水準") { (c, Some(1)) }
        else if let Some(c) = code.strip_prefix("第4水準") { (c, Some(2)) }
        else { (code, None) };
    // 全角の数字とハイフンも読む
    let code: String = code.chars().map(|c| match c {
        '０'..='９' => char::from_u32(c as u32 - 0xFEE0).unwrap(),
        '－' | '‐' | '−' => '-',
        _ => c,
    }).collect();
    let parts: Vec<&str> = code.split('-').collect();
    if parts.len() != 3 || !matches!(parts[0], "1" | "2")
        || parts[1..].iter().any(|s| s.is_empty() || s.len() > 2 || !s.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let plane: u16 = parts[0].parse().ok()?;
    if expected_plane.is_some_and(|p| p != plane) { return None; }
    let ku: u16 = parts[1].parse().ok()?;
    let ten: u16 = parts[2].parse().ok()?;
    if !(1..=94).contains(&ku) || !(1..=94).contains(&ten) { return None; }
    let base = if plane == 1 { 0x20 } else { 0xa0 };
    let key = ((ku + base) << 8) | (ten + base);
    let i = MAPPING.binary_search_by_key(&key, |&(k, _)| k).ok()?;
    Some(MAPPING[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_points() {
        for (code, want) in [
            ("1-1-1", Some("\u{3000}")), ("1-94-94", Some("繫")), ("2-1-1", Some("𠂉")), ("2-94-86", Some("𪚲")),
            ("第3水準1-85-25", Some("\u{664c}")), ("第4水準2-1-1", Some("𠂉")), ("第3水準2-1-1", None),
            ("１－８５－２５", Some("\u{664c}")), ("2-94-94", None), ("1-13-80", None), ("1-0-1", None), ("1-95-1", None),
        ] {
            assert_eq!(resolve(code), want, "{}", code);
        }
        assert!(MAPPING.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
