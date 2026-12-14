use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Left,
    Right,
    Attention,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Animation {
    pub effect: Effect,
    pub phase: f32,
}

impl Effect {
    pub fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Left => 1650,
            Self::Right => 950,
            Self::Attention => 1350,
        })
    }

    pub fn sample(self, elapsed: Duration) -> Option<Animation> {
        (elapsed < self.duration()).then(|| Animation {
            effect: self,
            phase: elapsed.as_secs_f32() / self.duration().as_secs_f32(),
        })
    }
}

pub const SIZES: [f32; 3] = [0.55, 0.81, 1.08];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub color: usize,
    pub size: usize,
    pub wide: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            color: 0,
            size: 1,
            wide: false,
        }
    }
}

impl Settings {
    fn file() -> Result<PathBuf> {
        Ok(ProjectDirs::from("io", "LookTheHand", "look-the-hand")
            .context("No se encontró el directorio de preferencias")?
            .config_dir()
            .join("settings.json"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::file()?;
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut prefs: Self = serde_json::from_slice(&fs::read(path)?)?;
        prefs.color = prefs.color.min(2);
        prefs.size = prefs.size.min(2);
        Ok(prefs)
    }

    pub fn save(self) -> Result<()> {
        let path = Self::file()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(&self)?)?;
        fs::rename(temp, path)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Point,
    Click(Effect),
    Hide,
}

// All coordinates use the same units as the native overlay on this desktop.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Target {
    pub x: i32,
    pub y: i32,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub output: String,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Facing {
    pub left: bool,
    pub up: bool,
}

impl Facing {
    // Keep the stick on its current side while both orientations fit.
    pub fn adjust(&mut self, pos: &Target, prefs: Settings) {
        fn flip(previous: bool, at: i32, span: i32, space: i32) -> bool {
            let margin = space.min(span / 2);
            if at < margin {
                false
            } else if span - at <= margin {
                true
            } else {
                previous
            }
        }

        let scale = SIZES[prefs.size];
        self.left = flip(
            self.left,
            pos.x - pos.left,
            pos.width,
            (346.0 * scale) as i32 + 28,
        );
        self.up = flip(
            self.up,
            pos.y - pos.top,
            pos.height,
            (150.0 * scale) as i32 + 20,
        );
    }
}

#[derive(Default)]
pub struct Mode {
    pub following: bool,
    burst: Option<(Instant, Target, Effect)>,
}

impl Mode {
    pub fn apply(&mut self, action: Action, now: Instant, pos: Target) {
        match action {
            Action::Toggle => {
                self.following = !self.following;
                self.burst = None;
            }
            Action::Hide => *self = Self::default(),
            Action::Point => self.burst = Some((now, pos, Effect::Attention)),
            Action::Click(effect) => {
                if self.following && !self.pointing() {
                    self.burst = Some((now, pos, effect));
                }
            }
        }
    }

    pub fn pointing(&self) -> bool {
        matches!(self.burst, Some((_, _, Effect::Attention)))
    }

    pub fn sample(
        &mut self,
        now: Instant,
        pointer: &Target,
    ) -> Option<(Target, Option<Animation>)> {
        if let Some((start, target, effect)) = &self.burst {
            // Moving away from an ordinary click must never freeze a drag.
            let nearby = pointer.output == target.output
                && pointer.x.abs_diff(target.x) <= 6
                && pointer.y.abs_diff(target.y) <= 6;
            if (self.pointing() || nearby)
                && let Some(animation) = effect.sample(now.saturating_duration_since(*start))
            {
                return Some((target.clone(), Some(animation)));
            }
            self.burst = None;
        }
        self.following.then(|| (pointer.clone(), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(x: i32) -> Target {
        Target {
            x,
            y: 100,
            width: 1920,
            height: 1080,
            ..Default::default()
        }
    }

    #[test]
    fn point_stays_put_then_resumes_previous_mode() {
        let t = Instant::now();
        for following in [false, true] {
            let mut mode = Mode {
                following,
                ..Default::default()
            };
            mode.apply(Action::Point, t, at(10));
            assert_eq!(
                mode.sample(t + Effect::Attention.duration() / 2, &at(500)),
                Some((
                    at(10),
                    Some(Animation {
                        effect: Effect::Attention,
                        phase: 0.5
                    })
                ))
            );
            assert_eq!(
                mode.sample(t + Effect::Attention.duration(), &at(500)),
                following.then(|| (at(500), None))
            );
        }
    }

    #[test]
    fn repeated_point_restarts_and_hide_cancels_both() {
        let mut mode = Mode::default();
        let t = Instant::now();
        mode.apply(Action::Toggle, t, at(0));
        mode.apply(Action::Point, t, at(1));
        mode.apply(Action::Point, t + Effect::Attention.duration() / 2, at(2));
        assert_eq!(
            mode.sample(t + Effect::Attention.duration(), &at(3)),
            Some((
                at(2),
                Some(Animation {
                    effect: Effect::Attention,
                    phase: 0.5
                })
            ))
        );
        mode.apply(Action::Hide, t + Effect::Attention.duration(), at(4));
        assert!(!mode.pointing() && !mode.following);
        assert_eq!(mode.sample(t + Effect::Attention.duration(), &at(4)), None);
    }

    #[test]
    fn clicks_require_following_and_never_steal_a_pinned_target() {
        let t = Instant::now();
        let mut mode = Mode::default();
        for effect in [Effect::Left, Effect::Right] {
            mode.apply(Action::Click(effect), t, at(1));
            assert!(mode.sample(t, &at(1)).is_none());
            mode.apply(Action::Toggle, t, at(1));
            mode.apply(Action::Click(effect), t, at(1));
            assert_eq!(
                mode.sample(t, &at(1)),
                Some((at(1), effect.sample(Duration::ZERO)))
            );
            assert_eq!(mode.sample(t, &at(20)), Some((at(20), None)));
            mode.apply(Action::Point, t, at(20));
            mode.apply(Action::Click(effect), t, at(40));
            assert_eq!(
                mode.sample(t, &at(40)),
                Some((at(20), Effect::Attention.sample(Duration::ZERO)))
            );
            mode.apply(Action::Hide, t, at(0));
        }
    }

    #[test]
    fn edges_account_for_negative_monitor_origin_and_do_not_flicker() {
        let mut facing = Facing::default();
        let mut p = Target {
            left: -1920,
            y: 1079,
            ..at(-5)
        };
        facing.adjust(&p, Settings::default());
        assert!(facing.left && facing.up);
        p.x = -1000;
        facing.adjust(&p, Settings::default());
        assert!(facing.left);
        p.x = -1919;
        p.y = 5;
        facing.adjust(&p, Settings::default());
        assert!(!facing.left && !facing.up);
    }
}
