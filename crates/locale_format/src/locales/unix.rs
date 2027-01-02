use std::sync::LazyLock;

pub fn system_locale_override() -> Option<&'static str> {
    pub static SYSTEM_LOCALE_OVERRIDE: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("LC_ALL").ok());
    SYSTEM_LOCALE_OVERRIDE.as_deref()
}

pub fn system_locale_fallback() -> Option<&'static str> {
    pub static SYSTEM_LOCALE_FALLBACK: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("LANG").ok());
    SYSTEM_LOCALE_FALLBACK.as_deref()
}

pub fn system_locale_time() -> Option<&'static str> {
    pub static SYSTEM_LOCALE_TIME: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("LC_TIME").ok());
    SYSTEM_LOCALE_TIME.as_deref()
}
