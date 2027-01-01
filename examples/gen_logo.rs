use std::fs;
use std::path::Path;

fn point_in_tri(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> bool {
    let d1 = (px - bx) * (ay - by) - (ax - bx) * (py - by);
    let d2 = (px - cx) * (by - cy) - (bx - cx) * (py - cy);
    let d3 = (px - ax) * (cy - ay) - (cx - ax) * (py - ay);
    let has_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
    let has_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);
    !(has_neg && has_pos)
}

fn dist_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let c1 = wx * vx + wy * vy;
    if c1 <= 0.0 {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let c2 = vx * vx + vy * vy;
    if c2 <= c1 {
        return ((px - bx).powi(2) + (py - by).powi(2)).sqrt();
    }
    let b = c1 / c2;
    let pbx = ax + b * vx;
    let pby = ay + b * vy;
    ((px - pbx).powi(2) + (py - pby).powi(2)).sqrt()
}

fn sample_logo(u: f32, v: f32) -> [u8; 4] {
    // Normalized coordinates in [0, 1]
    // Apex-inspired sharp A-chevron emblem with inner cutout & crisp border
    let top = (0.50, 0.08);
    let bl_out = (0.10, 0.88);
    let br_out = (0.90, 0.88);
    let notch_bot = (0.50, 0.67);

    // Inner A-cutout triangle
    let in_top = (0.50, 0.34);
    let in_bl = (0.33, 0.69);
    let in_br = (0.67, 0.69);

    let in_left_wing = point_in_tri(u, v, top.0, top.1, bl_out.0, bl_out.1, notch_bot.0, notch_bot.1);
    let in_right_wing = point_in_tri(u, v, top.0, top.1, notch_bot.0, notch_bot.1, br_out.0, br_out.1);
    let in_hole = point_in_tri(u, v, in_top.0, in_top.1, in_bl.0, in_bl.1, in_br.0, in_br.1);

    let inside = (in_left_wing || in_right_wing) && !in_hole;

    // Distance to outer & inner borders
    let edges = [
        (top, bl_out),
        (bl_out, notch_bot),
        (notch_bot, br_out),
        (br_out, top),
        (in_top, in_bl),
        (in_bl, in_br),
        (in_br, in_top),
    ];
    let mut min_d = 10.0f32;
    for (a, b) in edges {
        let d = dist_seg(u, v, a.0, a.1, b.0, b.1);
        if d < min_d {
            min_d = d;
        }
    }

    let border_w = 0.024;
    if inside {
        if min_d < border_w {
            // Crisp bright pink-white border
            let t = 1.0 - (min_d / border_w);
            let r = (255.0) as u8;
            let g = (110.0 + 115.0 * t) as u8;
            let b = (195.0 + 55.0 * t) as u8;
            [r, g, b, 255]
        } else if u < 0.50 {
            // Left wing: vibrant pink -> magenta gradient
            let grad = ((v - 0.08) / 0.80).clamp(0.0, 1.0);
            let r = (255.0 - 45.0 * grad) as u8;
            let g = (75.0 - 35.0 * grad) as u8;
            let b = (165.0 + 20.0 * grad) as u8;
            [r, g, b, 255]
        } else {
            // Right wing: dark purple -> deep violet gradient
            let grad = ((v - 0.08) / 0.80).clamp(0.0, 1.0);
            let r = (125.0 - 55.0 * grad) as u8;
            let g = (25.0 - 15.0 * grad) as u8;
            let b = (185.0 - 65.0 * grad) as u8;
            [r, g, b, 255]
        }
    } else if min_d < border_w * 0.85 {
        // Outer glow/anti-aliased border edge
        let alpha = ((1.0 - min_d / (border_w * 0.85)) * 220.0).clamp(0.0, 255.0) as u8;
        [255, 130, 210, alpha]
    } else {
        [0, 0, 0, 0]
    }
}

fn main() {
    let size = 512u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            // 2x2 supersampling for crisp anti-aliasing
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            let mut a = 0u32;
            for sy in 0..2 {
                for sx in 0..2 {
                    let u = (x as f32 + 0.25 + 0.5 * sx as f32) / size as f32;
                    let v = (y as f32 + 0.25 + 0.5 * sy as f32) / size as f32;
                    let p = sample_logo(u, v);
                    r += p[0] as u32;
                    g += p[1] as u32;
                    b += p[2] as u32;
                    a += p[3] as u32;
                }
            }
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = (r / 4) as u8;
            rgba[idx + 1] = (g / 4) as u8;
            rgba[idx + 2] = (b / 4) as u8;
            rgba[idx + 3] = (a / 4) as u8;
        }
    }

    let assets_dir = Path::new("assets");
    fs::create_dir_all(assets_dir).unwrap();

    let img = image::RgbaImage::from_raw(size, size, rgba).unwrap();
    img.save(assets_dir.join("logo.png")).unwrap();

    let ico = image::imageops::resize(&img, 256, 256, image::imageops::FilterType::Lanczos3);
    ico.save(assets_dir.join("logo.ico")).unwrap();

    // Raw RGBA icons for Macroquad/Miniquad taskbar & window icon
    let i16 = image::imageops::resize(&img, 16, 16, image::imageops::FilterType::Lanczos3);
    fs::write(assets_dir.join("icon16.rgba"), i16.into_raw()).unwrap();
    let i32 = image::imageops::resize(&img, 32, 32, image::imageops::FilterType::Lanczos3);
    fs::write(assets_dir.join("icon32.rgba"), i32.into_raw()).unwrap();
    let i64 = image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Lanczos3);
    fs::write(assets_dir.join("icon64.rgba"), i64.into_raw()).unwrap();

    // Subtle pink-purple galaxy sky background (keeps targets high-contrast)
    let gw = 640u32;
    let gh = 360u32;
    let mut gbuf = vec![0u8; (gw * gh * 4) as usize];
    for y in 0..gh {
        for x in 0..gw {
            let u = x as f32 / gw as f32;
            let v = y as f32 / gh as f32;
            let neb = ((u * 4.5).sin() * (v * 3.8).cos() * 0.5 + 0.5).powf(1.6);
            let r = (24.0 + 58.0 * neb + 22.0 * (1.0 - v)) as u8;
            let g = (14.0 + 16.0 * neb) as u8;
            let b = (38.0 + 62.0 * neb + 18.0 * v) as u8;
            let idx = ((y * gw + x) * 4) as usize;
            gbuf[idx] = r;
            gbuf[idx + 1] = g;
            gbuf[idx + 2] = b;
            gbuf[idx + 3] = 255;
        }
    }
    // Soft stars
    let mut seed = 1337u32;
    for _ in 0..160 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sx = (seed % gw) as usize;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sy = (seed % gh) as usize;
        let idx = (sy * gw as usize + sx) * 4;
        gbuf[idx] = 255;
        gbuf[idx + 1] = 210;
        gbuf[idx + 2] = 245;
    }
    let gimg = image::RgbaImage::from_raw(gw, gh, gbuf).unwrap();
    gimg.save(assets_dir.join("galaxy_bg.png")).unwrap();

    println!("Saved logo, taskbar icons, and galaxy_bg.png");
}
