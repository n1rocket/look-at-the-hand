use super::buttons::Buttons;
use super::{Action, Desktop, Frame, Result, Target, layer::Layer};
use anyhow::{Context, ensure};
use dbus::{
    MessageType,
    blocking::{LocalConnection, stdintf::org_freedesktop_dbus::RequestNameReply},
};
use std::{
    io::Write,
    time::{Duration, Instant},
};

// Retain the script IDs so we can unload scripts left by older versions.
const KEYS: &str = "look-the-hand-keys";
const FOLLOW: &str = "look-the-hand-cursor";
const SCRIPTING: &str = "org.kde.kwin.Scripting";
const TIMEOUT: Duration = Duration::from_secs(2);

pub struct Kwin {
    bus: LocalConnection,
    owner: String,
    layer: Layer,
    last: Option<Target>,
    actions: Vec<(Action, Target)>,
    tracking: bool,
    buttons: Option<Buttons>,
    warning: String,
    shortcuts: String,
}

impl Kwin {
    pub fn connect(
        bindings: [crate::model::Binding; 3],
        labels: [slint::SharedString; 3],
    ) -> Result<Self> {
        let bus = LocalConnection::new_session()?;
        let (owner,): (String,) = bus
            .with_proxy("org.freedesktop.DBus", "/org/freedesktop/DBus", TIMEOUT)
            .method_call("org.freedesktop.DBus", "GetNameOwner", ("org.kde.KWin",))
            .context("En Wayland se necesita KDE Plasma 6 con KWin. También puedes iniciar sesión en X11.")?;
        let layer = Layer::connect()?;
        let reply = bus.request_name("io.lookthehand.Input", false, false, true)?;
        ensure!(
            reply == RequestNameReply::PrimaryOwner,
            "Look at the Hand ya está abierto"
        );
        let mut desktop = Self {
            bus,
            owner,
            layer,
            last: None,
            actions: Vec::new(),
            tracking: false,
            buttons: None,
            warning: String::new(),
            shortcuts: serde_json::to_string(
                &bindings
                    .into_iter()
                    .zip(labels)
                    .map(|(b, label)| (b.chord(), label.to_string()))
                    .collect::<Vec<_>>(),
            )?,
        };
        // Clean up our own scripts after an abnormal exit, once we own the name.
        desktop.unload(FOLLOW)?;
        desktop.unload(KEYS)?;
        desktop.start(KEYS)?;
        Ok(desktop)
    }

    fn unload(&self, name: &str) -> Result<()> {
        let _: (bool,) = self
            .bus
            .with_proxy("org.kde.KWin", "/Scripting", TIMEOUT)
            .method_call(SCRIPTING, "unloadScript", (name,))?;
        Ok(())
    }

    fn start(&mut self, name: &str) -> Result<()> {
        let mut script = tempfile::Builder::new()
            .prefix("look-at-the-hand-")
            .suffix(".js")
            .tempfile()?;
        let js = include_str!("kwin.js")
            .replace("@KEYS@", &self.shortcuts)
            .replace("@BUS@", &self.bus.unique_name())
            .replace("@TRACK@", if name == FOLLOW { "true" } else { "false" });
        script.write_all(js.as_bytes())?;
        let path = script.path().to_str().context("Ruta de script no válida")?;
        let (id,): (i32,) = self
            .bus
            .with_proxy("org.kde.KWin", "/Scripting", TIMEOUT)
            .method_call(SCRIPTING, "loadScript", (path, name))?;
        ensure!(id >= 0, "KWin no cargó {name}");
        self.last = None;
        let _: () = self
            .bus
            .with_proxy("org.kde.KWin", format!("/Scripting/Script{id}"), TIMEOUT)
            .method_call("org.kde.kwin.Script", "run", ())?;
        let deadline = Instant::now() + Duration::from_millis(500);
        while self.last.is_none() && Instant::now() < deadline {
            self.receive(Duration::from_millis(10))?;
        }
        ensure!(
            self.last.is_some(),
            "KWin no devolvió la posición del puntero"
        );
        Ok(())
    }

    fn receive(&mut self, wait: Duration) -> Result<()> {
        let channel = self.bus.channel();
        channel
            .read_write(Some(wait))
            .map_err(|_| anyhow::anyhow!("Se perdió la conexión con D-Bus"))?;
        while let Some(msg) = channel.pop_message() {
            if msg.sender().as_deref() != Some(self.owner.as_str()) {
                continue;
            }
            if let Some(buttons) = &mut self.buttons
                && let Some(effect) = buttons.receive(&self.bus, &self.owner, &msg)
                && let Some(pos) = &self.last
            {
                self.actions.push((Action::Click(effect), pos.clone()));
            }
            if msg.msg_type() != MessageType::MethodCall
                || msg.path().as_deref() != Some("/LookTheHand")
                || msg.interface().as_deref() != Some("io.lookthehand.Input")
                || msg.member().as_deref() != Some("Notify")
            {
                continue;
            }
            let _ = channel.send(msg.method_return().append1(true));
            let (kind, output, x, y, width, height): (String, String, i32, i32, i32, i32) =
                serde_json::from_str(msg.read1::<&str>()?)?;
            let pos = Target {
                output,
                x,
                y,
                width,
                height,
                ..Default::default()
            };
            self.last = Some(pos.clone());
            let action = match kind.as_str() {
                "toggle" => Action::Toggle,
                "point" => Action::Point,
                "hide" => Action::Hide,
                _ => continue,
            };
            self.actions.push((action, pos));
        }
        if channel.has_messages_to_send() {
            channel.flush();
        }
        Ok(())
    }
}

impl Desktop for Kwin {
    fn warning(&self) -> &str {
        &self.warning
    }
    fn events(&mut self) -> Result<Vec<(Action, Target)>> {
        if let Some(buttons) = &mut self.buttons {
            buttons.poll(&self.bus, &self.owner)?;
        }
        self.receive(Duration::ZERO)?;
        Ok(std::mem::take(&mut self.actions))
    }
    fn tracking(&mut self, enabled: bool) -> Result<()> {
        if enabled != self.tracking {
            if enabled {
                self.start(FOLLOW)?;
                self.warning.clear();
                self.buttons = Buttons::start(&self.bus, &self.owner)
                    .map_err(|e| {
                        eprintln!("KWin: {e:#}");
                        self.warning = "kwin".into();
                    })
                    .ok();
            } else {
                if let Some(buttons) = self.buttons.take() {
                    buttons.stop(&self.bus, &self.owner);
                }
                self.unload(FOLLOW)?;
            }
            self.tracking = enabled;
        }
        Ok(())
    }
    fn cursor(&mut self) -> Result<Target> {
        self.last.clone().context("El puntero no está disponible")
    }
    fn present(&mut self, at: &Target, image: &Frame, changed: bool) -> Result<()> {
        self.layer.show(at, image, changed)
    }
    fn hide(&mut self) -> Result<()> {
        self.layer.hide()
    }
}

impl Drop for Kwin {
    fn drop(&mut self) {
        if let Some(buttons) = self.buttons.take() {
            buttons.stop(&self.bus, &self.owner);
        }
        let _ = self.layer.hide();
        let _ = self.unload(FOLLOW);
        let _ = self.unload(KEYS);
    }
}
