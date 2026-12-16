use super::{Action, Desktop, Frame, Result, Shortcuts, Target};
use crate::model::Effect;
use anyhow::Context;
use x11rb::{
    connection::Connection,
    protocol::{randr, shape, xinput, xproto::*},
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

pub struct Overlay {
    keys: Shortcuts,
    conn: RustConnection,
    root: Window,
    window: Window,
    gc: Gcontext,
    composited: bool,
    pixmap: Option<Pixmap>,
    monitors: Vec<Rectangle>,
    visible: bool,
    tracking: bool,
    raw: bool,
    buttons: u8,
}

impl Overlay {
    pub fn new(bindings: [crate::model::Binding; 3]) -> Result<Self> {
        let (conn, num) = x11rb::connect(None)?;
        let screen = &conn.setup().roots[num];
        let root = screen.root;
        let atom = conn
            .intern_atom(false, format!("_NET_WM_CM_S{num}").as_bytes())?
            .reply()?
            .atom;
        let composited = conn.get_selection_owner(atom)?.reply()?.owner != x11rb::NONE;
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| &d.visuals)
            .find(|v| v.class == VisualClass::TRUE_COLOR)
            .context("No hay visual ARGB de 32 bits en X11")?;
        let cmap = conn.generate_id()?;
        let window = conn.generate_id()?;
        let gc = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, cmap, root, visual.visual_id)?
            .check()?;
        conn.create_window(
            32,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual.visual_id,
            &CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .colormap(cmap)
                .override_redirect(1),
        )?
        .check()?;
        conn.change_property8(
            PropMode::REPLACE,
            window,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Look at the Hand Overlay",
        )?;
        shape::rectangles(
            &conn,
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            window,
            0,
            0,
            &[],
        )?
        .check()?;
        conn.create_gc(gc, window, &CreateGCAux::new())?.check()?;
        let keys = Shortcuts::new(bindings)?;
        let raw = xinput::xi_query_version(&conn, 2, 1)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some();
        let mut overlay = Self {
            raw,
            buttons: 0,
            tracking: false,
            keys,
            conn,
            root,
            window,
            gc,
            composited,
            pixmap: None,
            monitors: Vec::new(),
            visible: false,
        };
        overlay.update_monitors();
        Ok(overlay)
    }

    fn update_monitors(&mut self) {
        if let Ok(cookie) = randr::get_monitors(&self.conn, self.root, true)
            && let Ok(reply) = cookie.reply()
        {
            self.monitors = reply
                .monitors
                .iter()
                .map(|m| Rectangle {
                    x: m.x,
                    y: m.y,
                    width: m.width,
                    height: m.height,
                })
                .collect();
        }
    }

    fn upload(&mut self, image: &Frame) -> Result<()> {
        let w = image.pixels.width() as u16;
        let h = image.pixels.height() as u16;
        let pixmap = self.conn.generate_id()?;
        self.conn.create_pixmap(32, pixmap, self.window, w, h)?;
        let mut bytes = image.bgra();
        // Keep clear pixels out of the window itself. This also handles X11
        // sessions and capture tools which ignore the ARGB alpha channel.
        let mut bounds = Vec::new();
        let threshold = if self.composited { 4 } else { 110 };
        let stride = w as usize * 4;
        for (y, line) in bytes.chunks_exact_mut(stride).enumerate() {
            let mut start = None;
            for (x, pixel) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                if pixel[3] >= threshold {
                    start.get_or_insert(x);
                    if !self.composited {
                        let alpha = pixel[3] as u16;
                        for c in &mut pixel[..3] {
                            *c = (*c as u16 * 255 / alpha) as u8;
                        }
                        pixel[3] = 255;
                    }
                } else if let Some(first) = start.take() {
                    bounds.push(Rectangle {
                        x: first as i16,
                        y: y as i16,
                        width: (x - first) as u16,
                        height: 1,
                    });
                }
            }
            if let Some(first) = start {
                bounds.push(Rectangle {
                    x: first as i16,
                    y: y as i16,
                    width: w - first as u16,
                    height: 1,
                });
            }
        }
        shape::rectangles(
            &self.conn,
            shape::SO::SET,
            shape::SK::BOUNDING,
            ClipOrdering::YX_BANDED,
            self.window,
            0,
            0,
            &bounds,
        )?;
        // Limit request size even on servers without BIG-REQUESTS.
        let rows = (240 * 1024 / stride).max(1);
        for (n, part) in bytes.chunks(rows * stride).enumerate() {
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                pixmap,
                self.gc,
                w,
                (part.len() / stride) as u16,
                0,
                (n * rows) as i16,
                0,
                32,
                part,
            )?;
        }
        self.conn.change_window_attributes(
            self.window,
            &ChangeWindowAttributesAux::new().background_pixmap(pixmap),
        )?;
        if let Some(old) = self.pixmap.replace(pixmap) {
            self.conn.free_pixmap(old)?;
        }
        Ok(())
    }
}

impl Desktop for Overlay {
    fn warning(&self) -> &str {
        &self.keys.warning
    }
    fn events(&mut self) -> Result<Vec<(Action, Target)>> {
        let mut actions = Vec::new();
        while let Some(event) = self.conn.poll_for_event()? {
            use x11rb::protocol::Event;
            match event {
                Event::Error(error) => anyhow::bail!("Error X11: {error:?}"),
                Event::XinputRawButtonPress(press) if self.tracking => {
                    let effect = match press.detail {
                        1 => Effect::Left,
                        3 => Effect::Right,
                        _ => continue,
                    };
                    actions.push((Action::Click(effect), self.cursor()?));
                }
                _ => {}
            }
        }
        for action in self.keys.drain() {
            actions.push((action, self.cursor()?));
        }
        Ok(actions)
    }

    fn tracking(&mut self, enabled: bool) -> Result<()> {
        if enabled == self.tracking {
            return Ok(());
        }
        if enabled {
            self.update_monitors();
        }
        if self.raw {
            let mask = if enabled {
                xinput::XIEventMask::RAW_BUTTON_PRESS
            } else {
                xinput::XIEventMask::default()
            };
            let selection = xinput::EventMask {
                deviceid: xinput::Device::ALL_MASTER.into(),
                mask: vec![mask],
            };
            xinput::xi_select_events(&self.conn, self.root, &[selection])?.check()?;
        }
        self.tracking = enabled;
        Ok(())
    }

    fn buttons(&self) -> Option<u8> {
        (!self.raw).then_some(self.buttons)
    }

    fn cursor(&mut self) -> Result<Target> {
        let p = self.conn.query_pointer(self.root)?.reply()?;
        self.buttons = u8::from(p.mask.contains(KeyButMask::BUTTON1))
            | (u8::from(p.mask.contains(KeyButMask::BUTTON3)) << 1);
        let (x, y) = (p.root_x as i32, p.root_y as i32);
        let mut target = Target {
            x,
            y,
            ..Default::default()
        };
        if let Some(m) = self.monitors.iter().find(|m| {
            (0..m.width as i32).contains(&(x - m.x as i32))
                && (0..m.height as i32).contains(&(y - m.y as i32))
        }) {
            target.left = m.x.into();
            target.top = m.y.into();
            target.width = m.width.into();
            target.height = m.height.into();
        } else {
            let geometry = self.conn.get_geometry(self.root)?.reply()?;
            target.width = geometry.width.into();
            target.height = geometry.height.into();
        }
        Ok(target)
    }

    fn present(&mut self, at: &Target, image: &Frame, changed: bool) -> Result<()> {
        if changed || self.pixmap.is_none() {
            self.upload(image)?;
        }
        let config = ConfigureWindowAux::new()
            .x(at.x - image.hot_x)
            .y(at.y - image.hot_y)
            .width(image.pixels.width())
            .height(image.pixels.height())
            .stack_mode(StackMode::ABOVE);
        self.conn.configure_window(self.window, &config)?;
        if changed {
            self.conn.clear_area(false, self.window, 0, 0, 0, 0)?;
        }
        if !self.visible {
            self.conn.map_window(self.window)?;
            self.visible = true;
        }
        self.conn.flush()?;
        Ok(())
    }

    fn hide(&mut self) -> Result<()> {
        self.conn.unmap_window(self.window)?;
        self.conn.flush()?;
        self.visible = false;
        Ok(())
    }
}
