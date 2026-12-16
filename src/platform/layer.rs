// A small transparent layer on the current KDE output. All margins and
// dimensions are logical, just like KWin's cursorPos and screen geometry.
use super::{Frame, Target};
use anyhow::{Context, Result, ensure};
use std::{collections::HashMap, io::Write, os::fd::AsFd};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    protocol::{
        wl_buffer::WlBuffer,
        wl_compositor::WlCompositor,
        wl_output::{self, WlOutput},
        wl_region::WlRegion,
        wl_registry::{self, WlRegistry},
        wl_shm::{Format, WlShm},
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer as Level, ZwlrLayerShellV1 as Shell},
    zwlr_layer_surface_v1::{Anchor, Event, KeyboardInteractivity, ZwlrLayerSurfaceV1 as Role},
};

#[derive(Default)]
struct State {
    compositor: Option<WlCompositor>,
    shm: Option<WlShm>,
    shell: Option<Shell>,
    outputs: HashMap<u32, (String, WlOutput)>,
    configured: bool,
    closed: bool,
}

impl Dispatch<WlRegistry, ()> for State {
    fn event(
        s: &mut Self,
        reg: &WlRegistry,
        ev: wl_registry::Event,
        _: &(),
        _: &Connection,
        q: &QueueHandle<Self>,
    ) {
        match ev {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => match interface.as_str() {
                "wl_compositor" if version >= 4 => s.compositor = Some(reg.bind(name, 4, q, ())),
                "wl_shm" => s.shm = Some(reg.bind(name, 1, q, ())),
                "zwlr_layer_shell_v1" => s.shell = Some(reg.bind(name, version.min(4), q, ())),
                "wl_output" => {
                    let output = reg.bind(name, version.min(4), q, name);
                    s.outputs.insert(name, (String::new(), output));
                }
                _ => {}
            },
            wl_registry::Event::GlobalRemove { name } => {
                s.outputs.remove(&name);
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, u32> for State {
    fn event(
        s: &mut Self,
        _: &WlOutput,
        ev: wl_output::Event,
        key: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Name { name } = ev
            && let Some(item) = s.outputs.get_mut(key)
        {
            item.0 = name;
        }
    }
}

impl Dispatch<Role, ()> for State {
    fn event(s: &mut Self, role: &Role, ev: Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            Event::Configure { serial, .. } => {
                role.ack_configure(serial);
                s.configured = true;
            }
            Event::Closed => s.closed = true,
            _ => {}
        }
    }
}

delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlRegion);
delegate_noop!(State: ignore Shell);

struct Surface {
    name: String,
    surface: WlSurface,
    role: Role,
}

pub struct Layer {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    current: Option<Surface>,
}

impl Layer {
    pub fn connect() -> Result<Self> {
        let conn = Connection::connect_to_env()?;
        let mut queue = conn.new_event_queue();
        let _registry = conn.display().get_registry(&queue.handle(), ());
        let mut state = State::default();
        queue.roundtrip(&mut state)?;
        queue.roundtrip(&mut state)?;
        ensure!(
            state.compositor.is_some() && state.shm.is_some() && state.shell.is_some(),
            "Se requiere un compositor compatible con wlr-layer-shell"
        );
        Ok(Self {
            conn,
            queue,
            state,
            current: None,
        })
    }

    pub fn hide(&mut self) -> Result<()> {
        if let Some(old) = self.current.take() {
            old.role.destroy();
            old.surface.destroy();
            self.conn.flush()?;
        }
        Ok(())
    }

    pub fn show(&mut self, pos: &Target, image: &Frame, changed: bool) -> Result<()> {
        let q = self.queue.handle();
        let (w, h) = (image.pixels.width(), image.pixels.height());
        let new_output =
            self.state.closed || self.current.as_ref().is_none_or(|c| c.name != pos.output);
        if new_output {
            self.hide()?;
            self.queue.roundtrip(&mut self.state)?;
            let outputs = &self.state.outputs;
            let (_, output) = outputs
                .values()
                .find(|(name, _)| name == &pos.output || outputs.len() == 1)
                .context("No se encontró la pantalla de KWin en Wayland")?;
            self.state.closed = false;
            self.state.configured = false;
            let compositor = self.state.compositor.as_ref().unwrap();
            let surface = compositor.create_surface(&q, ());
            let empty = compositor.create_region(&q, ());
            surface.set_input_region(Some(&empty));
            empty.destroy();
            let role = self.state.shell.as_ref().unwrap().get_layer_surface(
                &surface,
                Some(output),
                Level::Overlay,
                "look-at-the-hand".into(),
                &q,
                (),
            );
            role.set_anchor(Anchor::Top | Anchor::Left);
            role.set_keyboard_interactivity(KeyboardInteractivity::None);
            role.set_exclusive_zone(-1);
            role.set_size(w, h);
            surface.commit();
            self.current = Some(Surface {
                name: pos.output.clone(),
                surface,
                role,
            });
            while !self.state.configured && !self.state.closed {
                self.queue.blocking_dispatch(&mut self.state)?;
            }
            ensure!(
                !self.state.closed,
                "KWin cerró la superficie de presentación"
            );
        }
        let current = self.current.as_ref().unwrap();
        current
            .role
            .set_margin(pos.y - image.hot_y, 0, 0, pos.x - image.hot_x);
        let surface = &current.surface;
        if changed || new_output {
            current.role.set_size(w, h);
            let dir = std::env::var_os("XDG_RUNTIME_DIR").context("Falta XDG_RUNTIME_DIR")?;
            let mut file = tempfile::tempfile_in(dir)?;
            file.write_all(&image.bgra())?;
            let pool = self.state.shm.as_ref().unwrap().create_pool(
                file.as_fd(),
                (w * h * 4) as i32,
                &q,
                (),
            );
            let buffer = pool.create_buffer(
                0,
                w as i32,
                h as i32,
                (w * 4) as i32,
                Format::Argb8888,
                &q,
                (),
            );
            pool.destroy();
            surface.attach(Some(&buffer), 0, 0);
            surface.damage_buffer(0, 0, w as i32, h as i32);
            surface.commit();
            // The compositor keeps its own reference. Never write into a submitted buffer.
            buffer.destroy();
        } else {
            surface.commit();
        }
        self.queue.roundtrip(&mut self.state)?;
        Ok(())
    }
}
