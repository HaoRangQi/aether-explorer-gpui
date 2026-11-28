//! Run as a process, not a Rust test worker: AppKit requires the real main thread.
use aether_core::platform::TransferIntent;
use aether_platform_macos::{
    AppPaths,
    appearance::{WindowAppearance, WindowEffects, WindowMaterial, system_appearance},
    clipboard::FileClipboard,
    preview::{NativePreview, PreviewKind},
    thumbnails::ThumbnailService,
    updater::SparkleUpdater,
    volumes, workspace,
};
use objc2::{
    MainThreadMarker, msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
};
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};
use std::{
    io::Write,
    os::unix::ffi::OsStringExt,
    path::PathBuf,
    time::{Duration, Instant},
};

fn pdf() -> Vec<u8> {
    let stream = "BT /F1 14 Tf 30 100 Td (Aether native preview fixture) Tj ET\n";
    let objects=["<< /Type /Catalog /Pages 2 0 R >>".to_string(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),format!("<< /Length {} >>\nstream\n{stream}endstream",stream.len())];
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        write!(bytes, "{} 0 obj\n{}\nendobj\n", i + 1, object).unwrap();
    }
    let xref = bytes.len();
    write!(
        bytes,
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    )
    .unwrap();
    for offset in offsets.iter().skip(1) {
        writeln!(bytes, "{offset:010} 00000 n ").unwrap();
    }
    write!(
        bytes,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    )
    .unwrap();
    bytes
}
fn main() -> anyhow::Result<()> {
    let marker = MainThreadMarker::new().expect("example main thread");
    let _app = NSApplication::sharedApplication(marker);
    let temp = tempfile::tempdir()?;
    let paths = AppPaths::from_home(temp.path());
    paths.ensure()?;
    let a = temp.path().join("中文 'quote'.txt");
    std::fs::write(&a, b"clipboard fixture")?;
    let mut second = temp
        .path()
        .join(std::ffi::OsString::from_vec(b"file-\xff.txt".to_vec()));
    match std::fs::write(&second, b"byte-preserving fixture") {
        Ok(()) => {}
        Err(e) if e.raw_os_error() == Some(libc::EILSEQ) => {
            println!(
                "Filesystem rejects non-UTF8 filenames (EILSEQ); testing Unicode/space/quote paths on this volume"
            );
            second = temp.path().join("Unicode 😀 name.txt");
            std::fs::write(&second, b"Unicode fixture")?;
        }
        Err(e) => return Err(e.into()),
    }
    let board_name = format!("com.aether.explorer.gpui.test.{}", uuid::Uuid::new_v4());
    let mut clipboard = FileClipboard::named(&board_name);
    let snapshot = clipboard.write_files(&[a.clone(), second.clone()], TransferIntent::Cut)?;
    let read = clipboard.read_files()?.expect("file URLs");
    assert_eq!(read.paths, vec![a.clone(), second]);
    assert_eq!(read.intent, TransferIntent::Cut);
    clipboard.validate_snapshot(&snapshot)?;
    let mut external = FileClipboard::named(&board_name);
    assert_eq!(external.read_files()?.unwrap().intent, TransferIntent::Copy);
    external.write_text("replacement clipboard")?;
    assert!(clipboard.validate_snapshot(&snapshot).is_err());
    clipboard.consume_moved(&snapshot, &[a])?;
    assert_eq!(
        external.read_text()?.as_deref(),
        Some("replacement clipboard")
    );
    let document = temp.path().join("fixture.pdf");
    std::fs::write(&document, pdf())?;
    let pdf = NativePreview::load(&document, PreviewKind::Pdf)?;
    assert!(!pdf.view_ptr().is_null());
    drop(pdf);
    let quick = NativePreview::load(&document, PreviewKind::QuickLook)?;
    assert!(!quick.view_ptr().is_null());
    drop(quick);
    let applications = workspace::open_with_options(&document)?;
    let fonts = workspace::fonts()?;
    let mounts = volumes::list()?;
    assert!(!fonts.is_empty());
    assert!(mounts.iter().any(|v| v.is_root));
    assert!(!SparkleUpdater::from_bundle()?.is_configured());
    let system = system_appearance()?;
    let class = AnyClass::get(c"NSWindow").expect("AppKit NSWindow");
    let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
    let frame = NSRect::new(NSPoint::new(0., 0.), NSSize::new(400., 300.));
    let window: Retained<AnyObject> = unsafe {
        msg_send![allocated, initWithContentRect:frame, styleMask:15usize, backing:2usize, defer:false]
    };
    unsafe {
        let _: () = msg_send![&*window, setReleasedWhenClosed:false];
    }
    let view: Retained<AnyObject> = unsafe { msg_send![&*window, contentView] };
    let mut effects =
        unsafe { WindowEffects::from_view(Retained::as_ptr(&view).cast_mut().cast())? };
    let blur = effects.apply(WindowMaterial::Blur, WindowAppearance::Light)?;
    assert_eq!(blur.applied, !system.reduce_transparency);
    let glass = effects.apply(WindowMaterial::LiquidGlass, WindowAppearance::Dark)?;
    assert_eq!(
        glass.applied,
        glass.supported && !system.reduce_transparency
    );
    assert!(
        !effects
            .apply(WindowMaterial::Solid, WindowAppearance::System)?
            .applied
    );
    drop(effects);
    unsafe {
        let _: () = msg_send![&*window, close];
    }

    let images = ThumbnailService::new(paths.cache.join("thumbnails"))?;
    let image_path = temp.path().join("中文 'wallpaper'.png");
    image::RgbaImage::from_fn(600, 400, |x, y| {
        image::Rgba([(x % 256) as u8, (y % 256) as u8, 90, 255])
    })
    .save(&image_path)?;
    let document_path = document.clone();
    let evidence = std::env::var_os("AETHER_NATIVE_EVIDENCE_DIR").map(PathBuf::from);
    let worker = std::thread::spawn(move || -> anyhow::Result<()> {
        let image = images.thumbnail(&image_path, 128)?;
        assert!(image.width <= 128 && image.height <= 128);
        assert_eq!(image.path, images.thumbnail(&image_path, 128)?.path);
        let pdf = images.thumbnail(&document_path, 128)?;
        let icon = images.thumbnail(
            std::path::Path::new("/System/Applications/TextEdit.app"),
            128,
        )?;
        let wallpaper = images.wallpaper(image_path.to_str().unwrap(), 12)?;
        assert_eq!((wallpaper.width, wallpaper.height), (600, 400));
        for preview in [&image, &pdf, &icon, &wallpaper] {
            let loaded = image::open(&preview.path)?;
            assert_eq!(
                (loaded.width(), loaded.height()),
                (preview.width, preview.height)
            );
        }
        if let Some(output) = evidence {
            std::fs::create_dir_all(&output)?;
            for (name, preview) in [
                ("image.png", &image),
                ("pdf.png", &pdf),
                ("application.png", &icon),
                ("wallpaper-blur.png", &wallpaper),
            ] {
                std::fs::copy(&preview.path, output.join(name))?;
            }
        }
        println!(
            "Quick Look smoke passed: image {}×{}, PDF {}×{}, application icon {}×{}, blurred wallpaper {}×{}, repeat cache hit",
            image.width,
            image.height,
            pdf.width,
            pdf.height,
            icon.width,
            icon.height,
            wallpaper.width,
            wallpaper.height
        );
        Ok(())
    });
    let started = Instant::now();
    while !worker.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(65),
            "native image smoke timed out"
        );
        NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.01));
    }
    worker.join().expect("image worker")?;
    println!(
        "Native surfaces passed: blur applied={}, Liquid Glass supported={} applied={}, system dark={}, reduce transparency={}, reduce motion={}",
        blur.applied,
        glass.supported,
        glass.applied,
        system.dark,
        system.reduce_transparency,
        system.reduce_motion
    );
    println!(
        "Native smoke passed: byte-exact file URLs, isolated Cut/Copy lifecycle, PDFView/QLPreviewView create-drop, {} font families, {} Open With handlers, {} volumes, updater NotConfigured",
        fonts.len(),
        applications.len(),
        mounts.len()
    );
    Ok(())
}
