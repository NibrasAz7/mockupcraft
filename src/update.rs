use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{io::Read, time::Duration};

pub const RELEASES_URL: &str = "https://github.com/NibrasAz7/mockupcraft/releases";
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/NibrasAz7/mockupcraft/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/NibrasAz7/mockupcraft/releases/download/";
const USER_AGENT: &str = concat!(
    "MockupCraft/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/NibrasAz7/mockupcraft)"
);
const MAX_RELEASE_JSON_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 64 * 1024;
const MAX_INSTALLER_BYTES: u64 = 100 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: Version,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

fn parse_release_json(json: &str) -> Result<(ReleaseInfo, bool), String> {
    let release: ApiRelease = serde_json::from_str(json)
        .map_err(|_| "GitHub returned an unreadable release response.".to_owned())?;
    if release.draft {
        return Err("The latest GitHub release is still a draft.".into());
    }
    let tag = release.tag_name.trim();
    let version_text = tag.strip_prefix(['v', 'V']).unwrap_or(tag);
    let version = Version::parse(version_text)
        .map_err(|_| format!("Release tag {tag} is not a semantic version."))?;
    if tag.len() > 80 || release.html_url.len() > 500 {
        return Err("GitHub returned implausible release metadata.".into());
    }
    let assets = release
        .assets
        .into_iter()
        .filter(|asset| asset.name.len() <= 160 && asset.browser_download_url.len() <= 1000)
        .map(|asset| ReleaseAsset {
            name: asset.name,
            download_url: asset.browser_download_url,
        })
        .collect();
    Ok((
        ReleaseInfo {
            tag_name: tag.to_owned(),
            version,
            html_url: release.html_url,
            assets,
        },
        release.prerelease,
    ))
}

/// Parse the latest-release response and return it only when it is a newer
/// stable semantic version than the running application.
pub fn newer_release(json: &str, current_version: &str) -> Result<Option<ReleaseInfo>, String> {
    let current = Version::parse(current_version)
        .map_err(|_| "The running application version is not semantic.".to_owned())?;
    let (release, prerelease) = parse_release_json(json)?;
    if prerelease || !release.version.pre.is_empty() || release.version <= current {
        return Ok(None);
    }
    Ok(Some(release))
}

pub fn windows_setup_asset(release: &ReleaseInfo) -> Option<&ReleaseAsset> {
    release.assets.iter().find(|asset| {
        asset.name.starts_with("MockupCraft-") && asset.name.ends_with("-Windows-x64-Setup.exe")
    })
}

fn checksum_asset(release: &ReleaseInfo) -> Option<&ReleaseAsset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == "SHA256SUMS.txt")
}

/// Extract the SHA-256 sum for one file from the release checksum manifest.
pub fn checksum_for(manifest: &str, filename: &str) -> Option<String> {
    for line in manifest.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        let name = name.trim_start_matches('*');
        if name == filename && hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(64);
    for byte in digest {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 15) as usize] as char);
    }
    output
}

fn agent(timeout_seconds: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_seconds)))
        .build()
        .into()
}

fn validate_download_url(url: &str) -> Result<(), String> {
    if url.starts_with(DOWNLOAD_PREFIX) && !url.bytes().any(|byte| byte.is_ascii_whitespace()) {
        Ok(())
    } else {
        Err("The release asset is not hosted at the expected GitHub release address.".into())
    }
}

fn download_limited(url: &str, limit: u64, timeout_seconds: u64) -> Result<Vec<u8>, String> {
    validate_download_url(url)?;
    let mut response = agent(timeout_seconds)
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|error| format!("Could not download the release file: {error}"))?;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("The release download was interrupted: {error}"))?;
    if bytes.len() as u64 > limit {
        return Err("The downloaded release file is unexpectedly large.".into());
    }
    Ok(bytes)
}

fn download_api_json() -> Result<String, String> {
    // The API URL is fixed and does not use the release-asset prefix, so call
    // ureq directly instead of download_limited.
    let mut response = agent(20)
        .get(LATEST_RELEASE_API)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("Could not check GitHub releases: {error}"))?;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_RELEASE_JSON_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("The release check was interrupted: {error}"))?;
    if bytes.len() as u64 > MAX_RELEASE_JSON_BYTES {
        return Err("GitHub returned an unexpectedly large release response.".into());
    }
    String::from_utf8(bytes).map_err(|_| "GitHub returned invalid release data.".into())
}

/// Check the public GitHub latest-release endpoint. The request contains only
/// the application name/version needed by GitHub; no project or artwork data
/// is sent.
pub fn check_latest_release(current_version: &str) -> Result<Option<ReleaseInfo>, String> {
    newer_release(&download_api_json()?, current_version)
}

/// Download the Windows setup program and verify it against the checksum file
/// published in the same release before the application offers to run it.
pub fn download_windows_installer(release: &ReleaseInfo) -> Result<(String, Vec<u8>), String> {
    let setup = windows_setup_asset(release)
        .ok_or("This release does not contain a Windows x64 installer.".to_owned())?;
    let checksums = checksum_asset(release)
        .ok_or("This release does not contain SHA256SUMS.txt.".to_owned())?;
    let manifest = download_limited(&checksums.download_url, MAX_CHECKSUM_BYTES, 20)?;
    let manifest = String::from_utf8(manifest)
        .map_err(|_| "The release checksum file is not valid UTF-8.".to_owned())?;
    let expected = checksum_for(&manifest, &setup.name)
        .ok_or("The release checksum file does not list the Windows installer.".to_owned())?;
    let bytes = download_limited(&setup.download_url, MAX_INSTALLER_BYTES, 120)?;
    let actual = sha256_hex(&bytes);
    if actual != expected {
        return Err("The downloaded installer does not match the release checksum.".into());
    }
    Ok((setup.name.clone(), bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_json(tag: &str) -> String {
        r#"{
              "tag_name": "{tag}",
              "html_url": "https://github.com/NibrasAz7/mockupcraft/releases/tag/{tag}",
              "draft": false,
              "prerelease": false,
              "assets": [
                {
                  "name": "MockupCraft-0.4.0-Windows-x64-Setup.exe",
                  "browser_download_url": "https://github.com/NibrasAz7/mockupcraft/releases/download/{tag}/MockupCraft-0.4.0-Windows-x64-Setup.exe"
                },
                {
                  "name": "SHA256SUMS.txt",
                  "browser_download_url": "https://github.com/NibrasAz7/mockupcraft/releases/download/{tag}/SHA256SUMS.txt"
                }
              ]
            }"#
        .replace("{tag}", tag)
    }

    #[test]
    fn newer_stable_release_is_reported() {
        let release = newer_release(&release_json("v0.4.0"), "0.3.0")
            .unwrap()
            .unwrap();
        assert_eq!(release.version, Version::parse("0.4.0").unwrap());
        assert!(windows_setup_asset(&release).is_some());
        assert!(checksum_asset(&release).is_some());
    }

    #[test]
    fn equal_and_older_releases_are_not_updates() {
        assert!(
            newer_release(&release_json("v0.3.0"), "0.3.0")
                .unwrap()
                .is_none()
        );
        assert!(
            newer_release(&release_json("v0.2.0"), "0.3.0")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn checksum_manifest_lookup_is_exact_and_lowercase() {
        let manifest = "8AFBE5D6539DCC66ED79609E803E3418424B4E58A6B42F6BF351CE6F5DE1F8C9  MockupCraft-0.3.0-Windows-x64-Setup.exe\ncc996c  other.zip\n";
        assert_eq!(
            checksum_for(manifest, "MockupCraft-0.3.0-Windows-x64-Setup.exe").as_deref(),
            Some("8afbe5d6539dcc66ed79609e803e3418424b4e58a6b42f6bf351ce6f5de1f8c9")
        );
        assert_eq!(checksum_for(manifest, "other.zip.exe"), None);
    }

    #[test]
    fn sha256_hex_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn malformed_release_is_rejected() {
        assert!(newer_release("not json", "0.3.0").is_err());
        assert!(newer_release(&release_json("release-notes"), "0.3.0").is_err());
    }
}
