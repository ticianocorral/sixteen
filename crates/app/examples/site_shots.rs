//! As capturas do site com um jogo "rodando": o gabinete real, o filtro
//! NTSC real e um quadro em pixel art nosso (nenhuma imagem de jogo
//! comercial). Escreve `hero.bmp`, `dracula.bmp` e `look-*.bmp`.
//!
//! Uso: `cargo run -p sixteen-app --example site_shots -- <biblioteca> <saída>`,
//! onde `<biblioteca>` é a pasta gerada por `scripts/gen_site_art.py`.
//! Ver `scripts/site-shots.sh`, que gera todos os assets do site.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use sixteen_ntsc::NtscFilter;
use sixteen_platform::{Cabinet, FrameRef, PanelButton, PixelFormat, Platform, ScreenLook};

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).map(PathBuf::from);
    let (lib, out) = args
        .next()
        .zip(args.next())
        .context("uso: site_shots <biblioteca> <saída>")?;
    std::fs::create_dir_all(&out)?;

    let plat = Platform::new().map_err(|e| anyhow!(e.to_string()))?;
    let shot = |name: &str, game: &str, frame: &str, look: ScreenLook, secs: u64| -> Result<()> {
        let mut cab = plat
            .create_cabinet("SixteeN", 1280, 800, false)
            .map_err(|e| anyhow!(e.to_string()))?;
        set_game_panel(&mut cab, &lib, game)?;
        cab.set_screen_look(look);
        cab.set_powered(true);
        cab.set_session_time(Duration::from_secs(secs));
        capture(
            &mut cab,
            &lib,
            frame,
            look,
            &out.join(format!("{name}.bmp")),
        )
    };

    shot("hero", "Comet Courier", "game", ScreenLook::Rf, 83)?;
    shot("dracula", "Moonlit Manor", "title", ScreenLook::Rf, 24)?;
    for (name, look) in [
        ("look-rf", ScreenLook::Rf),
        ("look-composite", ScreenLook::Composite),
        ("look-svideo", ScreenLook::SVideo),
        ("look-pvm", ScreenLook::Pvm),
        ("look-trinitron", ScreenLook::Trinitron),
        ("look-lcd", ScreenLook::Lcd),
        ("look-mono", ScreenLook::Mono),
    ] {
        shot(name, "Comet Courier", "game", look, 83)?;
    }
    Ok(())
}

fn load_rgba(path: &Path) -> Result<image::RgbaImage> {
    Ok(image::open(path)
        .with_context(|| path.display().to_string())?
        .to_rgba8())
}

fn set_game_panel(cab: &mut Cabinet, lib: &Path, game: &str) -> Result<()> {
    let art = |kind: &str| load_rgba(&lib.join(format!("assets/{kind}/{game}.png")));
    let (logo, cart) = (art("logo")?, art("cartridge")?);
    // As mesmas imagens de marca que o app embute no console.
    let brand = |name: &str| load_rgba(&Path::new(env!("CARGO_MANIFEST_DIR")).join(name));
    let logo_brand = brand("assets/console_logo.png")?;
    let tag = brand("assets/console_tag.png")?;
    cab.set_console_logo(Some((
        logo_brand.width(),
        logo_brand.height(),
        logo_brand.as_raw(),
    )));
    cab.set_slot_tag(Some((tag.width(), tag.height(), tag.as_raw())));
    cab.set_panel(
        Some((logo.width(), logo.height(), logo.as_raw())),
        Some((cart.width(), cart.height(), cart.as_raw())),
        game,
        &[
            (PanelButton::Notebook, "Notes".to_string()),
            (PanelButton::PrintScreen, "Screenshot".to_string()),
            (PanelButton::SaveState, "Save".to_string()),
            (PanelButton::LoadState, "Load".to_string()),
        ],
    );
    cab.set_nameplate("SixteeN v3.0.0\nsnes9x 1.61");
    cab.set_close_button(false);
    Ok(())
}

/// O quadro PNG vira RGB565, passa pelo filtro NTSC do visual e vai para o
/// tubo — o mesmo caminho do jogo.
fn capture(cab: &mut Cabinet, lib: &Path, frame: &str, look: ScreenLook, out: &Path) -> Result<()> {
    let img = load_rgba(&lib.join(format!("frames/{frame}.png")))?;
    let src: Vec<u8> = img
        .pixels()
        .flat_map(|p| {
            let [r, g, b, _] = p.0.map(u16::from);
            (((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)).to_le_bytes()
        })
        .collect();
    let mut ntsc = NtscFilter::new(sixteen_app::look_preset(look));
    let (px, width, height) =
        ntsc.process(&src, img.width(), img.height(), img.width() as usize * 2);
    let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
    let frame = FrameRef {
        width,
        height,
        pitch: width as usize * 2,
        format: PixelFormat::Rgb565,
        pixels: &bytes,
    };
    cab.capture_bmp(&frame, 4.0 / 3.0, out)
        .map_err(|e| anyhow!(e.to_string()))
}
