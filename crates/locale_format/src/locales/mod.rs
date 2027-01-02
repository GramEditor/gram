use icu_locale::{Locale, locale};
use log::{error, info, warn};
use std::{borrow::Cow, sync::LazyLock};

// Import and expose the correct module for the platform.
cfg_select! {
    all(target_family = "unix", target_os = "macos") => {
        mod macos;
    }

    all(
        target_family = "unix",
        any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "dragonfly",
            target_os = "openbsd",
            target_os = "netbsd",
        )
    ) => {
        mod unix;
    }

    target_family = "windows" => {
        mod windows;
    }
}

fn parse_locale_from_str_with_patching(locale_str: &str) -> Option<Locale> {
    // Use `Cow` so we can avoid re-allocating anything if the locale is already BCP-47 well-formed.
    let mut locale_str = Cow::from(locale_str);

    if locale_str.contains('_') {
        warn!("Locale contains '_', which is not valid in the BCP-47 locale format.");
        locale_str = Cow::from(locale_str.replace('_', "-"));
    }

    if let Some(root_part) = locale_str.split_once('.').map(|(root_part, _)| root_part.to_owned()) {
        warn!("Locale contains '.', which indicates it is using an invalid subtag (maybe \".UTF-8\"?)");
        locale_str = Cow::from(root_part);
    }

    locale_str
        .parse::<Locale>()
        .inspect_err(|error| error!("Failed to parse string into locale ({locale_str:?}): {error:?}"))
        .ok()
}

fn determine_system_locale_time() -> Option<Locale> {
    let maybe_system_locale_time = cfg_select! {
        // macOS
        all(target_family = "unix", target_os = "macos") => {
            macos::system_locales().first()
        }

        // Unix
        all(
            target_family = "unix",
            any(
                target_os = "linux",
                target_os = "freebsd",
                target_os = "dragonfly",
                target_os = "openbsd",
                target_os = "netbsd",
            )
        ) => {
            unix::system_locale_override()
                .or_else(unix::system_locale_time)
                .or_else(unix::system_locale_fallback)
        }

        // Windows
        target_family = "windows" => {
            windows::system_locales().first()
        }
    };

    maybe_system_locale_time.and_then(parse_locale_from_str_with_patching)
}

static LOCALE_FALLBACK: Locale = locale!("en-US");

pub static SYSTEM_LOCALE_TIME: LazyLock<Locale> = LazyLock::new(|| {
    let system_locale_time = determine_system_locale_time().unwrap_or_else(|| {
        let locale_fallback = LOCALE_FALLBACK.clone();
        warn!("Failed to detect system locale for time, using fallback: {locale_fallback}");
        locale_fallback
    });

    info!("Using locale for time formatting: {system_locale_time}");

    system_locale_time
});

#[cfg(test)]
mod tests {
    use super::{determine_system_locale_time, parse_locale_from_str_with_patching};
    use icu_locale::locale;

    #[test]
    fn test_parse_posix_locale() {
        assert_eq!(
            parse_locale_from_str_with_patching("en_US.UTF-8"),
            Some(locale!("en-US"))
        );
    }

    #[test]
    fn test_load_system_locale() {
        determine_system_locale_time()
            .expect("failed to detemine system locale; this is an error if your system is using a well-known locale");
    }
}
