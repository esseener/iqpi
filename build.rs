//! [INPUT]: 小丑徽章与金箔原图、brand-frame 的居中去背定位及 Windows 图标。
//! [OUTPUT]: 编译透明头像和金箔纹理。Windows 程序嵌入多尺寸圆角图标。
//! [POS]: 在构建期缩小原图。头像按线性光预乘透明度，金箔保留原图色阶。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::{env, fs, path::PathBuf};

#[path = "script/brand-frame.rs"]
mod brand_frame;

fn main() {
    println!("cargo:rerun-if-changed=assets/iqpi.png");
    println!("cargo:rerun-if-changed=script/brand-frame.rs");
    println!("cargo:rerun-if-changed=assets/gold-leaf.png");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let logo = brand_frame::centered(image::open("assets/iqpi.png").expect("读取助理标志"));
    // 通过连通域识别外围与大块镂空深灰底面，缩放前生成线性光预乘透明度。
    let alpha = brand_frame::cutout_alpha(&logo);
    let width = logo.width() as usize;
    let ink = image::RgbaImage::from_fn(logo.width(), logo.height(), |x, y| {
        let [r, g, b] = logo.get_pixel(x, y).0.map(|v| ((v + 127) / 255) as u8);
        let a = alpha[y as usize * width + x as usize];
        let premul = |v: u8| ((u16::from(v) * u16::from(a) + 127) / 255) as u8;
        image::Rgba([premul(b), premul(g), premul(r), a])
    });
    let avatar = image::imageops::resize(&ink, 128, 128, image::imageops::FilterType::Lanczos3);
    fs::write(out.join("iqpi-avatar.bgra"), avatar.as_raw()).expect("写入头像资源");

    // 大尺度明暗用重采样保留。混合原位置的细纹，避免缩到按钮大小后出现孤立噪点。
    let gold = image::open("assets/gold-leaf.png").expect("读取金箔原图");
    let mut foil = gold
        .resize_exact(256, 256, image::imageops::FilterType::CatmullRom)
        .into_rgb8();
    let grain = gold
        .resize_exact(256, 256, image::imageops::FilterType::Nearest)
        .into_rgb8();
    for (base, detail) in foil.as_mut().iter_mut().zip(grain.as_raw()) {
        *base = (u16::from(*base) * 3 + u16::from(*detail) * 2).div_ceil(5) as u8;
    }
    fs::write(out.join("gold-leaf.rgb"), foil.as_raw()).expect("写入金箔资源");

    println!("cargo:rerun-if-changed=resources/windows/pi-gpui.ico");
    #[cfg(target_os = "windows")]
    {
        let mut resource = winresource::WindowsResource::new();
        // Resource id 1 by default, which is the one gpui asks for.
        resource.set_icon("resources/windows/pi-gpui.ico");
        resource.set("ProductName", "iqpi");
        resource.set("FileDescription", "iqpi");
        if let Err(error) = resource.compile() {
            panic!("could not put the icon into the .exe: {error}");
        }
    }
}
