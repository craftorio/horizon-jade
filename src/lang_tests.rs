//! The language files: Russian and Ukrainian have every English line, with the same places for values.

use std::collections::BTreeMap;

fn lang(code: &str) -> BTreeMap<String, String> {
    let path = format!(
        "{}/assets/jade/lang/{code}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    mod_api::serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn ru_and_uk_have_every_en_key() {
    let en = lang("en_us");
    assert!(!en.is_empty());
    for code in ["ru_ru", "uk_ua"] {
        let other = lang(code);
        let missing: Vec<&String> = en.keys().filter(|k| !other.contains_key(*k)).collect();
        assert!(missing.is_empty(), "{code}.json lacks {missing:?}");
        for (key, text) in &en {
            let places = |t: &str| t.matches('%').count();
            assert_eq!(places(text), places(&other[key]), "{key} in {code}.json");
        }
    }
}
