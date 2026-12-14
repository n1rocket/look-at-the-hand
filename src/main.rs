#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod model;
mod platform;

use anyhow::Result;
use art::{Art, Frame};
use model::{Action, Animation, Effect, Facing, Mode, Settings, Target};
use platform::Desktop;
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

slint::include_modules!();

struct App {
    desktop: Option<Box<dyn Desktop>>,
    prefs: Settings,
    art: Art,
    mode: Mode,
    facing: Facing,
    frame: Option<Frame>,
    last: Option<Target>,
    preview_start: Option<(Instant, Effect)>,
    buttons: Option<u8>,
    requests: Vec<Action>,
}

impl App {
    fn new(panel: &Panel, active: bool) -> Self {
        let prefs = Settings::load().unwrap_or_else(|e| {
            eprintln!("No se pudieron leer los ajustes: {e}");
            Settings::default()
        });
        panel.set_tone(prefs.color as i32);
        panel.set_hand_size(prefs.size as i32);
        panel.set_wide(prefs.wide);
        #[cfg(target_os = "macos")]
        panel.set_modifier("Ctrl + Opt + ".into());

        let desktop = Self::connect(panel);
        let app = Self {
            desktop,
            prefs,
            art: Art::new(prefs.color),
            mode: Mode::default(),
            facing: Facing::default(),
            frame: None,
            last: None,
            preview_start: None,
            buttons: None,
            requests: if active {
                vec![Action::Toggle]
            } else {
                Vec::new()
            },
        };
        app.preview(panel, None);
        app
    }

    fn connect(panel: &Panel) -> Option<Box<dyn Desktop>> {
        match platform::connect() {
            Ok(d) => {
                panel.set_available(true);
                panel.set_notice(d.warning().into());
                Some(d)
            }
            Err(error) => {
                eprintln!("{error:#}");
                panel.set_available(false);
                panel.set_notice(error.to_string().into());
                None
            }
        }
    }

    fn preview(&self, panel: &Panel, phase: Option<Animation>) {
        panel.set_playing(phase.map_or(-1, |a| a.effect as i32));
        let p = self.art.preview(self.prefs, phase);
        let buffer =
            SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(p.data(), p.width(), p.height());
        panel.set_preview(Image::from_rgba8_premultiplied(buffer));
    }

    fn customize(&mut self, panel: &Panel) {
        self.prefs = Settings {
            color: panel.get_tone() as usize,
            size: panel.get_hand_size() as usize,
            wide: panel.get_wide(),
        };
        self.art = Art::new(self.prefs.color);
        self.frame = None;
        self.preview_start = None;
        self.preview(panel, None);
        if let Err(e) = self.prefs.save() {
            eprintln!("No se pudieron guardar los ajustes: {e}");
            panel.set_notice("Los ajustes solo se conservarán durante esta sesión.".into());
        }
    }

    fn tick(&mut self, panel: &Panel) -> Result<()> {
        let now = Instant::now();
        if let Some((start, effect)) = self.preview_start {
            let frame = effect.sample(now.duration_since(start));
            self.preview(panel, frame);
            if frame.is_none() {
                self.preview_start = None;
            }
        }

        let Some(desktop) = &mut self.desktop else {
            self.requests.clear();
            return Ok(());
        };

        // A shortcut carries the position at the moment it was pressed.
        for (action, pos) in desktop.events()? {
            self.mode.apply(action, now, pos);
        }
        for action in self.requests.drain(..) {
            let pos = if action == Action::Point {
                desktop.tracking(true)?;
                desktop.cursor()?
            } else {
                Target::default()
            };
            self.mode.apply(action, now, pos);
        }

        let transition = panel.get_following() != self.mode.following;
        desktop.tracking(self.mode.following)?;
        if transition {
            panel.set_notice(desktop.warning().into());
        }
        let pointer = if self.mode.following {
            desktop.cursor()?
        } else {
            Target::default()
        };
        let buttons = self.mode.following.then(|| desktop.buttons()).flatten();
        if let (Some(old), Some(new)) = (self.buttons, buttons) {
            for (bit, effect) in [(1, Effect::Left), (2, Effect::Right)] {
                if new & !old & bit != 0 {
                    self.mode.apply(Action::Click(effect), now, pointer.clone());
                }
            }
        }
        self.buttons = buttons;
        let sample = self.mode.sample(now, &pointer);
        panel.set_following(self.mode.following);
        panel.set_pointing(self.mode.pointing());
        if let Some((pos, phase)) = sample {
            let old_facing = self.facing;
            self.facing.adjust(&pos, self.prefs);
            let repaint = self.frame.is_none() || self.facing != old_facing || phase.is_some();
            if repaint || self.last.as_ref() != Some(&pos) {
                if repaint {
                    self.frame = Some(self.art.frame(self.prefs, self.facing, phase));
                }
                desktop.present(&pos, self.frame.as_ref().unwrap(), repaint)?;
                self.last = Some(pos);
                if phase.is_some() {
                    self.frame = None;
                }
            }
        } else if self.last.take().is_some() {
            desktop.hide()?;
            self.frame = None;
        }
        Ok(())
    }
}

fn quit() {
    let _ = slint::quit_event_loop();
}

fn create_tray(panel: &Panel) -> Result<Option<HandTray>> {
    if !platform::tray_host() {
        return Ok(None);
    }
    let tray = HandTray::new()?;
    let weak = panel.as_weak();
    tray.on_open_panel(move |about| {
        if let Some(win) = weak.upgrade() {
            win.set_about(about);
            win.window().set_minimized(false);
            let _ = win.show();
        }
    });
    let weak = panel.as_weak();
    tray.on_action(move |index| {
        if let Some(win) = weak.upgrade() {
            win.invoke_action(index);
        }
    });
    tray.on_exit_app(quit);
    tray.show()?;
    panel.set_tray(true);
    // If the host disappeared, don't leave a hidden app with no way to quit.
    panel.window().on_close_requested(|| {
        if !platform::tray_host() {
            quit();
        }
        slint::CloseRequestResponse::HideWindow
    });
    Ok(Some(tray))
}

fn main() -> Result<()> {
    let mut active = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--active" => active = true,
            "-V" | "--version" => {
                println!("look-the-hand {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                println!(
                    "look-the-hand [--active]\nCtrl + Alt (Option en macOS) + H alterna la mano, J señala, K oculta."
                );
                return Ok(());
            }
            _ => anyhow::bail!("Opción desconocida: {arg}"),
        }
    }
    let panel = Panel::new()?;
    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("io.lookthehand")?;
    panel.set_version(env!("CARGO_PKG_VERSION").into());
    panel.on_exit_app(quit);
    let tray = create_tray(&panel).unwrap_or_else(|e| {
        eprintln!("No se pudo crear el icono de bandeja: {e}");
        None
    });
    #[cfg(target_os = "linux")]
    ctrlc::set_handler(|| {
        let _ = slint::quit_event_loop();
    })?;
    let app = Rc::new(RefCell::new(App::new(&panel, active)));
    let state = app.clone();
    let weak = panel.as_weak();
    panel.on_reconnect(move || {
        if let Some(win) = weak.upgrade() {
            state.borrow_mut().desktop = App::connect(&win);
        }
    });
    let state = app.clone();
    panel.on_action(move |index| {
        let action = match index {
            0 => Action::Toggle,
            1 => Action::Point,
            _ => Action::Hide,
        };
        state.borrow_mut().requests.push(action);
    });
    let state = app.clone();
    panel.on_try_it(move |i| {
        let effect = match i {
            0 => Effect::Left,
            1 => Effect::Right,
            _ => Effect::Attention,
        };
        state.borrow_mut().preview_start = Some((Instant::now(), effect));
    });
    let state = app.clone();
    let weak = panel.as_weak();
    panel.on_customize(move || {
        if let Some(win) = weak.upgrade() {
            state.borrow_mut().customize(&win);
        }
    });

    let timer = Timer::default();
    let weak = panel.as_weak();
    let tray = tray.map(Rc::new);
    let tray_state = tray.clone();
    let state_handle = app.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let mut state = state_handle.borrow_mut();
        if let Err(error) = state.tick(&win) {
            eprintln!("{error:#}");
            state.desktop = None;
            state.mode = Mode::default();
            state.frame = None;
            state.last = None;
            win.set_available(false);
            win.set_following(false);
            win.set_pointing(false);
            win.set_notice(format!("No se pudo mostrar la mano. {error}").into());
        }
        if let Some(icon) = &tray_state {
            if icon.get_following() != win.get_following() {
                icon.set_following(win.get_following());
            }
            if icon.get_available() != win.get_available() {
                icon.set_available(win.get_available());
            }
        }
    });
    panel.show()?;
    let result = slint::run_event_loop();
    timer.stop();
    // Closing a panel can leave Slint callbacks alive past the event loop.
    // Tear down the shortcuts, overlay and KWin effects on the GUI thread now.
    app.borrow_mut().desktop = None;
    result?;
    if let Some(icon) = tray {
        icon.hide()?;
    }
    Ok(())
}
