use std::fs;

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

const SERVER: &str = "teal-lsp";
const REPO: &str = "KVadym-del/teal-lsp";
const DIR_PREFIX: &str = "teal-lsp-";

struct TealExtension {
    cached_binary_path: Option<String>,
}

impl TealExtension {
    fn server_binary(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
        configured: Option<String>,
    ) -> Result<String> {
        if let Some(path) = configured {
            return Ok(path);
        }
        if let Some(path) = worktree.which(SERVER) {
            return Ok(path);
        }
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|m| m.is_file()) {
                return Ok(path.clone());
            }
        }
        let path = self.download(id).or_else(|err| {
            installed_binary().ok_or_else(|| {
                format!(
                    "{SERVER}: could not download the language server ({err}). \
                     Download it from https://github.com/{REPO}/releases and put it \
                     on PATH, or set lsp.{SERVER}.binary.path in Zed settings."
                )
            })
        })?;
        self.cached_binary_path = Some(path.clone());
        Ok(path)
    }

    fn download(&self, id: &LanguageServerId) -> Result<String> {
        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = zed::latest_github_release(
            REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (os, arch) = zed::current_platform();
        let target = target_triple(os, arch)?;
        let (ext, file_type) = match os {
            zed::Os::Windows => ("zip", zed::DownloadedFileType::Zip),
            _ => ("tar.gz", zed::DownloadedFileType::GzipTar),
        };
        let version = release.version.trim_start_matches('v');
        let asset_name = format!("teal-lsp-{version}-{target}.{ext}");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release {} has no asset {asset_name}", release.version))?;

        let dir = format!("{DIR_PREFIX}{version}");
        let binary = binary_in(&dir, os);
        if !fs::metadata(&binary).is_ok_and(|m| m.is_file()) {
            zed::set_language_server_installation_status(
                id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            let _ = fs::remove_dir_all(&dir);
            zed::download_file(&asset.download_url, &dir, file_type)
                .map_err(|e| format!("failed to download {asset_name}: {e}"))?;
            if !fs::metadata(&binary).is_ok_and(|m| m.is_file()) {
                return Err(format!("{asset_name} does not contain {binary}"));
            }
            zed::make_file_executable(&binary)?;

            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.starts_with(DIR_PREFIX) && name != dir {
                        let _ = fs::remove_dir_all(entry.path());
                    }
                }
            }
        }
        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::None,
        );
        Ok(binary)
    }
}

fn target_triple(os: zed::Os, arch: zed::Architecture) -> Result<&'static str> {
    Ok(match (os, arch) {
        (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
        (zed::Os::Windows, zed::Architecture::Aarch64) => "aarch64-pc-windows-msvc",
        (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-musl",
        (zed::Os::Linux, zed::Architecture::Aarch64) => "aarch64-unknown-linux-musl",
        (zed::Os::Mac, zed::Architecture::X8664) => "x86_64-apple-darwin",
        (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
        (_, zed::Architecture::X86) => {
            return Err(format!("{SERVER} has no prebuilt binary for 32-bit x86"))
        }
    })
}

fn binary_in(dir: &str, os: zed::Os) -> String {
    match os {
        zed::Os::Windows => format!("{dir}/teal-lsp.exe"),
        _ => format!("{dir}/teal-lsp"),
    }
}

fn installed_binary() -> Option<String> {
    let (os, _) = zed::current_platform();
    let mut dirs: Vec<String> = fs::read_dir(".")
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(DIR_PREFIX))
        .collect();
    dirs.sort_by_key(|d| version_key(&d[DIR_PREFIX.len()..]));
    dirs.into_iter()
        .rev()
        .map(|d| binary_in(&d, os))
        .find(|b| fs::metadata(b).is_ok_and(|m| m.is_file()))
}

fn version_key(v: &str) -> Vec<u64> {
    v.split(['.', '-'])
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

impl zed::Extension for TealExtension {
    fn new() -> Self {
        TealExtension {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let configured = binary.as_ref().and_then(|b| b.path.clone());
        let command = self.server_binary(id, worktree, configured)?;

        let args = binary
            .as_ref()
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();

        let mut env = worktree.shell_env();
        if let Some(extra) = binary.and_then(|b| b.env) {
            env.extend(extra);
        }

        Ok(zed::Command { command, args, env })
    }
}

zed::register_extension!(TealExtension);
