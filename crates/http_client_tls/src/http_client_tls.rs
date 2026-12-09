use std::sync::OnceLock;

use rustls::ClientConfig;
use rustls_platform_verifier::ConfigVerifierExt;

static TLS_CONFIG: OnceLock<rustls::ClientConfig> = OnceLock::new();

#[allow(deprecated)]
pub fn tls_config() -> ClientConfig {
    TLS_CONFIG
        .get_or_init(|| {
            // This only errors if the default provider has already
            // been installed. We can ignore this `Result`.
            rustls::crypto::ring::default_provider().install_default().ok();

            ClientConfig::with_platform_verifier().expect("Could not get rustls client config")
        })
        .clone()
}
