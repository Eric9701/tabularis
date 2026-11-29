//! Host-embedding handshake for `tabularis web --embedded`.
//!
//! The desktop host binds an ephemeral port, reads a one-shot ready file, and
//! keeps stdin open. Closing that pipe (normal exit or crash) stops the server.

use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const HOST_TOKEN_ENV: &str = "TABULARIS_HOST_CALLBACK_TOKEN";
pub const HOST_TOKEN_HEADER: &str = "x-tabularis-host-token";

#[derive(Clone, Debug)]
pub struct HostCallback {
    pub url: String,
    pub token: String,
}

static HOST_CALLBACK: OnceLock<HostCallback> = OnceLock::new();

pub fn install_host_callback(url: Option<String>) {
    let Some(url) = url.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
    else {
        return;
    };
    let Ok(token) = std::env::var(HOST_TOKEN_ENV) else {
        log::warn!("--host-callback-url is set but {HOST_TOKEN_ENV} is missing");
        return;
    };
    let token = token.trim().to_string();
    if token.len() < 16 {
        log::warn!("{HOST_TOKEN_ENV} must contain at least 16 characters");
        return;
    }
    let _ = HOST_CALLBACK.set(HostCallback { url, token });
}

pub fn host_callback() -> Option<&'static HostCallback> {
    HOST_CALLBACK.get()
}

pub fn host_token_matches(candidate: Option<&str>) -> bool {
    let Some(expected) = host_callback().map(|callback| callback.token.as_str()) else {
        return false;
    };
    let Some(candidate) = candidate else {
        return false;
    };
    // Constant-time compare is unnecessary for a loopback launch token, but keep
    // the lengths aligned so a short guess cannot early-out on the first byte.
    if candidate.len() != expected.len() {
        return false;
    }
    candidate.as_bytes() == expected.as_bytes()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadyFile {
    origin: String,
    bootstrap_url: String,
    pid: u32,
    version: String,
}

pub fn write_ready_file(path: &Path, origin: &str, bootstrap_url: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("Failed to create ready-file directory: {error}"))?;
        }
    }
    let payload = ReadyFile {
        origin: origin.to_string(),
        bootstrap_url: bootstrap_url.to_string(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let body = serde_json::to_vec(&payload)
        .map_err(|error| format!("Failed to encode the ready file: {error}"))?;
    let temporary = temporary_ready_path(path);
    {
        let mut file = ready_file_options()
            .open(&temporary)
            .map_err(|error| format!("Failed to create the ready file: {error}"))?;
        file.write_all(&body)
            .map_err(|error| format!("Failed to write the ready file: {error}"))?;
        file.write_all(b"\n")
            .map_err(|error| format!("Failed to write the ready file: {error}"))?;
    }
    std::fs::rename(&temporary, path).map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        format!("Failed to publish the ready file: {error}")
    })?;
    Ok(())
}

fn temporary_ready_path(path: &Path) -> PathBuf {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    PathBuf::from(temporary)
}

fn ready_file_options() -> std::fs::OpenOptions {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_file_contains_the_bootstrap_url_and_is_owner_only_on_unix() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ready.json");
        write_ready_file(&path, "http://127.0.0.1:9", "http://127.0.0.1:9/boot?token=abc").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("http://127.0.0.1:9/boot?token=abc"));
        assert!(text.contains("\"pid\""));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }
}
