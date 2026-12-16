//! Per-user lifetime and opt-in login launch. No server, listener or background service.
use crate::model::Settings;
use anyhow::{Context, Result};
use std::{
    env, fs,
    fs::{File, TryLockError},
    path::{Path, PathBuf},
};

pub struct Instance {
    _lock: File,
    request: PathBuf,
}

impl Instance {
    pub fn acquire(active: bool) -> Result<Option<Self>> {
        Self::at(Settings::file()?.parent().unwrap(), active)
    }

    fn at(dir: &Path, active: bool) -> Result<Option<Self>> {
        fs::create_dir_all(dir)?;
        let lock = File::options()
            .create(true)
            .write(true)
            .truncate(false)
            .open(dir.join("instance.lock"))?;
        let request = dir.join("show.request");
        match lock.try_lock() {
            Ok(()) => {
                let _ = fs::remove_file(&request);
                Ok(Some(Self {
                    _lock: lock,
                    request,
                }))
            }
            Err(TryLockError::WouldBlock) => {
                let tmp = dir.join(format!("show.{}.tmp", std::process::id()));
                fs::write(&tmp, if active { "active" } else { "show" })?;
                fs::rename(tmp, request)?;
                Ok(None)
            }
            Err(TryLockError::Error(e)) => Err(e.into()),
        }
    }

    pub fn take_request(&self) -> Option<bool> {
        let contents = fs::read_to_string(&self.request).ok()?;
        fs::remove_file(&self.request).ok()?;
        Some(contents == "active")
    }
}

#[cfg(target_os = "linux")]
fn login_path() -> Result<PathBuf> {
    Ok(directories::BaseDirs::new()
        .context("Missing XDG config directory")?
        .config_dir()
        .join("autostart/io.lookthehand.desktop"))
}

#[cfg(target_os = "macos")]
fn login_path() -> Result<PathBuf> {
    Ok(directories::BaseDirs::new()
        .context("Missing home directory")?
        .home_dir()
        .join("Library/LaunchAgents/io.lookthehand.app.plist"))
}

#[cfg(target_os = "linux")]
fn login_entry(exe: &str) -> String {
    let path = exe
        .replace('\\', r"\\\\")
        .replace('%', "%%")
        .replace('"', r#"\\""#)
        .replace('$', r"\\$")
        .replace('`', r"\\`");
    format!(
        "[Desktop Entry]\nType=Application\nName=Look at the Hand\nExec=\"{path}\"\nIcon=look-at-the-hand\nTerminal=false\n"
    )
}

#[cfg(target_os = "macos")]
fn login_entry(exe: &str) -> String {
    let path = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>io.lookthehand.app</string>
<key>ProgramArguments</key><array><string>{path}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#
    )
}

#[cfg(not(windows))]
pub fn enabled() -> bool {
    login_path().is_ok_and(|p| p.is_file())
}

// Only rewrite the unmodified login entry created by the old app at this location.
// In particular, running a portable copy must not take over another install's entry.
#[cfg(not(windows))]
pub fn upgrade_login() -> Result<()> {
    let path = login_path()?;
    if path.is_file() {
        let exe = env::current_exe()?;
        if matches_previous_install(&exe, &fs::read_to_string(path)?) {
            set_enabled(true)?;
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn matches_previous_install(exe: &Path, contents: &str) -> bool {
    if !exe.ends_with("look-at-the-hand") {
        return false;
    }
    let old = exe.with_file_name("look-the-hand");
    #[cfg(target_os = "macos")]
    let old = match old
        .ancestors()
        .nth(3)
        .filter(|app| app.ends_with("Look at the Hand.app"))
    {
        Some(app) => app.with_file_name("Look the Hand.app/Contents/MacOS/look-the-hand"),
        None => return false,
    };
    old.to_str().is_some_and(|p| {
        login_entry(p)
            .replace("Name=Look at the Hand\n", "Name=Look the Hand\n")
            .replace("Icon=look-at-the-hand\n", "Icon=look-the-hand\n")
            == contents
    })
}

#[cfg(not(windows))]
pub fn set_enabled(on: bool) -> Result<()> {
    let path = login_path()?;
    if on {
        let exe = env::current_exe()?;
        let exe = exe.to_str().context("Invalid executable path")?;
        anyhow::ensure!(!exe.contains(['\n', '\r']), "Invalid executable path");
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, login_entry(exe))?;
        fs::rename(tmp, path)?;
    } else if path.try_exists()? {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(windows)]
mod packaged {
    use super::*;
    use windows::ApplicationModel::{Package, PackageSignatureKind, StartupTask, StartupTaskState};

    pub fn current() -> bool {
        Package::Current().is_ok()
    }

    pub fn from_store() -> bool {
        Package::Current()
            .and_then(|package| package.SignatureKind())
            .is_ok_and(|kind| kind == PackageSignatureKind::Store)
    }

    // The manifest owns this task. A Run entry would point at a versioned
    // WindowsApps path and could outlive the package that installed it.
    fn task() -> Result<StartupTask> {
        Ok(StartupTask::GetAsync(&"LookAtTheHandStartup".into())?.join()?)
    }

    fn enabled_state(state: StartupTaskState) -> bool {
        matches!(
            state,
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
        )
    }

    pub fn enabled() -> Result<bool> {
        Ok(enabled_state(task()?.State()?))
    }

    pub fn set_enabled(on: bool) -> Result<()> {
        let task = task()?;
        let state = if on {
            task.RequestEnableAsync()?.join()?
        } else {
            task.Disable()?;
            task.State()?
        };
        anyhow::ensure!(
            enabled_state(state) == on,
            "Windows controls this startup task"
        );
        Ok(())
    }
}

#[cfg(windows)]
pub use packaged::{current as is_packaged, from_store};

#[cfg(windows)]
fn registry(action: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(
        PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join("System32/reg.exe"),
    );
    cmd.creation_flags(0x08000000).args([
        action,
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "LookTheHand",
    ]);
    cmd
}

#[cfg(windows)]
pub fn enabled() -> bool {
    if is_packaged() {
        return packaged::enabled().unwrap_or(false);
    }
    registry("query")
        .output()
        .is_ok_and(|out| out.status.success())
}

#[cfg(windows)]
pub fn set_enabled(on: bool) -> Result<()> {
    if is_packaged() {
        return packaged::set_enabled(on);
    }
    let mut cmd = registry(if on { "add" } else { "delete" });
    if on {
        let path = env::current_exe()?;
        let exe = path.to_str().context("Invalid executable path")?;
        cmd.args(["/t", "REG_SZ", "/d", &format!("\"{exe}\"")]);
    }
    anyhow::ensure!(
        cmd.arg("/f").output()?.status.success(),
        "Could not update login setting"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(windows))]
    #[test]
    fn only_migrate_a_matching_login_entry() {
        #[cfg(target_os = "linux")]
        let (exe, old) = (
            "/usr/bin/look-at-the-hand",
            "[Desktop Entry]\nType=Application\nName=Look the Hand\nExec=\"/usr/bin/look-the-hand\"\nIcon=look-the-hand\nTerminal=false\n".to_string(),
        );
        #[cfg(target_os = "macos")]
        let (exe, old) = (
            "/Applications/Look at the Hand.app/Contents/MacOS/look-at-the-hand",
            login_entry("/Applications/Look the Hand.app/Contents/MacOS/look-the-hand"),
        );
        assert!(matches_previous_install(Path::new(exe), &old));
        assert!(!matches_previous_install(Path::new(exe), &login_entry(exe)));
        assert!(!matches_previous_install(Path::new(exe), ""));
        assert!(!matches_previous_install(
            Path::new(&format!("/other{exe}")),
            &old
        ));
    }

    #[test]
    fn only_one_owner_and_a_second_launch_reopens() {
        let dir = env::temp_dir().join(format!("look-at-the-hand-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let owner = Instance::at(&dir, false).unwrap().unwrap();
        for active in [false, true] {
            assert!(Instance::at(&dir, active).unwrap().is_none());
            assert_eq!(owner.take_request(), Some(active));
            assert_eq!(owner.take_request(), None);
        }
        drop(owner);
        assert!(Instance::at(&dir, false).unwrap().is_some());
        fs::remove_file(dir.join("instance.lock")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
