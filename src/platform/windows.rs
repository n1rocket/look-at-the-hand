use super::{Action, Desktop, Frame, Result, Shortcuts, Target};
use std::{
    io,
    ptr::{self, null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, POINT, SIZE},
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::*,
    },
    core::w,
};

pub struct Overlay {
    keys: Shortcuts,
    window: HWND,
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

impl Overlay {
    pub fn new(bindings: [crate::model::Binding; 3]) -> Result<Self> {
        let keys = Shortcuts::new(bindings)?;
        // SAFETY: STATIC is a system class. The window is created, used and
        // destroyed on Slint's GUI thread. It never accepts mouse or key input.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                w!("STATIC"),
                w!("Look at the Hand Overlay"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        Ok(Self { keys, window })
    }

    fn upload(&self, image: &Frame, top_left: POINT) -> Result<()> {
        let size = SIZE {
            cx: image.pixels.width() as i32,
            cy: image.pixels.height() as i32,
        };
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.cx,
                biHeight: -size.cy,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let mut pixels = null_mut();
        let data = image.bgra();
        // SAFETY: the top-down 32-bit DIB has exactly width*height*4 writable
        // bytes. Restore the selected GDI object before releasing the bitmap.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err(io::Error::last_os_error().into());
            }
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            if bitmap.is_null() {
                let error = io::Error::last_os_error();
                DeleteDC(dc);
                return Err(error.into());
            }
            ptr::copy_nonoverlapping(data.as_ptr(), pixels.cast(), data.len());
            let old = SelectObject(dc, bitmap);
            let result = check(UpdateLayeredWindow(
                self.window,
                null_mut(),
                &top_left,
                &size,
                dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ));
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            result?;
        }
        Ok(())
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
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
        };
        // SAFETY: the high bit reports the current state of each mouse button.
        unsafe {
            let left = GetAsyncKeyState(VK_LBUTTON.into()) < 0;
            let right = GetAsyncKeyState(VK_RBUTTON.into()) < 0;
            Some(u8::from(left) | (u8::from(right) << 1))
        }
    }

    fn cursor(&mut self) -> Result<Target> {
        let mut p = POINT::default();
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: both output pointers refer to initialized stack allocations.
        unsafe {
            check(GetCursorPos(&mut p))?;
            check(GetMonitorInfoW(
                MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST),
                &mut info,
            ))?;
        }
        let m = info.rcMonitor;
        Ok(Target {
            x: p.x,
            y: p.y,
            left: m.left,
            top: m.top,
            width: m.right - m.left,
            height: m.bottom - m.top,
            ..Default::default()
        })
    }

    fn present(&mut self, at: &Target, image: &Frame, changed: bool) -> Result<()> {
        let pos = POINT {
            x: at.x - image.hot_x,
            y: at.y - image.hot_y,
        };
        if changed {
            self.upload(image, pos)?;
        }
        // SAFETY: self owns the live window; SWP_NOACTIVATE preserves focus.
        unsafe {
            check(SetWindowPos(
                self.window,
                HWND_TOPMOST,
                pos.x,
                pos.y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ))?;
        }
        Ok(())
    }

    fn hide(&mut self) -> Result<()> {
        // SAFETY: the window remains valid until Drop.
        unsafe {
            ShowWindow(self.window, SW_HIDE);
        }
        Ok(())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        // SAFETY: this is the only owner and destructor of the window.
        unsafe {
            DestroyWindow(self.window);
        }
    }
}
