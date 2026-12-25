use std::collections::HashSet;

use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;
use serde::Deserialize;
use velopack::VelopackAsset;

use crate::instance::Edition;

use super::UpdateError;

pub(super) const MAX_FEED_BYTES: u64 = 2 * 1024 * 1024;
pub(super) const MAX_PACKAGE_BYTES: u64 = 1024 * 1024 * 1024;
pub(super) const SIGNATURE_BYTES: u64 = 64;

// Macros, because `concat!` takes no constant.
macro_rules! linux_tags {
    () => {
        "linux-v"
    };
}
macro_rules! windows_tags {
    () => {
        "windows-v"
    };
}
/// What a Linux release's tag starts with, before its version.
pub(super) const LINUX_TAGS: &str = linux_tags!();
/// What a Windows release's tag starts with, before its version.
pub(super) const WINDOWS_TAGS: &str = windows_tags!();

#[derive(Clone, Copy)]
pub(super) enum Target {
    WindowsX64,
    WindowsArm64,
    LinuxX64,
    LinuxArm64,
}

#[derive(Clone, Copy)]
pub(super) struct Distribution {
    pub edition: Edition,
    pub target: Target,
}

impl Distribution {
    pub(super) fn tag_prefix(self) -> &'static str {
        match self.target {
            Target::WindowsX64 | Target::WindowsArm64 => concat!(windows_tags!(), "0."),
            Target::LinuxX64 | Target::LinuxArm64 => concat!(linux_tags!(), "0."),
        }
    }

    pub(super) fn channel(self) -> &'static str {
        match (self.edition, self.target) {
            (Edition::Bae, Target::WindowsX64) => "win",
            (Edition::Bae, Target::WindowsArm64) => "win-arm64",
            (Edition::Bae, Target::LinuxX64) => "linux-x64",
            (Edition::Bae, Target::LinuxArm64) => "linux-arm64",
            (Edition::Baeium, Target::WindowsX64) => "win-baeium",
            (Edition::Baeium, Target::WindowsArm64) => "win-baeium-arm64",
            (Edition::Baeium, Target::LinuxX64) => "linux-baeium-x64",
            (Edition::Baeium, Target::LinuxArm64) => "linux-baeium-arm64",
        }
    }

    /// The file name of the edition's program.
    pub(super) fn program(self) -> String {
        let name = self.edition.name();
        match self.target {
            Target::WindowsX64 | Target::WindowsArm64 => format!("{name}.exe"),
            Target::LinuxX64 | Target::LinuxArm64 => name.to_owned(),
        }
    }

    pub(super) fn feed_name(self) -> String {
        format!("releases.{}.json", self.channel())
    }

    pub(super) fn version(self, tag: &str) -> Result<Version, UpdateError> {
        let invalid = || UpdateError::Release(format!("Invalid release tag {tag:?}"));
        let minor = tag.strip_prefix(self.tag_prefix()).ok_or_else(invalid)?;
        let number: u64 = minor.parse().map_err(|error| {
            UpdateError::Release(format!("Invalid release tag {tag:?}. {error}"))
        })?;
        if number.to_string() != minor {
            return Err(invalid());
        }
        Ok(Version::new(0, number, 0))
    }
}

#[derive(Deserialize)]
pub(super) struct Release {
    pub id: u64,
    pub tag_name: String,
    pub draft: bool,
    pub prerelease: bool,
}

#[derive(Deserialize)]
pub(super) struct GithubAsset {
    pub name: String,
    pub size: u64,
}

pub(super) fn newest_release(
    distribution: Distribution,
    releases: impl IntoIterator<Item = Release>,
) -> Result<Release, UpdateError> {
    let mut newest = None;
    let mut seen = HashSet::new();
    for release in releases {
        if release.draft
            || release.prerelease
            || !release.tag_name.starts_with(distribution.tag_prefix())
        {
            continue;
        }
        let version = distribution.version(&release.tag_name)?;
        if !seen.insert(version.minor) {
            return Err(UpdateError::Release(format!("Duplicate release {}", release.tag_name)));
        }
        if newest.as_ref().is_none_or(|(current, _)| version > *current) {
            newest = Some((version, release));
        }
    }
    newest.map(|(_, release)| release).ok_or_else(|| {
        UpdateError::Release(format!("No stable release matches {}", distribution.channel()))
    })
}

pub(super) fn assets_by_name(assets: &[GithubAsset]) -> Result<(), UpdateError> {
    let mut seen = HashSet::new();
    for asset in assets {
        if !safe_basename(&asset.name) || !seen.insert(asset.name.to_ascii_lowercase()) {
            return Err(UpdateError::Release(format!(
                "Invalid or duplicate release asset {:?}",
                asset.name
            )));
        }
    }
    Ok(())
}

pub(super) fn asset_named<'a>(
    assets: &'a [GithubAsset],
    name: &str,
    limit: u64,
) -> Result<&'a GithubAsset, UpdateError> {
    let asset = assets
        .iter()
        .find(|asset| asset.name == name)
        .ok_or_else(|| UpdateError::Release(format!("The release lacks {name}")))?;
    if !(1..=limit).contains(&asset.size) {
        return Err(UpdateError::Release(format!("The release lists an invalid size for {name}")));
    }
    Ok(asset)
}

fn safe_basename(name: &str) -> bool {
    if name.len() > 200 || name.ends_with('.') {
        return false;
    }
    let bytes = name.as_bytes();
    bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.iter().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && !matches!(
            name.split('.').next().unwrap_or_default().to_ascii_uppercase().as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM0"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT0"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        )
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Feed {
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Asset {
    package_id: String,
    version: Version,
    #[serde(rename = "Type")]
    kind: String,
    file_name: String,
    #[serde(rename = "SHA256")]
    sha256: String,
    size: u64,
}

pub(super) struct VerifiedFeed {
    pub asset: VelopackAsset,
    pub hash: [u8; 32],
}

impl VerifiedFeed {
    pub(super) fn read(
        distribution: Distribution,
        key: &VerifyingKey,
        tag: &str,
        installed: &Version,
        bytes: &[u8],
        signature: &[u8],
    ) -> Result<Self, UpdateError> {
        let version = distribution.version(tag)?;
        let signature = Signature::from_slice(signature).map_err(UpdateError::Signature)?;
        let mut signed = format!("{tag}\n{}\n", distribution.channel()).into_bytes();
        signed.extend_from_slice(bytes);
        key.verify_strict(&signed, &signature).map_err(UpdateError::Signature)?;

        if version <= *installed {
            return Err(UpdateError::Release(format!(
                "Version {version} does not advance {installed}"
            )));
        }
        let feed: Feed = serde_json::from_slice(bytes).map_err(UpdateError::Feed)?;
        let mut names = HashSet::new();
        let mut candidates = Vec::new();
        for asset in feed.assets {
            if !safe_basename(&asset.file_name)
                || !names.insert(asset.file_name.to_ascii_lowercase())
            {
                return Err(UpdateError::Package(format!(
                    "Invalid or duplicate package name {:?}",
                    asset.file_name
                )));
            }
            if asset.package_id != distribution.edition.name() || asset.version > version {
                return Err(UpdateError::Package(
                    "The feed lists a different edition or a newer version than its tag".into(),
                ));
            }
            if asset.kind == "Full" && asset.version == version {
                candidates.push(asset);
            }
        }
        let [asset] = candidates.as_slice() else {
            return Err(UpdateError::Package(format!(
                "The feed must list one full package for {version}"
            )));
        };
        let mut hash = [0; 32];
        if !asset.file_name.ends_with("-full.nupkg")
            || !(1..=MAX_PACKAGE_BYTES).contains(&asset.size)
            || hex::decode_to_slice(&asset.sha256, &mut hash).is_err()
        {
            return Err(UpdateError::Package(format!("Invalid metadata for {}", asset.file_name)));
        }
        Ok(Self {
            asset: VelopackAsset {
                PackageId: asset.package_id.clone(),
                Version: version.to_string(),
                Type: asset.kind.clone(),
                FileName: asset.file_name.clone(),
                SHA256: asset.sha256.clone(),
                Size: asset.size,
                ..Default::default()
            },
            hash,
        })
    }
}
