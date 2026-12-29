//! Independent JOSE reference (`DEC-PF-01`; plan §5.12 `ATH-14`).
//!
//! Uses Node `jose@6.3.1` installed once into `server/target/tk-jose-reference`
//! with the checked-in script `tests/reference/verify.mjs`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::TestKitResult;

/// Verify an ES256 token or DPoP proof with the independent Node `jose`
/// reference. Input shape per `tests/reference/verify.mjs`.
pub fn verify(input: &serde_json::Value) -> TestKitResult<serde_json::Value> {
    let cache = target_dir().join("tk-jose-reference");
    std::fs::create_dir_all(&cache)?;
    let node_modules = cache.join("node_modules").join("jose");
    if !node_modules.is_dir() {
        let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
        let status = Command::new(npm)
            .args([
                "install",
                "--prefix",
                &cache.to_string_lossy(),
                "--no-save",
                "--no-audit",
                "--no-fund",
                "jose@6.3.1",
            ])
            .status()?;
        if !status.success() {
            return Err(format!("npm install jose@6.3.1 failed with {status}").into());
        }
    }
    let script_source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference/verify.mjs");
    let script = cache.join("verify.mjs");
    std::fs::copy(&script_source, &script)?;

    let mut child = Command::new("node")
        .arg(&script)
        .current_dir(&cache)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or("node reference: stdin was not piped")?;
        serde_json::to_writer(stdin, input)?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "node jose reference failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn target_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../target")
        .to_path_buf()
}
