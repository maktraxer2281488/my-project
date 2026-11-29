//! Экранная клавиатура на iOS. miniquad 0.4 на iOS пропускает запрос
//! show_keyboard, поэтому скрытое поле ввода движка (UITextField) делаем
//! активным сами. Вызывается из кадра — он идёт в главном потоке UIKit.

#[cfg(target_os = "ios")]
mod imp {
    use std::ffi::c_void;
    type Id = *mut c_void;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const u8) -> Id;
        fn sel_registerName(name: *const u8) -> Id;
        fn objc_msgSend();
    }

    unsafe fn sel(n: &str) -> Id {
        sel_registerName(n.as_ptr())
    }
    unsafe fn send0(o: Id, s: &str) -> Id {
        let f: unsafe extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        f(o, sel(s))
    }
    unsafe fn send_idx(o: Id, s: &str, i: usize) -> Id {
        let f: unsafe extern "C" fn(Id, Id, usize) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        f(o, sel(s), i)
    }
    unsafe fn send_bool(o: Id, s: &str, a: Id) -> bool {
        let f: unsafe extern "C" fn(Id, Id, Id) -> bool = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        f(o, sel(s), a)
    }

    /// Ищет поле ввода в дереве окон.
    unsafe fn find(view: Id, cls: Id, depth: u32) -> Id {
        if view.is_null() || depth > 6 {
            return std::ptr::null_mut();
        }
        if send_bool(view, "isKindOfClass:\0", cls) {
            return view;
        }
        let subs = send0(view, "subviews\0");
        if subs.is_null() {
            return std::ptr::null_mut();
        }
        let n = send0(subs, "count\0") as usize;
        for i in 0..n {
            let r = find(send_idx(subs, "objectAtIndex:\0", i), cls, depth + 1);
            if !r.is_null() {
                return r;
            }
        }
        std::ptr::null_mut()
    }

    pub fn show(on: bool) {
        unsafe {
            let app = send0(objc_getClass(b"UIApplication\0".as_ptr()), "sharedApplication\0");
            if app.is_null() {
                return;
            }
            let win = send0(app, "keyWindow\0");
            let tf = find(win, objc_getClass(b"UITextField\0".as_ptr()), 0);
            if tf.is_null() {
                return;
            }
            send0(tf, if on { "becomeFirstResponder\0" } else { "resignFirstResponder\0" });
        }
    }
}

/// Показать или спрятать экранную клавиатуру.
pub fn show(on: bool) {
    #[cfg(target_os = "ios")]
    imp::show(on);
    macroquad::miniquad::window::show_keyboard(on);
}
