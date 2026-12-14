// Import and expose the correct module for the platform.
cfg_select! {
    all(target_family = "unix", target_os = "macos") => {
        mod macos;
        pub use macos::*;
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
        pub use unix::*;
    }

    target_family = "windows" => {
        mod windows;
        pub use windows::*;
    }
}

static LOCALE_FALLBACK: icu_locale::Locale = icu_locale::locale!("en-US");
