// ── Remote platform / executable probes ─────────────────────────────────
//
// Platform detection (`uname`, libc and Android probing → Rust target
// triple) lives in `ei` and is shared with every embedder; this module only
// adapts it to the Tauri error type and locates the executable on the
// remote host.

use easy_install::RemotePlatform;
use sssh::{Client, shell_quote};

/// Detect the platform of the host behind `client`.
pub(crate) async fn detect(client: &Client) -> Result<RemotePlatform, String> {
    let fs = client.fs();
    easy_install::detect_platform(client, &fs)
        .await
        .map_err(|e| easy_install::error::format_chain(&e))
}

/// Resolve `path_or_name` to an executable on the remote host.
///
/// Accepts an absolute or `~`-relative path, or a bare command name that is
/// looked up in `PATH`. Returns `None` when nothing executable matches.
pub(crate) async fn resolve_executable(client: &Client, path_or_name: &str) -> Option<String> {
    let path = client.expand_path(path_or_name);
    let script = RESOLVE_SCRIPT
        .replace("__PATH__", &shell_quote(&path.to_string_lossy()))
        .replace("__NAME__", &shell_quote(path_or_name));

    let output = client.exec_sh(&script).await.ok()?;
    let found = output.stdout_lossy().trim().to_string();
    (!found.is_empty()).then_some(found)
}

/// `command -v` is the POSIX lookup; BusyBox builds without the builtin fall
/// back to `which` (when present).
const RESOLVE_SCRIPT: &str = r#"
if [ -x __PATH__ ]; then printf '%s' __PATH__
else
  found=$(command -v __NAME__ 2>/dev/null) || found=
  if [ -z "$found" ]; then found=$(which __NAME__ 2>/dev/null) || found=; fi
  printf '%s' "$found"
fi
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_substitute_quoted_values() {
        let script = RESOLVE_SCRIPT
            .replace("__PATH__", &shell_quote("/a b/mho"))
            .replace("__NAME__", &shell_quote("mho"));
        assert!(!script.contains("__PATH__"));
        assert!(!script.contains("__NAME__"));
        assert!(script.contains("'/a b/mho'"));
    }
}
