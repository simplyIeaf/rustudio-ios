use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};

type Id = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Insets {
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn sel_registerName(name: *const c_char) -> Id;
    fn objc_msgSend();
    fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
    fn objc_registerClassPair(class: Id);
    fn class_addMethod(class: Id, selector: Id, imp: *const c_void, types: *const c_char) -> bool;
}

#[link(name = "UIKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "UniformTypeIdentifiers", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    static kCTFontURLAttribute: *const c_void;
    fn CTFontDescriptorCreateWithNameAndSize(name: *const c_void, size: f64) -> *const c_void;
    fn CTFontDescriptorCreateMatchingFontDescriptor(descriptor: *const c_void, mandatory: *const c_void) -> *const c_void;
    fn CTFontDescriptorCopyAttribute(descriptor: *const c_void, attribute: *const c_void) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFURLGetFileSystemRepresentation(url: *const c_void, resolve: u8, buffer: *mut u8, max: isize) -> u8;
    fn CFRelease(object: *const c_void);
}

static LAST_INSETS: Mutex<[f32; 4]> = Mutex::new([0.0; 4]);
static KEYBOARD_POINTS: AtomicU64 = AtomicU64::new(0);
static OBSERVER: Once = Once::new();
static PICKER_DELEGATE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static PICK_DONE: Mutex<Option<PickCallback>> = Mutex::new(None);

pub type PickCallback = Box<dyn FnOnce(Vec<PathBuf>) + Send>;

unsafe fn imp<F: Copy>() -> F {
    let f = objc_msgSend as unsafe extern "C" fn();
    unsafe { std::mem::transmute_copy(&f) }
}

unsafe fn selector(name: &CStr) -> Id {
    unsafe { sel_registerName(name.as_ptr()) }
}

unsafe fn class(name: &CStr) -> Id {
    unsafe { objc_getClass(name.as_ptr()) }
}

unsafe fn msg0(receiver: Id, name: &CStr) -> Id {
    let f: unsafe extern "C" fn(Id, Id) -> Id = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg1(receiver: Id, name: &CStr, a: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Id, Id) -> Id = unsafe { imp() };
    unsafe { f(receiver, selector(name), a) }
}

unsafe fn msg_f64(receiver: Id, name: &CStr) -> f64 {
    let f: unsafe extern "C" fn(Id, Id) -> f64 = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg_isize(receiver: Id, name: &CStr) -> isize {
    let f: unsafe extern "C" fn(Id, Id) -> isize = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg_index(receiver: Id, name: &CStr, index: usize) -> Id {
    let f: unsafe extern "C" fn(Id, Id, usize) -> Id = unsafe { imp() };
    unsafe { f(receiver, selector(name), index) }
}

unsafe fn msg_bool(receiver: Id, name: &CStr) -> bool {
    let f: unsafe extern "C" fn(Id, Id) -> bool = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg_text(receiver: Id, name: &CStr) -> *const c_char {
    let f: unsafe extern "C" fn(Id, Id) -> *const c_char = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg_rect(receiver: Id, name: &CStr) -> Rect {
    let f: unsafe extern "C" fn(Id, Id) -> Rect = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn msg_insets(receiver: Id, name: &CStr) -> Insets {
    let f: unsafe extern "C" fn(Id, Id) -> Insets = unsafe { imp() };
    unsafe { f(receiver, selector(name)) }
}

unsafe fn nsstring(text: &CStr) -> Id {
    let f: unsafe extern "C" fn(Id, Id, *const c_char) -> Id = unsafe { imp() };
    unsafe { f(class(c"NSString"), selector(c"stringWithUTF8String:"), text.as_ptr()) }
}

fn on_main_thread() -> bool {
    unsafe { libc::pthread_main_np() != 0 }
}

unsafe fn key_window() -> Id {
    unsafe {
        let application = msg0(class(c"UIApplication"), c"sharedApplication");
        if application.is_null() {
            return std::ptr::null_mut();
        }
        let window = msg0(application, c"keyWindow");
        if !window.is_null() {
            return window;
        }
        let windows = msg0(application, c"windows");
        if windows.is_null() {
            return std::ptr::null_mut();
        }
        msg0(windows, c"firstObject")
    }
}

unsafe fn screen_scale() -> f64 {
    unsafe { msg_f64(msg0(class(c"UIScreen"), c"mainScreen"), c"scale") }
}

pub fn is_ipad() -> bool {
    static IPAD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IPAD.get_or_init(|| unsafe { msg_isize(msg0(class(c"UIDevice"), c"currentDevice"), c"userInterfaceIdiom") == 1 })
}

pub fn safe_insets(ppp: f32) -> Option<[f32; 4]> {
    if !on_main_thread() {
        return LAST_INSETS.lock().ok().map(|last| *last);
    }
    let insets = unsafe {
        let window = key_window();
        if window.is_null() {
            return LAST_INSETS.lock().ok().map(|last| *last);
        }
        let e = msg_insets(window, c"safeAreaInsets");
        let s = msg_f64(window, c"contentScaleFactor");
        let k = if ppp > 0.0 && s > 0.0 { s as f32 / ppp } else { 1.0 };
        [e.left as f32 * k, e.top as f32 * k, e.right as f32 * k, e.bottom as f32 * k]
    };
    if let Ok(mut last) = LAST_INSETS.lock() {
        *last = insets;
    }
    Some(insets)
}

extern "C" fn keyboard_changed(_this: Id, _command: Id, notification: Id) {
    unsafe {
        let info = msg0(notification, c"userInfo");
        if info.is_null() {
            return;
        }
        let value = msg1(info, c"objectForKey:", nsstring(c"UIKeyboardFrameEndUserInfoKey"));
        if value.is_null() {
            return;
        }
        let frame = msg_rect(value, c"CGRectValue");
        let bounds = msg_rect(msg0(class(c"UIScreen"), c"mainScreen"), c"bounds");
        let visible = (bounds.y + bounds.h - frame.y).clamp(0.0, frame.h.max(0.0));
        KEYBOARD_POINTS.store(visible.to_bits(), Ordering::Relaxed);
    }
}

fn install_keyboard_observer() {
    OBSERVER.call_once(|| unsafe {
        let base = class(c"NSObject");
        let observer_class = objc_allocateClassPair(base, c"RustudioKeyboardObserver".as_ptr(), 0);
        if observer_class.is_null() {
            return;
        }
        let handler = keyboard_changed as extern "C" fn(Id, Id, Id) as *const c_void;
        class_addMethod(observer_class, selector(c"keyboardChanged:"), handler, c"v@:@".as_ptr());
        objc_registerClassPair(observer_class);
        let observer = msg0(msg0(observer_class, c"alloc"), c"init");
        let center = msg0(class(c"NSNotificationCenter"), c"defaultCenter");
        let add: unsafe extern "C" fn(Id, Id, Id, Id, Id, Id) = imp();
        add(
            center,
            selector(c"addObserver:selector:name:object:"),
            observer,
            selector(c"keyboardChanged:"),
            nsstring(c"UIKeyboardWillChangeFrameNotification"),
            std::ptr::null_mut(),
        );
    });
}

pub fn keyboard_height(ppp: f32) -> f32 {
    if on_main_thread() {
        install_keyboard_observer();
    }
    let points = f64::from_bits(KEYBOARD_POINTS.load(Ordering::Relaxed));
    if points <= 0.0 {
        return 0.0;
    }
    let scale = if on_main_thread() { unsafe { screen_scale() } } else { ppp as f64 };
    let k = if ppp > 0.0 && scale > 0.0 { scale as f32 / ppp } else { 1.0 };
    points as f32 * k
}

pub fn open_url(url: &str) -> bool {
    if !on_main_thread() {
        return false;
    }
    let Ok(text) = CString::new(url) else {
        return false;
    };
    unsafe {
        let target = msg1(class(c"NSURL"), c"URLWithString:", nsstring(&text));
        if target.is_null() {
            return false;
        }
        let application = msg0(class(c"UIApplication"), c"sharedApplication");
        if application.is_null() {
            return false;
        }
        let options = msg0(class(c"NSDictionary"), c"dictionary");
        let open: unsafe extern "C" fn(Id, Id, Id, Id, Id) = imp();
        open(application, selector(c"openURL:options:completionHandler:"), target, options, std::ptr::null_mut());
    }
    true
}

fn percent_encode(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn open_path(path: &Path) -> bool {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    open_url(&format!("shareddocuments://{}", percent_encode(&absolute.to_string_lossy())))
}

const FONT_NAMES: &[&CStr] = &[
    c"AppleSymbols",
    c"STIXGeneral-Regular",
    c"PingFangSC-Regular",
    c"PingFangTC-Regular",
    c"HiraginoSans-W3",
    c"AppleSDGothicNeo-Regular",
    c"GeezaPro",
    c"Thonburi",
    c"DevanagariSangamMN",
    c"KohinoorBangla-Regular",
    c"ArialHebrew",
];

pub fn font_files() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for name in FONT_NAMES {
        unsafe {
            let wanted = CTFontDescriptorCreateWithNameAndSize(nsstring(name).cast_const(), 12.0);
            if wanted.is_null() {
                continue;
            }
            let matched = CTFontDescriptorCreateMatchingFontDescriptor(wanted, std::ptr::null());
            CFRelease(wanted);
            if matched.is_null() {
                continue;
            }
            let url = CTFontDescriptorCopyAttribute(matched, kCTFontURLAttribute);
            CFRelease(matched);
            if url.is_null() {
                continue;
            }
            let mut buffer = [0u8; 1024];
            let ok = CFURLGetFileSystemRepresentation(url, 1, buffer.as_mut_ptr(), buffer.len() as isize) != 0;
            CFRelease(url);
            if !ok {
                continue;
            }
            let len = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
            let path = PathBuf::from(String::from_utf8_lossy(&buffer[..len]).into_owned());
            if !found.contains(&path) {
                found.push(path);
            }
        }
    }
    found
}

fn finish_pick(paths: Vec<PathBuf>) {
    let done = PICK_DONE.lock().ok().and_then(|mut slot| slot.take());
    if let Some(done) = done {
        done(paths);
    }
}

extern "C" fn documents_picked(_this: Id, _command: Id, _picker: Id, urls: Id) {
    let mut paths = Vec::new();
    unsafe {
        let count = msg_isize(urls, c"count") as usize;
        for i in 0..count {
            let url = msg_index(urls, c"objectAtIndex:", i);
            if url.is_null() {
                continue;
            }
            msg_bool(url, c"startAccessingSecurityScopedResource");
            let raw = msg_text(msg0(url, c"path"), c"UTF8String");
            if !raw.is_null() {
                paths.push(PathBuf::from(CStr::from_ptr(raw).to_string_lossy().into_owned()));
            }
        }
    }
    finish_pick(paths);
}

extern "C" fn picker_cancelled(_this: Id, _command: Id, _picker: Id) {
    finish_pick(Vec::new());
}

fn picker_delegate() -> Id {
    *PICKER_DELEGATE.get_or_init(|| unsafe {
        let delegate_class = objc_allocateClassPair(class(c"NSObject"), c"RustudioPickerDelegate".as_ptr(), 0);
        if delegate_class.is_null() {
            return 0;
        }
        let picked = documents_picked as extern "C" fn(Id, Id, Id, Id) as *const c_void;
        let cancelled = picker_cancelled as extern "C" fn(Id, Id, Id) as *const c_void;
        class_addMethod(delegate_class, selector(c"documentPicker:didPickDocumentsAtURLs:"), picked, c"v@:@@".as_ptr());
        class_addMethod(delegate_class, selector(c"documentPickerWasCancelled:"), cancelled, c"v@:@".as_ptr());
        objc_registerClassPair(delegate_class);
        msg0(msg0(delegate_class, c"alloc"), c"init") as usize
    }) as Id
}

unsafe fn top_view_controller() -> Id {
    unsafe {
        let window = key_window();
        if window.is_null() {
            return std::ptr::null_mut();
        }
        let mut top = msg0(window, c"rootViewController");
        while !top.is_null() {
            let next = msg0(top, c"presentedViewController");
            if next.is_null() {
                break;
            }
            top = next;
        }
        top
    }
}

pub fn pick(folder: bool, multiple: bool, done: PickCallback) -> bool {
    if !on_main_thread() {
        return false;
    }
    unsafe {
        let delegate = picker_delegate();
        let top = top_view_controller();
        if delegate.is_null() || top.is_null() {
            return false;
        }
        let identifier = if folder { c"public.folder" } else { c"public.item" };
        let content_type = msg1(class(c"UTType"), c"typeWithIdentifier:", nsstring(identifier));
        if content_type.is_null() {
            return false;
        }
        let list: unsafe extern "C" fn(Id, Id, *const Id, usize) -> Id = imp();
        let types = list(class(c"NSArray"), selector(c"arrayWithObjects:count:"), &content_type, 1);
        let picker = msg1(msg0(class(c"UIDocumentPickerViewController"), c"alloc"), c"initForOpeningContentTypes:", types);
        if picker.is_null() {
            return false;
        }
        let set_flag: unsafe extern "C" fn(Id, Id, bool) = imp();
        set_flag(picker, selector(c"setAllowsMultipleSelection:"), multiple);
        msg1(picker, c"setDelegate:", delegate);
        match PICK_DONE.lock() {
            Ok(mut slot) => *slot = Some(done),
            Err(_) => return false,
        }
        let present: unsafe extern "C" fn(Id, Id, Id, bool, Id) = imp();
        present(top, selector(c"presentViewController:animated:completion:"), picker, true, std::ptr::null_mut());
    }
    true
}
