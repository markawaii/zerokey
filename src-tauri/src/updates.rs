//! Read-only checks against the project's public, stable GitHub releases.
use semver::Version;
#[cfg(any(feature = "desktop", test))]
use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub available_version: Option<String>,
}

#[cfg(any(feature = "desktop", test))]
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[cfg(any(feature = "desktop", test))]
#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
}

pub fn release_url(version: &str) -> Result<String, String> {
    let parsed =
        Version::parse(version).map_err(|_| "Versión de actualización inválida.".to_string())?;
    if !parsed.pre.is_empty() || !parsed.build.is_empty() {
        return Err("Versión de actualización inválida.".into());
    }
    Ok(format!(
        "https://github.com/markawaii/zerokey/releases/tag/v{parsed}"
    ))
}

#[cfg(any(feature = "desktop", test))]
fn evaluate(release: Release, current: &str, os: &str) -> Result<UpdateStatus, String> {
    let mut status = UpdateStatus {
        current_version: current.into(),
        available_version: None,
    };
    if release.draft || release.prerelease {
        return Ok(status);
    }
    let Some(tag) = release.tag_name.strip_prefix('v') else {
        return Ok(status);
    };
    let Ok(version) = Version::parse(tag) else {
        return Ok(status);
    };
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Ok(status);
    }
    let installed =
        Version::parse(current).map_err(|_| "Versión instalada inválida.".to_string())?;
    if version <= installed {
        return Ok(status);
    }
    // Do not advertise an empty release while its installers are still uploading.
    let ready = release.assets.iter().any(|asset| {
        if asset.state != "uploaded" || asset.size == 0 {
            return false;
        }
        let v = version.to_string();
        match os {
            "windows" => {
                asset.name == format!("ZeroKey_{v}_x64-setup.exe")
                    || asset.name == format!("ZeroKey_{v}_x64_en-US.msi")
            }
            "linux" => {
                asset.name == format!("ZeroKey_{v}_amd64.deb")
                    || asset.name == format!("ZeroKey-{v}-1.x86_64.rpm")
            }
            _ => false,
        }
    });
    if ready {
        status.available_version = Some(version.to_string());
    }
    Ok(status)
}

#[cfg(feature = "desktop")]
pub async fn check() -> Result<UpdateStatus, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("ZeroKey/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "No se pudo preparar la búsqueda de actualizaciones.".to_string())?;
    let mut response = client
        .get("https://api.github.com/repos/markawaii/zerokey/releases/latest")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| {
            "No se pudo conectar con GitHub. Revisa tu conexión e inténtalo de nuevo.".to_string()
        })?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateStatus {
            current_version: env!("CARGO_PKG_VERSION").into(),
            available_version: None,
        });
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN
        || response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err("GitHub limitó temporalmente las consultas. Inténtalo más tarde.".into());
    }
    if !response.status().is_success() {
        return Err("GitHub no pudo responder a la búsqueda de actualizaciones.".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "No se pudo leer la respuesta de GitHub.".to_string())?
    {
        if body.len() + chunk.len() > 1024 * 1024 {
            return Err("La respuesta de GitHub es demasiado grande.".into());
        }
        body.extend_from_slice(&chunk);
    }
    let release = serde_json::from_slice(&body)
        .map_err(|_| "La respuesta de GitHub no es válida.".to_string())?;
    evaluate(release, env!("CARGO_PKG_VERSION"), std::env::consts::OS)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str, name: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: name.into(),
                state: "uploaded".into(),
                size: 123,
            }],
        }
    }
    #[test]
    fn compares_semantic_versions_and_requires_matching_installer() {
        assert_eq!(
            evaluate(
                release("v0.2.10", "ZeroKey_0.2.10_x64-setup.exe"),
                "0.2.9",
                "windows"
            )
            .unwrap()
            .available_version
            .as_deref(),
            Some("0.2.10")
        );
        for current in ["0.2.10", "0.3.0"] {
            assert!(evaluate(
                release("v0.2.10", "ZeroKey_0.2.10_x64-setup.exe"),
                current,
                "windows"
            )
            .unwrap()
            .available_version
            .is_none());
        }
        assert!(evaluate(
            release("v0.3.0", "ZeroKey_0.3.0_amd64.deb"),
            "0.2.2",
            "windows"
        )
        .unwrap()
        .available_version
        .is_none());
        assert!(evaluate(
            release("v0.3.0", "ZeroKey_0.3.0_amd64.deb"),
            "0.2.2",
            "linux"
        )
        .unwrap()
        .available_version
        .is_some());
        assert!(evaluate(
            release("v0.3.0", "ZeroKey-0.3.0-1.x86_64.rpm"),
            "0.2.2",
            "linux"
        )
        .unwrap()
        .available_version
        .is_some());
    }
    #[test]
    fn ignores_prereleases_drafts_empty_and_legacy_latest() {
        for tag in ["latest", "v0.3.0-beta.1", "vgarbage"] {
            assert!(evaluate(
                release(tag, "ZeroKey_0.3.0_x64-setup.exe"),
                "0.2.2",
                "windows"
            )
            .unwrap()
            .available_version
            .is_none());
        }
        for kind in [0, 1, 2, 3] {
            let mut r = release("v0.3.0", "ZeroKey_0.3.0_x64-setup.exe");
            match kind {
                0 => r.draft = true,
                1 => r.prerelease = true,
                2 => r.assets[0].size = 0,
                _ => r.assets[0].state = "new".into(),
            }
            assert!(evaluate(r, "0.2.2", "windows")
                .unwrap()
                .available_version
                .is_none());
        }
    }
    #[test]
    fn release_links_cannot_open_arbitrary_urls() {
        assert_eq!(
            release_url("0.2.10").unwrap(),
            "https://github.com/markawaii/zerokey/releases/tag/v0.2.10"
        );
        for value in [
            "https://example.com",
            "0.3.0/../../",
            "0.3.0-beta",
            "0.3.0+extra",
        ] {
            assert!(release_url(value).is_err());
        }
    }
}
