#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod model;
mod platform;
mod session;
mod updates;

use anyhow::Result;
use art::{Art, Frame};
use model::{Action, Animation, Binding, Effect, Facing, Mode, Settings, Target};
use platform::Desktop;
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

slint::include_modules!();

fn apply_language(index: usize) {
    let locale = sys_locale::get_locale().unwrap_or_default();
    if let Err(e) = slint::select_bundled_translation(model::language(index, &locale)) {
        eprintln!("Translation: {e:?}");
    }
}

fn display_keys(panel: &Panel, bindings: [Binding; 3]) {
    panel.set_toggle_key(bindings[0].label().into());
    panel.set_point_key(bindings[1].label().into());
    panel.set_hide_key(bindings[2].label().into());
}

fn warning(panel: &Panel, desktop: &dyn Desktop) {
    let text = desktop.warning();
    panel.set_notice(match text {
        "" => Notice::Clear,
        "kwin" => Notice::Clicks,
        _ => {
            panel.set_conflicts(text.into());
            Notice::Conflict
        }
    });
}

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
    fn new(panel: &Panel, active: bool, prefs: Settings) -> Self {
        apply_language(prefs.language);
        panel.set_language(prefs.language as i32);
        panel.set_theme(prefs.theme as i32);
        panel.set_left_on(prefs.effects[0]);
        panel.set_right_on(prefs.effects[1]);
        panel.set_attention_on(prefs.effects[2]);
        panel.set_reduced(prefs.reduced_motion);
        panel.set_hidden(prefs.start_hidden);
        #[cfg(windows)]
        if session::is_packaged() {
            panel.set_msix(true);
            panel.set_store(session::from_store());
        }
        #[cfg(not(windows))]
        if let Err(e) = session::upgrade_login() {
            eprintln!("Autostart: {e:#}");
            panel.set_login_error(true);
        }
        panel.set_login(session::enabled());
        panel.set_tone(prefs.color as i32);
        panel.set_hand_size(prefs.size as i32);
        panel.set_wide(prefs.wide);
        panel.set_mac(cfg!(target_os = "macos"));
        display_keys(panel, prefs.bindings);
        let desktop = Self::connect(panel, &prefs);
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

    fn connect(panel: &Panel, prefs: &Settings) -> Option<Box<dyn Desktop>> {
        let labels = [
            panel.get_toggle_label(),
            panel.get_point_label(),
            panel.get_hide_label(),
        ];
        match platform::connect(prefs.bindings, labels) {
            Ok(d) => {
                panel.set_available(true);
                warning(panel, d.as_ref());
                Some(d)
            }
            Err(error) => {
                eprintln!("{error:#}");
                panel.set_available(false);
                panel.set_notice(
                    if cfg!(target_os = "linux")
                        && (std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
                            || std::env::var_os("WAYLAND_DISPLAY").is_some())
                    {
                        Notice::Wayland
                    } else {
                        Notice::Desktop
                    },
                );
                None
            }
        }
    }

    fn reconnect(&mut self, panel: &Panel) {
        self.desktop = None;
        self.frame = None;
        self.last = None;
        self.buttons = None;
        self.mode = Mode::default();
        self.requests.clear();
        panel.set_following(false);
        panel.set_pointing(false);
        self.desktop = Self::connect(panel, &self.prefs);
    }

    fn store(&self, panel: &Panel) {
        if let Err(e) = self.prefs.save() {
            eprintln!("Settings: {e}");
            panel.set_notice(Notice::Storage);
        }
    }

    fn bind(&mut self, panel: &Panel, index: i32, modifiers: i32, letter: &str) {
        let mut next = self.prefs;
        if index < 0 {
            next.bindings = Settings::default().bindings;
        } else if let Some(binding) = next.bindings.get_mut(index as usize) {
            *binding = Binding {
                modifiers: modifiers as usize,
                key: letter.chars().next().unwrap_or(' ').to_ascii_uppercase(),
            };
        }
        if !next.valid_bindings() {
            panel.set_key_error(true);
            return;
        }
        panel.set_key_error(false);
        panel.set_editing(-1);
        let old = self.prefs;
        self.prefs = next;
        self.reconnect(panel);
        // Keep a working shortcut map if the OS refused an edited binding.
        if index >= 0
            && self
                .desktop
                .as_ref()
                .is_some_and(|d| !d.warning().is_empty())
        {
            let conflict = panel.get_conflicts();
            self.prefs = old;
            self.reconnect(panel);
            panel.set_conflicts(conflict);
            panel.set_notice(Notice::Conflict);
            return;
        }
        display_keys(panel, self.prefs.bindings);
        self.store(panel);
    }

    fn customize(&mut self, panel: &Panel) {
        let old = self.prefs;
        self.prefs = Settings {
            color: panel.get_tone() as usize,
            size: panel.get_hand_size() as usize,
            wide: panel.get_wide(),
            language: panel.get_language() as usize,
            theme: panel.get_theme() as usize,
            reduced_motion: panel.get_reduced(),
            effects: [
                panel.get_left_on(),
                panel.get_right_on(),
                panel.get_attention_on(),
            ],
            start_hidden: panel.get_hidden(),
            ..old
        };
        if self.prefs.language != old.language {
            apply_language(self.prefs.language);
            #[cfg(target_os = "linux")]
            if std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland") {
                self.reconnect(panel);
            }
        }
        if self.prefs.color != old.color {
            self.art = Art::new(self.prefs.color);
        }
        self.mode.cancel_disabled(&self.prefs);
        self.frame = None;
        self.preview_start = None;
        self.preview(panel, None);
        self.store(panel);
    }

    fn preview(&self, panel: &Panel, phase: Option<Animation>) {
        panel.set_playing(phase.map_or(-1, |a| a.effect as i32));
        let p = self.art.preview(self.prefs, phase);
        let buffer =
            SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(p.data(), p.width(), p.height());
        panel.set_preview(Image::from_rgba8_premultiplied(buffer));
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
            if self.prefs.allows(action) {
                self.mode.apply(action, now, pos);
            }
        }
        for action in self.requests.drain(..) {
            if !self.prefs.allows(action) {
                continue;
            }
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
            warning(panel, desktop.as_ref());
        }
        let pointer = if self.mode.following {
            desktop.cursor()?
        } else {
            Target::default()
        };
        let buttons = self.mode.following.then(|| desktop.buttons()).flatten();
        if let (Some(old), Some(new)) = (self.buttons, buttons) {
            for (bit, effect) in [(1, Effect::Left), (2, Effect::Right)] {
                if new & !old & bit != 0 && self.prefs.effects[effect as usize] {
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

fn show(panel: &Panel, page: i32) {
    panel.set_editing(-1);
    panel.set_page(page);
    panel.window().set_minimized(false);
    let _ = panel.show();
}

fn create_tray(panel: &Panel) -> Result<Option<HandTray>> {
    if !platform::tray_host() {
        return Ok(None);
    }
    let tray = HandTray::new()?;
    let weak = panel.as_weak();
    tray.on_open_panel(move |page| {
        if let Some(win) = weak.upgrade() {
            show(&win, page);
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
    panel.window().on_close_requested(|| {
        if !platform::tray_host() {
            quit();
        }
        slint::CloseRequestResponse::HideWindow
    });
    Ok(Some(tray))
}

fn callbacks(panel: &Panel, app: &Rc<RefCell<App>>) {
    let weak = panel.as_weak();
    let state = app.clone();
    panel.on_reconnect(move || {
        if let Some(win) = weak.upgrade() {
            state.borrow_mut().reconnect(&win);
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
    let weak = panel.as_weak();
    panel.on_set_login_enabled(move |on| {
        if let Some(win) = weak.upgrade() {
            match session::set_enabled(on) {
                Ok(()) => {
                    win.set_login(on);
                    win.set_login_error(false);
                }
                Err(e) => {
                    eprintln!("Autostart: {e:#}");
                    win.set_login_error(true);
                }
            }
        }
    });
    let state = app.clone();
    let weak = panel.as_weak();
    panel.on_edit(move |i| {
        if let Some(win) = weak.upgrade() {
            let key = state.borrow().prefs.bindings[i as usize];
            win.set_editing(i);
            win.set_key_error(false);
            win.set_letter(key.key.to_string().into());
            win.set_modifiers(key.modifiers as i32);
        }
    });
    let state = app.clone();
    let weak = panel.as_weak();
    panel.on_bind(move |i, m, k| {
        if let Some(win) = weak.upgrade() {
            state.borrow_mut().bind(&win, i, m, k.as_str());
        }
    });
    let weak = panel.as_weak();
    panel.on_check_updates(move || {
        if let Some(win) = weak.upgrade() {
            if win.get_update() == Check::Checking {
                return;
            }
            win.set_update(Check::Checking);
            let handle = win.as_weak();
            std::thread::spawn(move || {
                let latest = updates::check();
                let _ = handle.upgrade_in_event_loop(move |win| {
                    let status = match latest {
                        Some(tag) if tag.is_empty() => Check::Current,
                        Some(tag) => {
                            win.set_latest(tag.into());
                            Check::New
                        }
                        None => Check::Unknown,
                    };
                    win.set_update(status);
                });
            });
        }
    });
    let weak = panel.as_weak();
    panel.on_open_releases(move || {
        if webbrowser::open(updates::RELEASES).is_err()
            && let Some(win) = weak.upgrade()
        {
            win.set_update(Check::Browser);
        }
    });
}

fn help(locale: &str) -> &'static str {
    match locale {
        "es" => "Mostrar la mano al abrir · Mostrar el panel · Iniciar en la bandeja",
        "de" => "Hand einblenden · Fenster anzeigen · Im Infobereich starten",
        "it" => "Mostra la mano · Mostra il pannello · Avvia nell’area di notifica",
        "pt" => "Mostrar a mão · Mostrar o painel · Iniciar na bandeja",
        "fr" => "Activer la main · Afficher le panneau · Démarrer en arrière-plan",
        _ => "Show the hand · Show the panel · Start in the tray",
    }
}

fn main() -> Result<()> {
    let mut active = false;
    let (prefs, load_error) = match Settings::load() {
        Ok(p) => (p, false),
        Err(e) => {
            eprintln!("Settings: {e}");
            (Settings::default(), true)
        }
    };
    let mut hidden = prefs.start_hidden;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--active" => active = true,
            "--show" => hidden = false,
            "--tray" => hidden = true,
            "-V" | "--version" => {
                println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                let lang = model::language(
                    prefs.language,
                    &sys_locale::get_locale().unwrap_or_default(),
                );
                println!(
                    "{} [--active] [--show | --tray]\n{}",
                    env!("CARGO_PKG_NAME"),
                    help(lang)
                );
                return Ok(());
            }
            _ => anyhow::bail!("Unknown option: {arg}"),
        }
    }
    let Some(instance) = session::Instance::acquire(active)? else {
        return Ok(());
    };
    let panel = Panel::new()?;
    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("io.lookthehand")?;
    panel.set_version(env!("CARGO_PKG_VERSION").into());
    panel.on_exit_app(quit);
    let app = Rc::new(RefCell::new(App::new(&panel, active, prefs)));
    if load_error {
        panel.set_notice(Notice::Storage);
    }
    let tray = create_tray(&panel).unwrap_or_else(|e| {
        eprintln!("Tray: {e}");
        None
    });
    #[cfg(target_os = "linux")]
    ctrlc::set_handler(|| {
        let _ = slint::quit_event_loop();
    })?;
    callbacks(&panel, &app);
    let timer = Timer::default();
    let weak = panel.as_weak();
    let tray = tray.map(Rc::new);
    let tray_state = tray.clone();
    let state_handle = app.clone();
    let mut last_check = Instant::now();
    timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let mut state = state_handle.borrow_mut();
        if last_check.elapsed() >= Duration::from_millis(300) {
            last_check = Instant::now();
            if let Some(activate) = instance.take_request() {
                show(&win, 0);
                if activate && !state.mode.following {
                    state.requests.push(Action::Toggle);
                }
            }
        }
        if let Err(error) = state.tick(&win) {
            eprintln!("{error:#}");
            state.desktop = None;
            state.mode = Mode::default();
            state.frame = None;
            state.last = None;
            win.set_available(false);
            win.set_following(false);
            win.set_pointing(false);
            win.set_notice(Notice::Desktop);
        }
        if let Some(icon) = &tray_state {
            if icon.get_following() != win.get_following() {
                icon.set_following(win.get_following());
            }
            if icon.get_available() != win.get_available() {
                icon.set_available(win.get_available());
            }
            if icon.get_attention_on() != win.get_attention_on() {
                icon.set_attention_on(win.get_attention_on());
            }
        }
    });
    if !hidden || tray.is_none() || !panel.get_available() || panel.get_notice() != Notice::Clear {
        panel.show()?;
    }
    let result = if tray.is_some() {
        slint::run_event_loop_until_quit()
    } else {
        slint::run_event_loop()
    };
    timer.stop();
    app.borrow_mut().desktop = None;
    result?;
    if let Some(icon) = tray {
        icon.hide()?;
    }
    Ok(())
}
