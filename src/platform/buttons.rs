// KWin regular scripts have cursorPos and callDBus, while effects have
// mouseChanged. Bridge the two APIs with transient, disabled-by-default
// KPackages. Use private random IDs so we never claim another effect.
use crate::model::Effect;
use anyhow::{Context, Result, ensure};
use dbus::{Message, arg::Variant, blocking::LocalConnection, channel::Sender};
use directories::BaseDirs;
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};
use tempfile::TempDir;

const INTERFACE: &str = "org.kde.kwin.Effects";

struct Package {
    _dir: TempDir,
    id: String,
}

impl Package {
    fn create(parent: &Path, script: &str) -> Result<Self> {
        let dir = tempfile::Builder::new()
            .prefix("lookthehand-")
            .tempdir_in(parent)?;
        let id = dir
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let code = dir.path().join("contents/code");
        fs::create_dir_all(&code)?;
        fs::write(code.join("main.js"), script)?;
        fs::write(
            dir.path().join("metadata.json"),
            serde_json::to_vec(&serde_json::json!({
                "KPackageStructure": "KWin/Effect",
                "KPlugin": { "Id": id, "Name": "Look at the Hand", "License": "MIT",
                    "Version": env!("CARGO_PKG_VERSION"), "EnabledByDefault": false },
                "X-Plasma-API": "javascript"
            }))?,
        )?;
        Ok(Self { _dir: dir, id })
    }

    fn unload(&self, bus: &LocalConnection, owner: &str) {
        if let Ok(call) = Message::new_method_call(owner, "/Effects", INTERFACE, "unloadEffect") {
            let mut msg = call.append1(&self.id);
            msg.set_no_reply(true);
            let _ = bus.send(msg);
        }
    }
}

pub struct Buttons {
    observer: Package,
    signals: [(Package, Effect); 2],
    last: Option<Instant>,
    pending: Option<u32>,
}

impl Buttons {
    pub fn start(bus: &LocalConnection, owner: &str) -> Result<Self> {
        let base = BaseDirs::new().context("No se encontró el directorio de datos")?;
        let root = base.data_dir().join("kwin/effects");
        fs::create_dir_all(&root)?;
        let left = Package::create(&root, "// Left button")?;
        let right = Package::create(&root, "// Right button")?;
        let js = include_str!("buttons.js")
            .replace("@LEFT@", &left.id)
            .replace("@RIGHT@", &right.id);
        let observer = Package::create(&root, &js)?;
        let (loaded,): (bool,) = bus
            .with_proxy(owner, "/Effects", Duration::from_secs(2))
            .method_call(INTERFACE, "loadEffect", (&observer.id,))?;
        ensure!(loaded, "KWin no admite el efecto de clic");
        Ok(Self {
            observer,
            signals: [(left, Effect::Left), (right, Effect::Right)],
            last: None,
            pending: None,
        })
    }

    // Only one asynchronous read can be pending. Never block frame delivery.
    pub fn poll(&mut self, bus: &LocalConnection, owner: &str) -> Result<()> {
        if self.pending.is_some()
            || self
                .last
                .is_some_and(|t| t.elapsed() < Duration::from_millis(30))
        {
            return Ok(());
        }
        let query =
            Message::new_method_call(owner, "/Effects", "org.freedesktop.DBus.Properties", "Get")
                .map_err(anyhow::Error::msg)?
                .append2(INTERFACE, "loadedEffects");
        self.pending = Some(
            bus.send(query)
                .map_err(|_| anyhow::anyhow!("No se pudo consultar KWin"))?,
        );
        self.last = Some(Instant::now());
        Ok(())
    }

    pub fn receive(&mut self, bus: &LocalConnection, owner: &str, msg: &Message) -> Option<Effect> {
        if self.pending.is_none() || msg.get_reply_serial() != self.pending {
            return None;
        }
        self.pending = None;
        let Variant(loaded) = msg.read1::<Variant<Vec<String>>>().ok()?;
        let mut result = None;
        for (marker, effect) in &self.signals {
            if loaded.contains(&marker.id) {
                marker.unload(bus, owner);
                result = Some(*effect);
            }
        }
        result
    }

    pub fn stop(self, bus: &LocalConnection, owner: &str) {
        self.observer.unload(bus, owner);
        for (marker, _) in &self.signals {
            marker.unload(bus, owner);
        }
        bus.channel().flush();
    }
}
