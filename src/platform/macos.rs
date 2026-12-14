use super::{Action, Desktop, Frame, Result, Shortcuts, Target};
use anyhow::Context;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSImage, NSImageView, NSPanel, NSScreen,
    NSStatusWindowLevel, NSWindowCollectionBehavior as Behavior, NSWindowStyleMask as Style,
};
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize};

pub struct Overlay {
    keys: Shortcuts,
    marker: MainThreadMarker,
    panel: Retained<NSPanel>,
    view: Retained<NSImageView>,
}

impl Overlay {
    pub fn new(bindings: [crate::model::Binding; 3]) -> Result<Self> {
        let marker = MainThreadMarker::new().context("AppKit necesita el hilo principal")?;
        let keys = Shortcuts::new(bindings)?;
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(marker),
            rect,
            Style::Borderless | Style::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setIgnoresMouseEvents(true);
        panel.setHidesOnDeactivate(false);
        panel.setLevel(NSStatusWindowLevel);
        panel.setCollectionBehavior(
            Behavior::CanJoinAllSpaces | Behavior::FullScreenAuxiliary | Behavior::IgnoresCycle,
        );
        let view = NSImageView::initWithFrame(NSImageView::alloc(marker), rect);
        panel.setContentView(Some(&view));
        Ok(Self {
            keys,
            marker,
            panel,
            view,
        })
    }
}

impl Desktop for Overlay {
    fn warning(&self) -> &str {
        &self.keys.warning
    }
    fn events(&mut self) -> Result<Vec<(Action, Target)>> {
        self.keys
            .drain()
            .into_iter()
            .map(|a| Ok((a, self.cursor()?)))
            .collect()
    }

    fn buttons(&self) -> Option<u8> {
        Some((NSEvent::pressedMouseButtons() & 3) as u8)
    }

    fn cursor(&mut self) -> Result<Target> {
        // AppKit uses an upward Y axis. Work in negated Y everywhere else,
        // so displays to the left or above the primary keep their offsets.
        let p = NSEvent::mouseLocation();
        let r = NSScreen::screens(self.marker)
            .iter()
            .map(|s| s.frame())
            .find(|r| {
                p.x >= r.origin.x
                    && p.x < r.origin.x + r.size.width
                    && p.y >= r.origin.y
                    && p.y < r.origin.y + r.size.height
            })
            .context("No se encontró la pantalla activa")?;
        Ok(Target {
            x: p.x.round() as i32,
            y: -p.y.round() as i32,
            left: r.origin.x as i32,
            top: -(r.origin.y + r.size.height) as i32,
            width: r.size.width as i32,
            height: r.size.height as i32,
            ..Default::default()
        })
    }

    fn present(&mut self, at: &Target, image: &Frame, changed: bool) -> Result<()> {
        if changed {
            let data = NSData::with_bytes(&image.pixels.encode_png()?);
            let icon = NSImage::initWithData(NSImage::alloc(), &data)
                .context("No se pudo crear la imagen del guante")?;
            let size = NSSize::new(image.pixels.width() as f64, image.pixels.height() as f64);
            self.panel.setContentSize(size);
            self.view
                .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
            self.view.setImage(Some(&icon));
        }
        self.panel.setFrameTopLeftPoint(NSPoint::new(
            (at.x - image.hot_x) as f64,
            (image.hot_y - at.y) as f64,
        ));
        if !self.panel.isVisible() {
            self.panel.orderFrontRegardless();
        }
        Ok(())
    }

    fn hide(&mut self) -> Result<()> {
        self.panel.orderOut(None);
        Ok(())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.panel.orderOut(None);
    }
}
