//! Standalone Linux preview. A two-action dialog for bootstrap applications.
use std::ffi::{CString, c_char, c_int, c_void};

type Display = *mut c_void;
type Window = usize;

#[link(name = "X11")]
unsafe extern "C" {
    fn XOpenDisplay(name: *const c_char) -> Display;
    fn XDefaultRootWindow(d: Display) -> Window;
    fn XCreateSimpleWindow(
        d: Display,
        parent: Window,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        border: u32,
        fg: usize,
        bg: usize,
    ) -> Window;
    fn XStoreName(d: Display, w: Window, title: *const c_char) -> c_int;
    fn XInternAtom(d: Display, name: *const c_char, only: i32) -> usize;
    fn XSetWMProtocols(d: Display, w: Window, atoms: *mut usize, n: i32) -> i32;
    fn XSelectInput(d: Display, w: Window, events: isize) -> c_int;
    fn XMapWindow(d: Display, w: Window) -> c_int;
    fn XDefaultGC(d: Display, screen: i32) -> *mut c_void;
    fn XDefaultScreen(d: Display) -> i32;
    fn XSetForeground(d: Display, gc: *mut c_void, color: usize) -> c_int;
    fn XFillRectangle(
        d: Display,
        w: Window,
        gc: *mut c_void,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> c_int;
    fn XDrawString(
        d: Display,
        w: Window,
        gc: *mut c_void,
        x: i32,
        y: i32,
        text: *const c_char,
        len: i32,
    ) -> c_int;
    fn XNextEvent(d: Display, event: *mut usize) -> c_int;
    fn XLookupKeysym(event: *mut usize, index: i32) -> usize;
    fn XCloseDisplay(d: Display) -> c_int;
}

/// Both mouse clicks and Enter accept the action. Escape and window close cancel.
#[cfg(target_arch = "x86_64")]
pub fn confirm(title: &str, message: &str, action: &str) -> std::io::Result<bool> {
    let title = CString::new(title)?;
    unsafe {
        let d = XOpenDisplay(std::ptr::null());
        if d.is_null() {
            return Err(std::io::Error::other("No X11 display. Use the CLI."));
        }
        let w = XCreateSimpleWindow(d, XDefaultRootWindow(d), 0, 0, 520, 150, 0, 0, 0xf7f7fb);
        XStoreName(d, w, title.as_ptr());
        let mut close = XInternAtom(d, c"WM_DELETE_WINDOW".as_ptr(), 0);
        XSetWMProtocols(d, w, &mut close, 1);
        XSelectInput(d, w, 1 | 4 | 32768);
        XMapWindow(d, w);
        let gc = XDefaultGC(d, XDefaultScreen(d));
        let label = |x, y, s: &str, color| {
            XSetForeground(d, gc, color);
            XDrawString(d, w, gc, x, y, s.as_ptr().cast(), s.len() as i32);
        };
        let mut event = [0usize; 24];
        let result = loop {
            XNextEvent(d, event.as_mut_ptr());
            match event[0] as i32 {
                12 => {
                    for (i, line) in message.lines().enumerate() {
                        label(22, 30 + 20 * i as i32, line, 0x282532);
                    }
                    label(290, 114, "Cancel", 0x282532);
                    XSetForeground(d, gc, 0x5941bb);
                    XFillRectangle(d, w, gc, 380, 90, 115, 38);
                    label(405, 114, action, 0xffffff);
                }
                2 => match XLookupKeysym(event.as_mut_ptr(), 0) {
                    0xff0d => break true,
                    0xff1b => break false,
                    _ => {}
                },
                4 => {
                    // XButtonEvent x,y and button on Linux x86-64.
                    let x = event[8] as i32;
                    let y = (event[8] >> 32) as i32;
                    if event[10] >> 32 == 1 && (90..128).contains(&y) {
                        if (380..495).contains(&x) {
                            break true;
                        }
                        if (265..365).contains(&x) {
                            break false;
                        }
                    }
                }
                33 if event[7] == close => break false,
                _ => {}
            }
        };
        XCloseDisplay(d);
        Ok(result)
    }
}
