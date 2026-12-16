//! Manual, read-only release checks. No token handling, downloads or execution of updates.
use semver::Version;
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");

fn compare(tag: &str, installed: &str) -> Option<String> {
    let v = Version::parse(tag.trim().trim_start_matches('v')).ok()?;
    if !v.pre.is_empty() {
        return None;
    }
    Some(if v > Version::parse(installed).ok()? {
        v.to_string()
    } else {
        String::new()
    })
}

fn output(tool: &str, args: &[&str]) -> Option<String> {
    #[cfg(windows)]
    let path = {
        use std::{env, path::PathBuf};
        if tool == "gh" {
            PathBuf::from(env::var_os("ProgramFiles")?).join("GitHub CLI/gh.exe")
        } else {
            PathBuf::from(env::var_os("SystemRoot")?).join("System32/curl.exe")
        }
    };
    #[cfg(not(windows))]
    let path = {
        use std::path::Path;
        ["/usr/bin", "/usr/local/bin", "/opt/homebrew/bin", "/bin"]
            .iter()
            .map(|dir| Path::new(dir).join(tool))
            .find(|p| p.is_file())?
    };
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .args(args)
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    // Drain even large API replies while retaining a bounded wait for the CLI.
    let mut stdout = child.stdout.take()?;
    let read = std::thread::spawn(move || {
        use std::io::Read;
        let mut data = String::new();
        stdout.read_to_string(&mut data).ok()?;
        Some(data)
    });
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().ok()? {
            return if status.success() {
                read.join().ok()?
            } else {
                None
            };
        }
        if started.elapsed() > Duration::from_secs(12) {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn check() -> Option<String> {
    let current = env!("CARGO_PKG_VERSION");
    if let Some(tag) = output(
        "gh",
        &[
            "release",
            "view",
            "--repo",
            env!("CARGO_PKG_REPOSITORY").trim_start_matches("https://"),
            "--json",
            "tagName",
            "--jq",
            ".tagName",
        ],
    ) && let Some(result) = compare(&tag, current)
    {
        return Some(result);
    }
    let json = output(
        "curl",
        &[
            "--disable",
            "--silent",
            "--fail",
            "--max-time",
            "8",
            "--max-filesize",
            "1048576",
            "https://api.github.com/repos/n1rocket/look-at-the-hand/releases/latest",
        ],
    )?;
    let release: serde_json::Value = serde_json::from_str(&json).ok()?;
    compare(release.get("tag_name")?.as_str()?, current)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_stable_versions_numerically() {
        assert_eq!(compare("v0.10.0\n", "0.2.0").as_deref(), Some("0.10.0"));
        for tag in ["v0.2.0", "0.1.1"] {
            assert_eq!(compare(tag, "0.2.0").as_deref(), Some(""));
        }
        assert_eq!(compare("v1.0.0-beta.1", "0.2.0"), None);
        assert_eq!(compare("invalid", "0.2.0"), None);
    }
}
