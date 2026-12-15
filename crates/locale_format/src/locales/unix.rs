use crate::locales::LOCALE_FALLBACK;
use icu_locale::Locale;
use std::sync::LazyLock;

static SYSTEM_LOCALE_OVERRIDE: LazyLock<Option<Locale>> = LazyLock::new(|| {
    std::env::var("LC_ALL")
        .ok()
        .and_then(|env_lc_all| env_lc_all.parse::<Locale>().ok())
});

static SYSTEM_LOCALE_FALLBACK: LazyLock<Option<Locale>> = LazyLock::new(|| {
    std::env::var("LANG")
        .ok()
        .and_then(|env_lang| env_lang.parse::<Locale>().ok())
});

pub static SYSTEM_LOCALE_TIME: LazyLock<Locale> = LazyLock::new(|| {
    SYSTEM_LOCALE_OVERRIDE
        .clone()
        .or_else(|| std::env::var("LC_TIME").ok()?.parse::<Locale>().ok())
        .or_else(|| SYSTEM_LOCALE_FALLBACK.clone())
        .unwrap_or(LOCALE_FALLBACK.clone())
});
