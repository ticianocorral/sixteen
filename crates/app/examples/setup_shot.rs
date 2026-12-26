//! Headless shot of the first-run setup screen (missing core + missing
//! DAT) — dev/preview only: `cargo run --example setup_shot -- out.bmp`.
//! Used by the printed manuals (packaging/manual-console and docs/pdf).

use sixteen_app::idle;

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/setup.bmp".into());
    let plat = sixteen_platform::Platform::new().map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let mut cab = plat
        .create_cabinet("SixteeN", 1280, 800, false)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    sixteen_app::console_art::load_brand_images(&mut cab);
    cab.set_nameplate(concat!(
        "SixteeN v",
        env!("CARGO_PKG_VERSION"),
        "\nsnes9x 1.63 fae2fea"
    ));
    cab.set_nameplate_updates(false, false);
    idle::capture_preview(
        &mut cab,
        idle::RESTING_STATIC,
        false,
        false,
        std::path::Path::new(&path),
    )?;
    println!("wrote {path}");
    Ok(())
}
