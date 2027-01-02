//! Repair a missing bundled CLI in this user's app folder. Never run a package script.
use super::Swy;
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha512};
use std::path::{Path, PathBuf};

fn package(os: &str, arch: &str) -> Result<(&'static str, &'static str)> {
    match (os, arch) {
        ("linux", "x86_64") => Ok(("linux-x64", "swy")),
        ("linux", "aarch64") => Ok(("linux-arm64", "swy")),
        ("windows", "x86_64") => Ok(("win32-x64", "swy.exe")),
        ("windows", "aarch64") => Ok(("win32-arm64", "swy.exe")),
        _ => anyhow::bail!("Unsupported Swytchcode platform"),
    }
}

fn target() -> Result<(&'static str, &'static str)> {
    package(std::env::consts::OS, std::env::consts::ARCH)
}

pub(super) fn location() -> Result<PathBuf> {
    let (_, exe) = target()?;
    let dirs =
        directories::ProjectDirs::from("tech", "TTox", "SwytchFlow").context("No home folder")?;
    let dir = std::env::var_os("SWYTCHFLOW_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs.data_dir().to_owned());
    Ok(dir.join("tools").join(exe))
}

fn unpack(bytes: &[u8], expected: &str, dest: &Path) -> Result<()> {
    ensure!(
        STANDARD.encode(Sha512::digest(bytes)) == expected,
        "Swytchcode integrity check failed"
    );
    let dir = dest.parent().context("Missing tools folder")?;
    std::fs::create_dir_all(dir)?;
    let meta = dir.symlink_metadata()?;
    ensure!(meta.is_dir(), "Expected a private tools directory");
    crate::restrict(dir);
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
    let mut found = false;
    for item in archive.entries()? {
        let mut entry = item?;
        let path = entry.path()?;
        if path.parent() != Some(Path::new("package/bin"))
            || !path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("swytchcode"))
        {
            continue;
        }
        ensure!(
            !found
                && entry.header().entry_type().is_file()
                && (1..=96 * 1024 * 1024).contains(&entry.size()),
            "Unexpected CLI file"
        );
        ensure!(
            std::io::copy(&mut entry, &mut file)? == entry.size(),
            "Incomplete CLI file"
        );
        found = true;
    }
    ensure!(found, "Missing CLI file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o700))?;
    }
    file.as_file().sync_all()?;
    file.persist(dest)?;
    Ok(())
}

impl Swy {
    /// The window supplies no URL, arguments or file path.
    pub fn install_private() -> Result<()> {
        download(&location()?)
    }
}

fn download(dest: &Path) -> Result<()> {
    let (platform, _) = target()?;
    let pins: serde_json::Value =
        serde_json::from_str(include_str!("../../../../scripts/swy-pins.json"))?;
    let version = pins["version"].as_str().context("Missing version")?;
    let digest = pins["sha512"][platform]
        .as_str()
        .context("Missing digest")?;
    let name = format!("swytchcode-cli-{platform}");
    let url = format!("https://registry.npmjs.org/{name}/-/{name}-{version}.tgz");
    let agent = crate::tls::agent()
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(90)))
        .build()
        .new_agent();
    let mut response = agent.get(url).call()?;
    ensure!(response.status().is_success(), "Download failed");
    let bytes = response
        .body_mut()
        .with_config()
        .limit(48 * 1024 * 1024)
        .read_to_vec()?;
    unpack(&bytes, digest, dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_desktop_target_has_a_release_pin() {
        let pins: serde_json::Value =
            serde_json::from_str(include_str!("../../../../scripts/swy-pins.json")).unwrap();
        for os in ["linux", "windows"] {
            for arch in ["aarch64", "x86_64"] {
                let (key, name) = package(os, arch).unwrap();
                assert_eq!(name.ends_with(".exe"), os == "windows");
                assert_eq!(
                    STANDARD
                        .decode(pins["sha512"][key].as_str().unwrap())
                        .unwrap()
                        .len(),
                    64
                );
            }
        }
        assert!(package("linux", "x86").is_err());
    }

    #[test]
    fn failed_verification_keeps_the_previous_file() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("swy");
        std::fs::write(&dest, b"previous").unwrap();
        let bad = b"invalid archive";
        assert!(unpack(bad, "wrong", &dest)
            .unwrap_err()
            .to_string()
            .contains("integrity"));
        assert!(unpack(bad, &STANDARD.encode(Sha512::digest(bad)), &dest).is_err());
        assert_eq!(std::fs::read(dest).unwrap(), b"previous");
    }

    #[test]
    #[ignore = "downloads the pinned package into a temporary directory"]
    fn real_package_matches_the_desktop_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join(target().unwrap().1);
        download(&dest).unwrap();
        let installed = std::fs::read(dest).unwrap();
        let built = std::fs::read(std::env::var_os("SF_TEST_SIDECAR").unwrap()).unwrap();
        assert!(installed == built, "installed binary differs from release");
    }
}
