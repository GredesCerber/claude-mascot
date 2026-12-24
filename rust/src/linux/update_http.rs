//! HTTPS to GitHub and nowhere else, and a checked copy of the new version
//! beside the running one. The list of trusted authorities is part of the
//! program: it does not depend on what a distribution has installed.

use super::{
    download_path, release_answer, validate_download_metadata, validate_repository, ReleaseInfo,
    StagedUpdate, MAX_EXECUTABLE_SIZE, MAX_JSON_SIZE,
};
use crate::update_apply;
use std::time::{Duration, Instant};
use ureq::http::Uri;

const DEADLINE: Duration = Duration::from_secs(180);
const MOST_REDIRECTS: usize = 5;

pub(crate) fn fetch_latest_json(repo: &str) -> Result<String, String> {
    validate_repository(repo)?;
    #[cfg(debug_assertions)]
    if let Some(folder) = rehearsal() {
        return std::fs::read_to_string(folder.join("latest.json")).map_err(|e| e.to_string());
    }
    let (status, bytes) = get(
        &format!("https://api.github.com/repos/{repo}/releases/latest"),
        "application/vnd.github+json",
        MAX_JSON_SIZE,
    )?;
    release_answer(status, bytes)
}

pub(crate) fn download_and_stage(
    repo: &str,
    release: &ReleaseInfo,
) -> Result<StagedUpdate, String> {
    validate_repository(repo)?;
    validate_download_metadata(repo, release)?;
    // Before anything is loaded: may this copy be replaced at all?
    update_apply::possible()?;
    let bytes = asset(repo, release)?;
    if bytes.len() as u64 != release.size {
        return Err(format!(
            "Downloaded size mismatch: expected {}, received {}",
            release.size,
            bytes.len()
        ));
    }
    let executable = update_apply::stage(&bytes, &release.sha256, &release.version)?;
    Ok(StagedUpdate {
        kind: release.kind,
        executable_sha256: None,
        executable,
        sha256: release.sha256.clone(),
        version: release.version.clone(),
    })
}

fn asset(repo: &str, release: &ReleaseInfo) -> Result<Vec<u8>, String> {
    let name = release.kind.asset_name(&release.version);
    #[cfg(debug_assertions)]
    if let Some(folder) = rehearsal() {
        return std::fs::read(folder.join(name)).map_err(|e| e.to_string());
    }
    let (status, bytes) = get(
        &format!(
            "https://github.com{}",
            download_path(repo, &release.tag, &name)
        ),
        "application/octet-stream",
        MAX_EXECUTABLE_SIZE,
    )?;
    if status != 200 {
        return Err(format!("GitHub release download returned HTTP {status}"));
    }
    Ok(bytes)
}

/// Tests try a whole update without a network: the answers lie in a folder.
/// Release builds do not know this.
#[cfg(debug_assertions)]
fn rehearsal() -> Option<std::path::PathBuf> {
    std::env::var_os("CLAUDE_MASCOT_REHEARSAL").map(Into::into)
}

/// GitHub sends downloads on to its own storage, under changing names.
fn is_github(address: &Uri) -> bool {
    let secure = address.scheme_str() == Some("https");
    let usual_port = address.port_u16().is_none_or(|port| port == 443);
    let bare = address
        .authority()
        .is_some_and(|authority| !authority.as_str().contains('@'));
    let host = address.host().unwrap_or("").to_ascii_lowercase();
    secure
        && usual_port
        && bare
        && (host == "github.com"
            || host == "api.github.com"
            || host.ends_with(".githubusercontent.com"))
}

fn get(address: &str, accept: &str, most: u64) -> Result<(u32, Vec<u8>), String> {
    let failed = |e: ureq::Error| format!("Could not reach GitHub: {e}");
    // For all of it, however often GitHub sends us on.
    let begun = Instant::now();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        // Followed below, one by one.
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(10)))
        .user_agent(concat!("ClaudeMascotRust/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut address: Uri = address.parse().map_err(|_| "The address is not valid")?;
    for _ in 0..=MOST_REDIRECTS {
        if !is_github(&address) {
            return Err("The download leads away from GitHub".into());
        }
        let mut answer = agent
            .get(&address)
            .config()
            .timeout_global(Some(DEADLINE.saturating_sub(begun.elapsed())))
            .build()
            .header("Accept", accept)
            .call()
            .map_err(failed)?;
        let status = u32::from(answer.status().as_u16());
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            address = answer
                .headers()
                .get("location")
                .and_then(|to| to.to_str().ok())
                .and_then(|to| to.parse().ok())
                .ok_or("GitHub sent an address that is not valid")?;
            continue;
        }
        if status != 200 {
            return Ok((status, Vec::new()));
        }
        let bytes = answer
            .body_mut()
            .with_config()
            .limit(most)
            .read_to_vec()
            .map_err(failed)?;
        return Ok((status, bytes));
    }
    Err("GitHub sends the download from one address to the next".into())
}

#[cfg(test)]
mod tests {
    use super::is_github;

    #[test]
    fn only_github_is_asked() {
        for (address, fine) in [
            ("https://github.com/a/b/releases/download/v1/x", true),
            ("https://api.github.com/repos/a/b", true),
            ("https://release-assets.githubusercontent.com/x?y=1", true),
            ("https://github.com:443/a", true),
            ("http://github.com/a", false),
            ("https://github.com:8443/a", false),
            ("https://github.com.example.org/a", false),
            ("https://evilgithubusercontent.com/a", false),
            ("https://user@github.com/a", false),
            ("https://github.com@example.org/a", false),
            ("/a/b", false),
        ] {
            assert_eq!(is_github(&address.parse().unwrap()), fine, "{address}");
        }
    }
}
