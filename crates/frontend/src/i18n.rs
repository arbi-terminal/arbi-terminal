//! Interface language. Texts live in `locales/` (rust-i18n format v2: each
//! key holds one translation per language) and are looked up with
//! `t!("Key.sub")` in the current language (`use rust_i18n::t`). Look them up in
//! `render`, never store them in state, so they follow the language on the
//! next render. Exception: a kit input's placeholder is accepted only as ready
//! text (`InputState::set_placeholder`), so it follows the language only when
//! set again.

rust_i18n::i18n!("src/locales", fallback = "en");

const STARTUP_LANGUAGE: &str = "ru";

/// Selects the startup language. Call at startup, before anything renders.
pub(crate) fn init() {
    rust_i18n::set_locale(STARTUP_LANGUAGE);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    fn keys(locale: &str) -> BTreeSet<String> {
        super::_rust_i18n_backend()
            .messages_for_locale(locale)
            .unwrap_or_default()
            .into_iter()
            .map(|(key, _)| key.into_owned())
            .collect()
    }

    /// A text missing in one language would silently show the English
    /// fallback (or the bare key): catch it here instead.
    #[test]
    fn every_app_text_has_every_language() {
        let english = keys("en");
        assert!(!english.is_empty(), "no English texts loaded");
        assert!(
            english.iter().all(|key| key.is_ascii()),
            "translation identifiers must be ASCII"
        );
        let russian = keys("ru");
        assert_eq!(english, russian, "en and ru have different keys");
    }
}
