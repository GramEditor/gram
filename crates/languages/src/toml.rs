use crate::helpers::{find_cached_server_binary, verify_metadata, write_metadata};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use gpui::AsyncApp;
use http_client::{
    github::{AssetKind, GitHubLspBinaryVersion, latest_github_release},
    github_download::download_server_binary,
};
use language::{LanguageServerName, LspAdapter, LspAdapterDelegate, LspInstaller, Toolchain};
use lsp::LanguageServerBinary;
use std::{collections::HashMap, path::PathBuf};
use util::fs::make_file_executable;

pub struct TombiLspAdapter;

#[cfg(target_os = "macos")]
impl TombiLspAdapter {
    const GITHUB_ASSET_KIND: AssetKind = AssetKind::TarGz;
    const OS_NAME: &str = "apple-darwin";
}

#[cfg(target_os = "linux")]
impl TombiLspAdapter {
    const GITHUB_ASSET_KIND: AssetKind = AssetKind::TarGz;
    const OS_NAME: &str = "unknown-linux-musl";
}

#[cfg(target_os = "windows")]
impl TombiLspAdapter {
    const GITHUB_ASSET_KIND: AssetKind = AssetKind::Zip;
    const OS_NAME: &str = "pc-windows-msvc";
}

impl TombiLspAdapter {
    const SERVER_NAME: LanguageServerName = LanguageServerName::new_static("tombi");

    fn binary(&self, path: PathBuf) -> LanguageServerBinary {
        LanguageServerBinary {
            path,
            arguments: vec!["lsp".into(), "-v".into()],
            env: Some(HashMap::<_, _>::from_iter([("NO_COLOR".into(), "true".into())])),
        }
    }
}

impl LspInstaller for TombiLspAdapter {
    type BinaryVersion = GitHubLspBinaryVersion;

    async fn check_if_user_installed(
        &self,
        delegate: &dyn LspAdapterDelegate,
        _: Option<Toolchain>,
        _: &AsyncApp,
    ) -> Option<LanguageServerBinary> {
        let path = delegate.which("tombi".as_ref()).await?;
        Some(self.binary(path))
    }

    async fn fetch_latest_server_version(
        &self,
        delegate: &dyn LspAdapterDelegate,
        pre_release: bool,
        _cx: &mut AsyncApp,
    ) -> Result<GitHubLspBinaryVersion> {
        let release = latest_github_release("tombi-toml/tombi", true, pre_release, delegate.http_client()).await?;

        let binary_version = release
            .tag_name
            .strip_prefix("v")
            .unwrap_or(&release.tag_name)
            .to_owned();

        let arch = match std::env::consts::ARCH {
            "aarch64" => "aarch64",
            "x86" => "x86",
            "x86_64" => "x86_64",
            other => return Err(anyhow!("unsupported architecture: {}", other)),
        };

        let asset_name = format!(
            "tombi-cli-{}-{}-{}.{}",
            binary_version,
            arch,
            Self::OS_NAME,
            match Self::GITHUB_ASSET_KIND {
                AssetKind::TarGz => "tar.gz",
                AssetKind::Zip => "zip",
                _ => unreachable!(),
            }
        );

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| anyhow!("no matching asset found for {}", asset_name))?;

        Ok(GitHubLspBinaryVersion {
            name: binary_version,
            url: asset.browser_download_url.clone(),
            digest: None,
        })
    }

    async fn fetch_server_binary(
        &self,
        version: GitHubLspBinaryVersion,
        container_dir: PathBuf,
        delegate: &dyn LspAdapterDelegate,
    ) -> Result<LanguageServerBinary> {
        let GitHubLspBinaryVersion {
            name: version_name,
            url,
            digest: expected_digest,
        } = version;

        let arch = match std::env::consts::ARCH {
            "aarch64" => "aarch64",
            "x86" => "x86",
            "x86_64" => "x86_64",
            other => return Err(anyhow!("unsupported architecture: {}", other)),
        };

        let path = if cfg!(windows) {
            container_dir.join("tombi.exe")
        } else {
            // The archive contains a top-level directory with this name.
            let asset_dir = format!("tombi-cli-{version_name}-{}-{}", arch, Self::OS_NAME);
            container_dir.join(&asset_dir).join("tombi")
        };

        let binary = self.binary(path.clone());

        if verify_metadata(&path, &path, &expected_digest, delegate).await {
            return Ok(binary);
        }

        download_server_binary(
            &*delegate.http_client(),
            &url,
            expected_digest.as_deref(),
            &container_dir, // extract into container_dir
            Self::GITHUB_ASSET_KIND,
        )
        .await?;

        make_file_executable(&path).await?;
        write_metadata(&path, expected_digest).await?;

        Ok(binary)
    }

    async fn cached_server_binary(
        &self,
        container_dir: PathBuf,
        _: &dyn LspAdapterDelegate,
    ) -> Option<LanguageServerBinary> {
        find_cached_server_binary(&container_dir, Some("tombi-cli-"), async |path| {
            let binary = path.join("tombi");
            if binary.is_file() { Some(binary) } else { None }
        })
        .await
        .map(|path| self.binary(path))
    }
}

#[async_trait(?Send)]
impl LspAdapter for TombiLspAdapter {
    fn name(&self) -> LanguageServerName {
        Self::SERVER_NAME
    }
}

pub struct TaploLspAdapter;

#[cfg(target_os = "macos")]
impl TaploLspAdapter {
    const OS_NAME: &str = "darwin";
}

#[cfg(target_os = "linux")]
impl TaploLspAdapter {
    const OS_NAME: &str = "linux";
}

#[cfg(target_os = "windows")]
impl TaploLspAdapter {
    const OS_NAME: &str = "windows";
}

impl TaploLspAdapter {
    const SERVER_NAME: LanguageServerName = LanguageServerName::new_static("taplo");

    fn binary(&self, path: PathBuf) -> LanguageServerBinary {
        LanguageServerBinary {
            path,
            arguments: vec!["lsp".into(), "stdio".into()],
            env: None,
        }
    }
}

impl LspInstaller for TaploLspAdapter {
    type BinaryVersion = GitHubLspBinaryVersion;

    async fn check_if_user_installed(
        &self,
        delegate: &dyn LspAdapterDelegate,
        _: Option<Toolchain>,
        _: &AsyncApp,
    ) -> Option<LanguageServerBinary> {
        let path = delegate.which("taplo".as_ref()).await?;
        Some(self.binary(path))
    }

    async fn fetch_latest_server_version(
        &self,
        delegate: &dyn LspAdapterDelegate,
        pre_release: bool,
        _cx: &mut AsyncApp,
    ) -> Result<GitHubLspBinaryVersion> {
        let release = latest_github_release("tamasfe/taplo", true, pre_release, delegate.http_client()).await?;

        let arch = match std::env::consts::ARCH {
            "aarch64" => "aarch64",
            "x86_64" => "x86_64",
            "x86" => "x86",
            other => return Err(anyhow!("unsupported architecture: {}", other)),
        };

        let asset_name = format!("taplo-{}-{}.gz", Self::OS_NAME, arch);

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| anyhow!("no matching asset found for {}", asset_name))?;

        Ok(GitHubLspBinaryVersion {
            name: release.tag_name.clone(),
            url: asset.browser_download_url.clone(),
            digest: None,
        })
    }

    async fn fetch_server_binary(
        &self,
        version: GitHubLspBinaryVersion,
        container_dir: PathBuf,
        delegate: &dyn LspAdapterDelegate,
    ) -> Result<LanguageServerBinary> {
        let GitHubLspBinaryVersion {
            name: version_name,
            url,
            digest: expected_digest,
        } = version;

        let path = container_dir.join(format!("taplo-{version_name}"));

        let binary = self.binary(path.clone());

        if verify_metadata(&path, &path, &expected_digest, delegate).await {
            return Ok(binary);
        }

        download_server_binary(
            &*delegate.http_client(),
            &url,
            expected_digest.as_deref(),
            &path,
            AssetKind::Gz,
        )
        .await?;

        make_file_executable(&path).await?;
        write_metadata(&path, expected_digest).await?;

        Ok(binary)
    }

    async fn cached_server_binary(
        &self,
        container_dir: PathBuf,
        _: &dyn LspAdapterDelegate,
    ) -> Option<LanguageServerBinary> {
        find_cached_server_binary(&container_dir, Some("taplo-"), async |path| Some(path.into()))
            .await
            .map(|path| self.binary(path))
    }
}

#[async_trait(?Send)]
impl LspAdapter for TaploLspAdapter {
    fn name(&self) -> LanguageServerName {
        Self::SERVER_NAME
    }
}
