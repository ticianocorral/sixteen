//! As cenas da regressão visual. Cada uma abre um `Cabinet` novo (estado
//! zerado, independente da ordem e dos filtros) e escreve um BMP pelo
//! caminho headless real. Tudo é sintético: nenhuma arte de ROM, nenhum
//! arquivo do usuário.
//!
//! Para adicionar uma cena: escreva a função de render, registre em
//! [`all`] e gere o golden com `SIXTEEN_UPDATE_GOLDENS=1`.

use std::path::Path;
use std::time::Duration;

use anyhow::anyhow;
use sixteen_app::config::ShelfTheme;
use sixteen_app::shelf::{self, ShelfOpts};
use sixteen_domain::{Catalog, Order};
use sixteen_platform::{Cabinet, FrameRef, PanelButton, PixelFormat, Screen};

use crate::compare::Tolerance;
use crate::{Ctx, Scene};

const W: u32 = 1280;
const H: u32 = 800;

/// Fixa tudo que poderia variar entre máquinas, ANTES do `Platform::new`
/// (as variáveis de ambiente vencem os hints que o app define).
pub fn pin_environment(home: &Path) {
    let set = |k: &str, v: &str| std::env::set_var(k, v);
    set("SDL_VIDEO_DRIVER", "offscreen");
    set("SDL_RENDER_DRIVER", "software");
    set("SDL_AUDIO_DRIVER", "dummy");
    set("SDL_CPU_FEATURE_MASK", "-all");
    set("SIXTEEN_LANG", "pt");
    set("HOME", home.to_str().expect("HOME temporário em UTF-8"));
    set(
        "XDG_DATA_HOME",
        home.join(".local/share").to_str().expect("UTF-8"),
    );
    set(
        "XDG_CONFIG_HOME",
        home.join(".config").to_str().expect("UTF-8"),
    );
    set("TZ", "UTC");
    std::env::remove_var("SIXTEEN_PERF");
}

pub fn all() -> Vec<Scene> {
    let d = Tolerance::default();
    vec![
        // cabinet/mod.rs — caminho 2D (frame_2d/frame_shelf + cache do mesh).
        Scene {
            name: "cabinet_smoke_composite",
            tolerance: d,
            render: smoke_composite,
        },
        // cabinet/mod.rs — gameplay: frame do core no tubo, painel, queixo.
        Scene {
            name: "cabinet_game_tv_on",
            tolerance: d,
            render: game_tv_on,
        },
        Scene {
            name: "cabinet_game_tv_off",
            tolerance: d,
            render: game_tv_off,
        },
        // cabinet/mod.rs — tubo em estática (ruído com semente fixa).
        Scene {
            name: "cabinet_static_idle",
            tolerance: d,
            render: static_idle,
        },
        Scene {
            name: "cabinet_cart_insert",
            tolerance: d,
            render: cart_insert,
        },
        // cabinet/mod.rs — overlays: pausa e modal.
        Scene {
            name: "cabinet_pause",
            tolerance: d,
            render: pause,
        },
        Scene {
            name: "cabinet_modal",
            tolerance: d,
            render: modal,
        },
        // shelf.rs — a estante real com um catálogo sintético.
        Scene {
            name: "shelf_wood",
            tolerance: d,
            render: shelf_wood,
        },
        Scene {
            name: "shelf_metal",
            tolerance: d,
            render: shelf_metal,
        },
        Scene {
            name: "shelf_filtered",
            tolerance: d,
            render: shelf_filtered,
        },
        Scene {
            name: "shelf_history",
            tolerance: d,
            render: shelf_history,
        },
    ]
}

fn err(e: impl std::fmt::Display) -> anyhow::Error {
    anyhow!(e.to_string())
}

fn cabinet(ctx: &Ctx) -> anyhow::Result<Cabinet> {
    let mut cab = ctx
        .plat
        .create_cabinet("SixteeN", W, H, false)
        .map_err(err)?;
    // Placa fixa: a versão real mudaria o golden a cada release.
    cab.set_nameplate("SixteeN visual\nsnes9x test");
    Ok(cab)
}

// ---------------------------------------------------------------------
// Cabinet
// ---------------------------------------------------------------------

fn smoke_composite(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    let draw = |d: &mut Screen| {
        d.fill(0, 0, 640, 448, (200, 40, 40, 255));
        d.text(10, 90, 1, (220, 220, 220), "composite smoke");
    };
    // Duas vezes: o 1º frame constrói o mesh da CRT, o 2º reusa do cache.
    for _ in 0..2 {
        cab.frame_2d((10, 10, 11), draw);
        cab.frame_shelf((10, 10, 11), draw);
    }
    cab.capture_2d((10, 10, 11), draw, out).map_err(err)
}

/// Um "jogo" XRGB8888 chapado: céu em degradê, chão quadriculado e um
/// bloco com borda — bordas nítidas para o warp da CRT aparecer.
fn game_frame() -> Vec<u8> {
    let (w, h) = (512usize, 448usize);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (r, g, b) = if (200..260).contains(&x) && (180..240).contains(&y) {
                if !(204..256).contains(&x) || !(184..236).contains(&y) {
                    (20, 20, 20)
                } else {
                    (230, 180, 40)
                }
            } else if y < 300 {
                let t = y as f32 / 300.0;
                (
                    (30.0 + 40.0 * t) as u8,
                    (70.0 + 50.0 * t) as u8,
                    (120.0 + 30.0 * t) as u8,
                )
            } else if (x / 24 + y / 12) % 2 == 0 {
                (40, 90, 40)
            } else {
                (40, 70, 40)
            };
            let i = (y * w + x) * 4;
            px[i] = b;
            px[i + 1] = g;
            px[i + 2] = r;
            px[i + 3] = 255;
        }
    }
    px
}

fn capture_game(cab: &mut Cabinet, out: &Path) -> anyhow::Result<()> {
    let px = game_frame();
    let frame = FrameRef {
        width: 512,
        height: 448,
        pitch: 512 * 4,
        format: PixelFormat::Xrgb8888,
        pixels: &px,
    };
    cab.capture_bmp(&frame, 4.0 / 3.0, out).map_err(err)
}

fn with_game_panel(cab: &mut Cabinet) {
    let logo = logo_rgba();
    let label = label_rgba();
    cab.set_panel(
        Some((LOGO_W, LOGO_H, &logo)),
        Some((LABEL_W, LABEL_H, &label)),
        "Teste Visual (homebrew)",
        &[
            (PanelButton::Notebook, "Anotações".to_string()),
            (PanelButton::PrintScreen, "Printscreen".to_string()),
            (PanelButton::SaveState, "Salvar".to_string()),
            (PanelButton::LoadState, "Carregar".to_string()),
        ],
    );
}

fn game_tv_on(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    with_game_panel(&mut cab);
    cab.set_powered(true);
    cab.set_session_time(Duration::from_secs(1_493));
    capture_game(&mut cab, out)
}

/// Mais que os 26 frames do colapso da TV (`TV_COLLAPSE_FRAMES`).
const TV_COLLAPSE_PRESENTS: u32 = 40;

fn game_tv_off(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    with_game_panel(&mut cab);
    cab.set_powered(true);
    cab.set_session_time(Duration::from_secs(1_493));
    // A TV abre ligada; o clique dispara o colapso, que avança um passo
    // por frame apresentado. Passado o colapso, a captura mostra o vidro
    // morto onde estaria o jogo.
    cab.toggle_tv_power();
    for _ in 0..TV_COLLAPSE_PRESENTS {
        cab.present_static(sixteen_app::idle::RESTING_STATIC);
    }
    capture_game(&mut cab, out)
}

fn static_idle(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    // O painel idle real: estante de games, configurações.
    sixteen_app::idle::capture_preview(&mut cab, sixteen_app::idle::RESTING_STATIC, true, true, out)
}

fn cart_insert(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    with_game_panel(&mut cab);
    // Meio da animação de inserção do cartucho, sobre a estática.
    cab.set_cartridge_motion(Some((0.5, false)));
    cab.capture_static_bmp(sixteen_app::idle::RESTING_STATIC, out)
        .map_err(err)
}

fn pause(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    with_game_panel(&mut cab);
    cab.set_powered(true);
    cab.set_session_time(Duration::from_secs(3_723));
    cab.set_pause_note("Teste Visual (homebrew)", 3);
    cab.set_pause_text_page(
        0,
        false,
        Some("Anotação de teste:\nchefe do castelo\nusar o escudo."),
    );
    cab.capture_pause_bmp(out).map_err(err)
}

fn modal(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let mut cab = cabinet(ctx)?;
    let rows: Vec<(String, bool)> = [
        ("Vidas infinitas", true),
        ("Tempo congelado", false),
        ("Pulo alto", true),
        ("Todas as fases", false),
    ]
    .iter()
    .map(|(s, on)| (s.to_string(), *on))
    .collect();
    cab.set_modal("Cheats", &rows);
    cab.capture_modal_bmp(out).map_err(err)
}

// ---------------------------------------------------------------------
// Estante (shelf.rs)
// ---------------------------------------------------------------------

/// Um catálogo de ROMs sintéticas (só o cabeçalho interno preenchido —
/// conteúdo zero, nada copiável) numa pasta dentro do HOME temporário.
fn synthetic_catalog(ctx: &Ctx, tag: &str) -> anyhow::Result<Catalog> {
    let root = ctx.home.join(format!("shelf-{tag}"));
    let roms = root.join("roms");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&roms)?;
    let games = [
        "AVENTURA DO TOMATE",
        "CENOURA CRAVE",
        "SUPER ALFACE",
        "MILHO MALUCO",
        "BATATA RALLY",
        "PEPINO NINJA",
        "ABOBORA KART",
    ];
    for (i, title) in games.iter().enumerate() {
        let mut bytes = vec![0u8; 0x8000];
        let mut name = [b' '; 21];
        name[..title.len()].copy_from_slice(title.as_bytes());
        bytes[0x7FC0..0x7FC0 + 21].copy_from_slice(&name);
        bytes[0x100 + i] = i as u8 + 1; // sha1 único mesmo se o título repetir
        std::fs::write(roms.join(format!("{title}.sfc")), &bytes)?;
    }
    Catalog::open(&roms, &root.join("library.json"), None).map_err(err)
}

/// Frames da estante antes do shot: o bastante para a thread de arte
/// responder (sem arte local → cartucho genérico) e o layout assentar.
const SHELF_FRAMES: u64 = 90;

fn shot_shelf(
    ctx: &mut Ctx,
    out: &Path,
    theme: ShelfTheme,
    filter: Option<&str>,
) -> anyhow::Result<()> {
    let catalog = synthetic_catalog(ctx, &format!("{theme:?}-{}", filter.unwrap_or("all")))?;
    let mut cab = cabinet(ctx)?;
    let opts = ShelfOpts {
        order: Order::Name,
        max_frames: Some(SHELF_FRAMES),
        shot: Some(out.to_path_buf()),
        preset_filter: filter.map(str::to_string),
        theme,
        ..ShelfOpts::default()
    };
    shelf::run(&mut ctx.plat, &mut cab, &catalog, &opts)?;
    Ok(())
}

fn shelf_wood(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    shot_shelf(ctx, out, ShelfTheme::Wood, None)
}

fn shelf_metal(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    shot_shelf(ctx, out, ShelfTheme::Metal, None)
}

fn shelf_filtered(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    shot_shelf(ctx, out, ShelfTheme::Wood, Some("super"))
}

fn shelf_history(ctx: &mut Ctx, out: &Path) -> anyhow::Result<()> {
    let catalog = synthetic_catalog(ctx, "history")?;
    // O ranking lê o tempo de jogo do sidecar que o runner grava por jogo
    // (`saves/<nome do arquivo>/playtime.txt`).
    let saves = sixteen_app::dirs::saves_dir();
    for (stem, secs) in [
        ("SUPER ALFACE", 45_000u64),
        ("CENOURA CRAVE", 7_380),
        ("PEPINO NINJA", 600),
    ] {
        let dir = saves.join(stem);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("playtime.txt"), secs.to_string())?;
    }
    let mut cab = cabinet(ctx)?;
    shelf::capture_history_preview(&mut cab, &catalog, out)
}

// ---------------------------------------------------------------------
// Arte sintética do painel
// ---------------------------------------------------------------------

const LOGO_W: u32 = 240;
const LOGO_H: u32 = 60;
const LABEL_W: u32 = 100;
const LABEL_H: u32 = 150;

fn put(px: &mut [u8], w: u32, x: u32, y: u32, c: [u8; 4]) {
    let i = ((y * w + x) * 4) as usize;
    px[i..i + 4].copy_from_slice(&c);
}

/// Logo: faixas diagonais vermelho/verde sobre transparente, com uma
/// borda — reconhecível no diff, sem ser arte de ninguém.
fn logo_rgba() -> Vec<u8> {
    let mut px = vec![0u8; (LOGO_W * LOGO_H * 4) as usize];
    for y in 4..LOGO_H - 4 {
        for x in 4..LOGO_W - 4 {
            let border = !(8..LOGO_W - 8).contains(&x) || !(8..LOGO_H - 8).contains(&y);
            let c = if border {
                [240, 240, 240, 255]
            } else if ((x + y) / 10) % 2 == 0 {
                [200, 40, 40, 255]
            } else {
                [60, 140, 60, 255]
            };
            put(&mut px, LOGO_W, x, y, c);
        }
    }
    px
}

/// Rótulo do cartucho: papel creme, moldura vermelha e um círculo.
fn label_rgba() -> Vec<u8> {
    let mut px = vec![0u8; (LABEL_W * LABEL_H * 4) as usize];
    let (cx, cy, r2) = (LABEL_W as i32 / 2, 60i32, 30i32 * 30);
    for y in 0..LABEL_H {
        for x in 0..LABEL_W {
            let border = !(5..LABEL_W - 5).contains(&x) || !(5..LABEL_H - 5).contains(&y);
            let (dx, dy) = (x as i32 - cx, y as i32 - cy);
            let c = if border {
                [200, 40, 40, 255]
            } else if dx * dx + dy * dy <= r2 {
                [210, 50, 40, 255]
            } else if (110..118).contains(&y) && (15..LABEL_W - 15).contains(&x) {
                [60, 50, 40, 255]
            } else {
                [245, 238, 220, 255]
            };
            put(&mut px, LABEL_W, x, y, c);
        }
    }
    px
}
