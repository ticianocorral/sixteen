//! Standalone shelf preview: a scrollable grid of covers (or a multicart
//! list, see `sixteen_app::shelf`) with a details panel, mouse and
//! gamepad navigation only (no keyboard). On confirm it prints the chosen ROM
//! path to stdout and exits 0; on cancel it exits 1. The shelf itself lives
//! in `sixteen_app::shelf`, shared with the unified `sixteen` binary —
//! this binary is just a dev/test harness for it, reading `roms/` next to
//! wherever it's run from (same portable layout as `sixteen`, see
//! `sixteen_app::dirs`).

use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use sixteen_app::config::ShelfTheme;
use sixteen_app::dirs;
use sixteen_app::shelf::{self, Pick, ShelfOpts};
use sixteen_domain::{Catalog, NoIntroDat, Order};
use sixteen_platform::Platform;

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    // Mesma raiz do `sixteen` — segue a migração do rebrand antes de ler.
    dirs::migrate_renamed_root();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let order = match arg(&args, "--order") {
        Some("name") => Order::Name,
        _ => Order::Shelf,
    };
    // Headless smoke test: run N frames then exit 0 without picking anything;
    // with --shot, save the last frame (shelf through the tube) as a BMP.
    let max_frames: Option<u64> = arg(&args, "--frames").and_then(|s| s.parse().ok());
    let shot = arg(&args, "--shot").map(PathBuf::from);
    let preset_filter = arg(&args, "--filter").map(str::to_string);
    // Foco do controle para o screenshot: header:filter | panel:N | osk:texto.
    if let Some(spec) = arg(&args, "--debug-pad") {
        shelf::set_debug_pad(spec);
    }
    // Cartão da sugestão da noite: `--debug-night-shot --shot out.bmp --frames N`.
    let debug_night = args.iter().any(|a| a == "--debug-night-shot");
    if debug_night {
        shelf::set_debug_night();
    }
    let debug_history = args.iter().any(|a| a == "--debug-history-shot");
    // Álbum de prints: `--debug-album-shot --shot out.bmp [--notes-dir D]
    // [--album-view] [--album-filter] [--album-cursor N]`.
    let debug_album = args.iter().any(|a| a == "--debug-album-shot");
    // O móvel da estante: `--theme metal|hifi|memphis|arcade`.
    let theme = match arg(&args, "--theme") {
        Some("metal") => ShelfTheme::Metal,
        Some("hifi") => ShelfTheme::HiFi,
        Some("memphis") => ShelfTheme::Memphis,
        Some("arcade") => ShelfTheme::Arcade,
        _ => ShelfTheme::Wood,
    };

    let dat = NoIntroDat::load(&dirs::nointro_dat_path()).ok();
    let catalog = Catalog::open(&dirs::roms_dir(), &dirs::library_path(), dat.as_ref())
        .with_context(|| "opening the catalog")?;

    let mut plat = Platform::new().map_err(|e| anyhow!(e.to_string()))?;
    let mut cab = plat
        .create_cabinet("SixteeN", 1280, 800, false)
        .map_err(|e| anyhow!(e.to_string()))?;
    // A marca na TV, como no app.
    sixteen_app::console_art::load_brand_images(&mut cab);

    // Headless self-check: the "Histórico" screen, dev/testing only.
    if let (true, Some(path)) = (debug_history, &shot) {
        shelf::capture_history_preview(&mut cab, &catalog, path)?;
        log::info!("wrote {} (history preview)", path.display());
        return Ok(());
    }

    if let (true, Some(path)) = (debug_album, &shot) {
        let notes = arg(&args, "--notes-dir")
            .map(PathBuf::from)
            .unwrap_or_else(dirs::notes_dir);
        let cursor = arg(&args, "--album-cursor")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        sixteen_app::album::capture_album_preview(
            &mut cab,
            &notes,
            path,
            args.iter().any(|a| a == "--album-view"),
            args.iter().any(|a| a == "--album-filter"),
            cursor,
        )?;
        log::info!("wrote {} (album preview)", path.display());
        return Ok(());
    }

    // Na captura, o mouse de quem está na máquina não entra na cena.
    if shot.is_some() {
        plat.debug_set_pointer(Some((-1, -1)));
    }
    let opts = ShelfOpts {
        order,
        max_frames,
        shot,
        fade_in: None,
        preset_filter,
        theme,
        night_pick: debug_night,
    };
    match shelf::run(&mut plat, &mut cab, &catalog, &opts)? {
        Pick::Play { rom, .. } => {
            println!("{}", rom.display());
            Ok(())
        }
        // The `--frames` smoke test ends here too; that's a clean exit, not a cancel.
        Pick::Quit if max_frames.is_some() => Ok(()),
        Pick::Quit => std::process::exit(1),
        // This standalone tool has no idle/root screen to fall back to —
        // Esc backing out is the same cancel as closing the window.
        Pick::Back => std::process::exit(1),
        Pick::Settings => {
            eprintln!("settings screen isn't wired up in `selector` — use `sixteen`");
            std::process::exit(1);
        }
        Pick::History => {
            eprintln!(
                "historico's live loop isn't wired up in `selector` — use `sixteen`, or \
                 --debug-history-shot --shot for a headless preview"
            );
            std::process::exit(1);
        }
        Pick::Album => {
            eprintln!(
                "the album isn't wired up in `selector` — use `sixteen`, or --debug-album-shot"
            );
            std::process::exit(1);
        }
        Pick::Refresh => {
            eprintln!("the refresh button isn't wired up in `selector` — use `sixteen`");
            std::process::exit(1);
        }
    }
}

fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}
