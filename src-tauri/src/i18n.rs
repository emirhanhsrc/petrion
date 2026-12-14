//! The interface language for menus, notifications and speech. Turkish text is
//! the key; the table is the one the web views use.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

const CODES: [&str; 5] = ["tr", "en", "de", "fr", "es"];
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set(code: &str) {
    CURRENT.store(CODES.iter().position(|c| *c == code).unwrap_or(1), Ordering::Relaxed);
}

pub fn code() -> &'static str {
    CODES[CURRENT.load(Ordering::Relaxed)]
}

fn table() -> &'static HashMap<String, [String; 4]> {
    static TABLE: OnceLock<HashMap<String, [String; 4]>> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../../src/locales/strings.json")).unwrap_or_default())
}

/// Unknown text, such as an operating system error, comes back unchanged.
pub fn t(key: &str) -> String {
    let column = CURRENT.load(Ordering::Relaxed).checked_sub(1);
    column.and_then(|c| table().get(key).map(|row| row[c].clone())).unwrap_or_else(|| key.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn table_parses_and_translates() {
        assert!(!super::table().is_empty());
        super::set("de");
        assert_eq!(super::t("Çıkış"), "Beenden");
        assert_eq!(super::t("no such text"), "no such text");
        super::set("tr");
    }
}
