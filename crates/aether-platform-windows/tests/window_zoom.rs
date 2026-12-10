//! 用 std-only Win32 替身执行真实 helper，支持在非 Windows 主机回归绿灯行为。
use std::{fs, process::Command};

const NATIVE_SOURCE: &str = include_str!("../src/window_drag.rs");
const UI_SOURCE: &str = include_str!("../../aether-gpui/src/views/tabs/window_controls.rs");

#[test]
fn native_toggle_round_trips_and_validates_the_hwnd() {
    let start = NATIVE_SOURCE
        .find("pub unsafe fn toggle_maximize(")
        .expect("Windows green button needs a native maximize/restore toggle");
    let source = &NATIVE_SOURCE[start..];
    let end = source.find("\n}").expect("toggle helper must be complete") + 2;
    let root = std::env::temp_dir().join(format!("aether-window-zoom-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let fixture = root.join("fixture.rs");
    let binary = root.join(if cfg!(windows) {
        "fixture.exe"
    } else {
        "fixture"
    });
    fs::write(
        &fixture,
        format!("{MOCK_WIN32}\n{}\n{ASSERTIONS}", &source[..end]),
    )
    .unwrap();

    let compilation = Command::new("rustc")
        .args(["--edition", "2024", "--deny", "warnings"])
        .arg(&fixture)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compilation.status.success(),
        "actual native helper failed to compile against Win32 signatures: {}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    let result = Command::new(&binary).output().unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(
        result.status.success(),
        "native toggle contract failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn green_button_uses_native_handle_and_reports_errors() {
    let start = UI_SOURCE.find("WindowButton::Maximize =>").unwrap();
    let action = &UI_SOURCE[start..];
    assert!(
        action.contains("crate::views::native_handle::view(window)"),
        "green button must obtain the clicked window's HWND"
    );
    assert!(action.contains("native::toggle_maximize(handle)"));
    assert!(action.contains("Err(error)"));
    assert!(action.contains("this.error = Some(crate::i18n::display_error(error))"));
    assert!(action.contains("cx.notify()"));
    assert!(!action.contains("window.zoom_window()"));
}

const MOCK_WIN32: &str = r#"
#![allow(non_snake_case)]
use std::{cell::{Cell, RefCell}, ffi::c_void};

type Result<T> = std::result::Result<T, &'static str>;
struct AppError;
enum AppErrorKind { InvalidPath }
impl AppError {
    fn new(_: AppErrorKind, message: &'static str) -> &'static str { message }
}

const SW_MAXIMIZE: i32 = 3;
const SW_RESTORE: i32 = 9;
const VALID: *mut c_void = 1usize as *mut c_void;
thread_local! {
    static MAXIMIZED: Cell<bool> = const { Cell::new(false) };
    static COMMANDS: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}
unsafe fn IsWindow(view: *mut c_void) -> i32 { i32::from(view == VALID) }
unsafe fn IsZoomed(view: *mut c_void) -> i32 {
    assert_eq!(view, VALID);
    MAXIMIZED.with(|state| i32::from(state.get()))
}
unsafe fn ShowWindow(view: *mut c_void, command: i32) -> i32 {
    assert_eq!(view, VALID);
    COMMANDS.with(|commands| commands.borrow_mut().push(command));
    MAXIMIZED.with(|state| state.set(match command {
        SW_MAXIMIZE => true,
        SW_RESTORE => false,
        _ => panic!("unexpected show command: {command}"),
    }));
    // 返回值为旧可见态；0 仍是成功的合法情况。
    0
}
"#;

const ASSERTIONS: &str = r#"
fn main() {
    unsafe { toggle_maximize(VALID) }.expect("normal window must maximize");
    assert!(MAXIMIZED.with(Cell::get));
    unsafe { toggle_maximize(VALID) }.expect("maximized window must restore");
    assert!(!MAXIMIZED.with(Cell::get));

    // 系统或标题栏先改变窗口状态，下一次点击仍以原生实时状态为准。
    MAXIMIZED.with(|state| state.set(true));
    unsafe { toggle_maximize(VALID) }.expect("external maximize must restore");
    assert!(!MAXIMIZED.with(Cell::get));
    COMMANDS.with(|commands| assert_eq!(*commands.borrow(), [SW_MAXIMIZE, SW_RESTORE, SW_RESTORE]));

    assert!(unsafe { toggle_maximize(std::ptr::null_mut()) }.is_err());
    assert!(unsafe { toggle_maximize(2usize as *mut c_void) }.is_err());
    COMMANDS.with(|commands| assert_eq!(commands.borrow().len(), 3));
}
"#;
