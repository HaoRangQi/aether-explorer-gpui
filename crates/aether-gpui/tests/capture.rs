#![cfg(all(feature = "visual-test", target_os = "macos"))]

use std::{fs, process::Command};

#[test]
#[ignore = "requires an active, independent built-in macOS display"]
fn direct_grid_capture_paints_the_thumbnails_in_a_hidden_window() {
    let root = tempfile::tempdir().unwrap();
    let files = root.path().join("photos");
    fs::create_dir(&files).unwrap();
    let fixtures = [
        ("grid-blue-landscape.png", [32, 132, 196]),
        ("grid-coral-portrait.png", [224, 112, 72]),
        ("grid-green-square.png", [72, 160, 116]),
    ];
    for (name, _) in fixtures {
        fs::copy(format!("src/ui_test/fixtures/{name}"), files.join(name)).unwrap();
    }
    // 大图首次生成缩略图可能晚于动画结束，不能把暂时的文件图标当成最终结果。
    let large = [
        ("photo-gold.png", [227u8, 167, 23]),
        ("photo-indigo.png", [104, 44, 179]),
        ("photo-plum.png", [193, 42, 128]),
    ];
    for (name, color) in large {
        image::RgbImage::from_pixel(1440, 960, image::Rgb(color))
            .save(files.join(name))
            .unwrap();
    }
    let capture = root.path().join("grid.png");
    let output = Command::new(env!("CARGO_BIN_EXE_aether-gpui"))
        .env("GPUI_HEADLESS", "1")
        .env("AETHER_UI_DISPLAY", "builtin")
        .env("AETHER_UI_WINDOW_MODE", "direct-dispatch")
        .env("AETHER_GPUI_DATA_DIR", root.path().join("profile"))
        .env("AETHER_FINDER_INBOX", root.path().join("inbox"))
        .arg("--open")
        .arg(files)
        .args(["--capture-mode", "grid", "--capture"])
        .arg(&capture)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && capture.is_file(), "{log}");
    let image = image::open(capture).unwrap().to_rgb8();
    for (name, color) in fixtures.into_iter().chain(large) {
        let count = image
            .pixels()
            .filter(|p| p.0.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 12))
            .take(1001)
            .count();
        assert!(count > 1000, "Missing thumbnail {name}: {count} pixels");
    }
    assert!(log.contains("show=false"), "{log}");
}
