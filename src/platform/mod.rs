use crate::{
    art::Frame,
    model::{Action, Binding, Target},
};
use anyhow::{Context, Result};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};

#[cfg(target_os = "linux")]
mod buttons;
#[cfg(target_os = "linux")]
mod kwin;
#[cfg(target_os = "linux")]
mod layer;
#[cfg(target_os = "linux")]
#[path = "x11.rs"]
mod native;
#[cfg(windows)]
#[path = "windows.rs"]
mod native;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod native;

pub trait Desktop {
    fn events(&mut self) -> Result<Vec<(Action, Target)>>;
    fn tracking(&mut self, _enabled: bool) -> Result<()> {
        Ok(())
    }
    // A native event source can instead send Action::Click from events().
    fn buttons(&self) -> Option<u8> {
        None
    }
    fn cursor(&mut self) -> Result<Target>;
    fn present(&mut self, at: &Target, image: &Frame, changed: bool) -> Result<()>;
    fn hide(&mut self) -> Result<()>;
    fn warning(&self) -> &str {
        ""
    }
}

pub fn connect(
    bindings: [Binding; 3],
    _labels: [slint::SharedString; 3],
) -> Result<Box<dyn Desktop>> {
    #[cfg(target_os = "linux")]
    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s == "wayland")
        || (std::env::var_os("WAYLAND_DISPLAY").is_some()
            && std::env::var("XDG_SESSION_TYPE").as_deref() != Ok("x11"))
    {
        return Ok(Box::new(kwin::Kwin::connect(bindings, _labels)?));
    }

    Ok(Box::new(native::Overlay::new(bindings)?))
}

struct Shortcuts {
    manager: GlobalHotKeyManager,
    keys: Vec<(HotKey, Action)>,
    warning: String,
}

impl Shortcuts {
    fn new(bindings: [Binding; 3]) -> Result<Self> {
        let manager =
            GlobalHotKeyManager::new().context("No se pudieron iniciar los atajos globales")?;
        let mut keys = Vec::new();
        let mut failed = Vec::new();
        for (binding, action) in
            bindings
                .into_iter()
                .zip([Action::Toggle, Action::Point, Action::Hide])
        {
            let hotkey: HotKey = binding.chord().parse()?;
            if let Err(e) = manager.register(hotkey) {
                eprintln!("{}: {e}", binding.chord());
                failed.push(binding.label());
            } else {
                keys.push((hotkey, action));
            }
        }
        let warning = failed.join(", ");
        Ok(Self {
            manager,
            keys,
            warning,
        })
    }

    fn drain(&self) -> Vec<Action> {
        GlobalHotKeyEvent::receiver()
            .try_iter()
            .filter(|e| e.state() == HotKeyState::Pressed)
            .filter_map(|e| {
                self.keys
                    .iter()
                    .find(|(k, _)| k.id() == e.id())
                    .map(|(_, a)| *a)
            })
            .collect()
    }
}

impl Drop for Shortcuts {
    fn drop(&mut self) {
        for (key, _) in &self.keys {
            let _ = self.manager.unregister(*key);
        }
    }
}

#[cfg(target_os = "linux")]
pub fn tray_host() -> bool {
    use dbus::blocking::{LocalConnection, stdintf::org_freedesktop_dbus::Properties};
    let Ok(bus) = LocalConnection::new_session() else {
        return false;
    };
    let watcher = "org.kde.StatusNotifierWatcher";
    bus.with_proxy(
        watcher,
        "/StatusNotifierWatcher",
        std::time::Duration::from_millis(350),
    )
    .get::<bool>(watcher, "IsStatusNotifierHostRegistered")
    .unwrap_or(false)
}

#[cfg(not(target_os = "linux"))]
pub fn tray_host() -> bool {
    true
}
