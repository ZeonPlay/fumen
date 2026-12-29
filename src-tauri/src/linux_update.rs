//! Linux: whether a newer Fumen is out (src/lib/updater.ts). Fumen doesn't install it there, it only
//! says so: the version is read from fumen.dertesti.dev's list of downloads, the one its own page uses.

use std::time::Duration;

use crate::error::{Error, Result};

/// "1.6.0" as numbers; `None` for anything else.
fn numbers(version: &str) -> Option<Vec<u64>> {
    version.split('.').map(|n| n.parse().ok()).collect()
}

/// The Linux version on the site when it's newer than `current`.
pub fn newer(site: &str, current: &str) -> Result<Option<String>> {
    let failed = || Error::known("update-check-failed", "fumen.dertesti.dev didn't answer. Try again in a moment.");
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .user_agent(crate::downloads::USER_AGENT)
        .timeout_global(Some(Duration::from_secs(20)))
        .https_only(cfg!(not(test)))
        .build()
        .into();
    let text = agent.get(&format!("{site}/download/info")).call().map_err(|_| failed())?.body_mut().read_to_string().map_err(|_| failed())?;
    let info: serde_json::Value = serde_json::from_str(&text).map_err(|_| failed())?;
    // the Linux build's own version: it can come out later than the Windows one
    let latest = info["linux"]["version"].as_str().ok_or_else(failed)?;
    let out = numbers(latest).ok_or_else(failed)?;
    Ok((Some(out) > numbers(current)).then(|| latest.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(status: u16, body: &'static str) -> String {
        crate::test_http::mock(Box::new(move |method, path, _, _| {
            assert_eq!((method, path), ("GET", "/download/info"));
            (status, body.into())
        }))
    }

    #[test]
    fn only_a_newer_linux_version_counts() {
        let s = site(200, r#"{"version":"1.11.0","linux":{"file":"Fumen.AppImage","version":"1.10.0"}}"#);
        assert_eq!(newer(&s, "1.9.3").unwrap().as_deref(), Some("1.10.0"));
        // Windows' 1.11.0 is out, Linux' isn't yet
        assert_eq!(newer(&s, "1.10.0").unwrap(), None);
        assert_eq!(newer(&s, "1.10.1").unwrap(), None);
    }

    #[test]
    fn an_unusable_answer_is_an_error() {
        for (status, body) in [(500, "{}"), (200, "<html>"), (200, r#"{"version":"1.7.0"}"#), (200, r#"{"linux":{"version":"soon"}}"#)] {
            assert!(newer(&site(status, body), "1.6.0").is_err(), "{status} {body}");
        }
    }
}
