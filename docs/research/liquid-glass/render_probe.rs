//! 独立光学验证图，不是产品截图。输出 PPM，方便不引入第三方依赖。
#[allow(dead_code)]
#[path = "optics_reference.rs"]
mod optics;

use optics::{Cover, Grade, Image, Optics, Vec2, render};
use std::{fs, time::Instant};

fn fixture(muted: bool) -> Image {
    let (width, height) = (320, 220);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let check = (x / 24 + y / 24) % 2 == 0;
            let mut c = if check {
                [48.0, 104.0, 183.0]
            } else {
                [235.0, 181.0, 91.0]
            };
            if (x + y * 2) % 71 < 3 || x % 24 == 0 || y % 24 == 0 {
                c = [25.0, 33.0, 45.0];
            }
            if muted {
                for ch in &mut c {
                    *ch = 245.0 * 0.82 + *ch * 0.18;
                }
            }
            rgba.extend(c.map(|v| v as u8));
            rgba.push(255);
        }
    }
    Image {
        width,
        height,
        rgba,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args().nth(1).ok_or("Expected output PPM path")?;
    let (panel_w, panel_h, cols, rows) = (320, 220, 4, 2);
    let (width, height) = (panel_w * cols, panel_h * rows);
    let mut rgb = vec![0_u8; width * height * 3];
    for row in 0..rows {
        let source = fixture(row == 1);
        for col in 0..cols {
            let mut panel = source.rgba.clone();
            if col > 0 {
                let range = [0.0, 0.0, 0.6, 1.0][col];
                let o = Optics::new(280.0, 160.0, 18.0, range, 0.03)?;
                let grade = if row == 0 {
                    Grade::identity()
                } else {
                    Grade {
                        tint: [0.96, 0.96, 0.97],
                        alpha: 0.08 + 0.92 * 0.2,
                        saturation: 1.1,
                        brightness: 1.02,
                        rim_light: 0.18,
                    }
                };
                let start = Instant::now();
                let lens = render(
                    &source,
                    Cover::new(320.0, 220.0, 320.0, 220.0)?,
                    Vec2 { x: 20.0, y: 30.0 },
                    o,
                    1.0,
                    grade,
                )?;
                println!(
                    "row={row} range={range:.1} center_offset={:.6} kernel_ms={:.3}",
                    o.offset(140.0, 80.0).len(),
                    start.elapsed().as_secs_f64() * 1000.0
                );
                for y in 0..lens.height {
                    for x in 0..lens.width {
                        let src = (y * lens.width + x) * 4;
                        let dst = ((y + 30) * panel_w + x + 20) * 4;
                        let alpha = lens.rgba[src + 3] as f64 / 255.0;
                        for ch in 0..3 {
                            panel[dst + ch] = (lens.rgba[src + ch] as f64 * alpha
                                + panel[dst + ch] as f64 * (1.0 - alpha))
                                .round() as u8;
                        }
                    }
                }
            }
            for y in 0..panel_h {
                for x in 0..panel_w {
                    let src = (y * panel_w + x) * 4;
                    let dst = (((row * panel_h + y) * width) + col * panel_w + x) * 3;
                    rgb[dst..dst + 3].copy_from_slice(&panel[src..src + 3]);
                }
            }
        }
    }
    let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
    ppm.extend_from_slice(&rgb);
    fs::write(output, ppm)?;
    Ok(())
}
