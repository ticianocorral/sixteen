//! Shot do painel de jogo com arte real (logo, cartucho, tag do console)
//! e, numa segunda imagem, com print e nota fixados — para conferir o
//! acabamento novo do painel sem abrir um jogo.
//!
//! Rodar: `cargo run -p sixteen-app --example painel_shot` — escreve em
//! /tmp/painel/{jogo,pins}.bmp. Usa a arte do Contra III da pasta assets/
//! do jogador quando existe; sem ela, só o título em texto.

use std::path::PathBuf;
use std::time::Duration;

use sixteen_app::dirs;
use sixteen_platform::{FrameRef, PanelButton, PixelFormat, Platform};

fn rgba(path: &std::path::Path, max: u32) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::open(path).ok()?.thumbnail(max, max).to_rgba8();
    let (w, h) = img.dimensions();
    Some((w, h, img.into_raw()))
}

fn main() -> anyhow::Result<()> {
    let out = PathBuf::from("/tmp/painel");
    std::fs::create_dir_all(&out)?;
    // Tamanho opcional (`-- 1920 1080`) e `full` para a tela cheia real.
    let mut args = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse::<u32>().ok());
    let (ww, wh) = (args.next().unwrap_or(1280), args.next().unwrap_or(800));
    let full = std::env::args().any(|a| a == "full");
    let plat = Platform::new().map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let mut cab = plat
        .create_cabinet("SixteeN", ww, wh, full)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    cab.set_nameplate("SixteeN v3.0.0-beta\nsnes9x 1.63");

    let tag = image::load_from_memory(include_bytes!("../assets/console_tag.png"))?
        .thumbnail(1024, 1024)
        .to_rgba8();
    cab.set_slot_tag(Some((tag.width(), tag.height(), tag.as_raw())));
    let logo_app = image::load_from_memory(include_bytes!("../assets/console_logo.png"))?
        .thumbnail(640, 640)
        .to_rgba8();
    cab.set_console_logo(Some((
        logo_app.width(),
        logo_app.height(),
        logo_app.as_raw(),
    )));

    let name = "Contra III - The Alien Wars (USA).png";
    let assets = dirs::assets_dir();
    let logo = rgba(&assets.join("logo").join(name), 640);
    let cart = rgba(&assets.join("cartridge").join(name), 640);
    cab.set_panel(
        logo.as_ref().map(|(w, h, d)| (*w, *h, d.as_slice())),
        cart.as_ref().map(|(w, h, d)| (*w, *h, d.as_slice())),
        "Contra III - The Alien Wars",
        &[
            (PanelButton::Notebook, "Anotações".to_string()),
            (PanelButton::PrintScreen, "Printscreen".to_string()),
            (PanelButton::SaveState, "Salvar".to_string()),
            (PanelButton::LoadState, "Carregar".to_string()),
        ],
    );
    cab.set_powered(true);
    cab.set_session_time(Duration::from_secs(83 * 60));

    let (w, h) = (512usize, 448usize);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let (r, g, b) = if y < 300 {
                (70, 110, 170)
            } else {
                (40, 110, 50)
            };
            px[i] = b;
            px[i + 1] = g;
            px[i + 2] = r;
        }
    }
    let frame = FrameRef {
        width: 512,
        height: 448,
        pitch: 512 * 4,
        format: PixelFormat::Xrgb8888,
        pixels: &px,
    };
    cab.capture_bmp(&frame, 4.0 / 3.0, &out.join("jogo.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    println!("wrote jogo.bmp");

    cab.set_cheat_hint(Some("Tecla X liga o cheat · Enter joga".into()));
    cab.capture_bmp(&frame, 4.0 / 3.0, &out.join("cheats-dica.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    cab.set_cheat_hint(None);
    cab.set_cheats(&[
        ("Infinite Lives".into(), true),
        ("Invincibility".into(), false),
        ("Start With All Weapons".into(), true),
    ]);
    cab.capture_bmp(&frame, 4.0 / 3.0, &out.join("cheats.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    // Desligado: a TV tem de ter o mesmo formato de quando está ligada.
    cab.set_powered(false);
    cab.capture_static_bmp(0.25, &out.join("desligado.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    // O cartucho a meio caminho do slot, e o começo da cena do sopro — que
    // tem de sair do slot do console.
    for (t, file) in [(0.25, "encaixe-1.bmp"), (0.5, "encaixe-2.bmp")] {
        cab.set_cartridge_motion(Some((t, false)));
        cab.capture_static_bmp(0.25, &out.join(file))
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    }
    cab.set_cartridge_motion(Some((0.0, false)));
    let sopro = sixteen_platform::BlowScene {
        lift: 0.0,
        clean: 0.0,
        breath: 1.0,
        blowing: false,
        out_of_breath: false,
        fog: 0.0,
        dust: Vec::new(),
        time: 0.0,
        title: "Contra III".into(),
        mic: None,
    };
    cab.capture_blow_bmp(0.25, &sopro, &out.join("sopro.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    cab.set_cartridge_motion(None);
    cab.set_powered(true);

    // Com print e nota fixados: o print é o próprio "jogo" sintético.
    // Uma borda vermelha em volta mostra se algum lado foi cortado.
    let shot: Vec<u8> = px
        .chunks(4)
        .enumerate()
        .flat_map(|(i, p)| {
            let (x, y) = (i % w, i / w);
            if x < 8 || y < 8 || x >= w - 8 || y >= h - 8 {
                [220, 30, 30, 255]
            } else {
                [p[2], p[1], p[0], 255]
            }
        })
        .collect();
    // 120 caracteres, o limite de uma anotação
    let note = "Usar a bomba no segundo braço do chefe; o ponto fraco pisca vermelho. \
                Guardar o laser e pular na hora do tiro grande.";
    let print = Some((512, 448, shot.as_slice()));
    for (thumb, text, file) in [
        (print, None, "pin-print.bmp"),
        (None, Some(note), "pin-nota.bmp"),
        (print, Some(note), "pins.bmp"),
    ] {
        cab.set_notes(thumb, "chefe da fase 3", text, (1, 3), (2, 2));
        cab.capture_bmp(&frame, 4.0 / 3.0, &out.join(file))
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    }
    println!("wrote pins.bmp");

    // O livro de pausa, com a nota fixada à esquerda e o print à direita.
    cab.set_pause_note("Contra III - The Alien Wars", 3);
    cab.set_pause_text_page(
        0,
        true,
        Some("Usar a bomba no segundo braço do chefe; o ponto fraco pisca vermelho."),
    );
    cab.set_pause_page(0, true, "chefe da fase 3", Some((512, 448, &shot)));
    cab.capture_pause_bmp(&out.join("pausa.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    println!("wrote pausa.bmp");
    cab.set_pause_draft(
        Some(note),
        120,
        "editando anotação (deixe vazio para apagar)",
    );
    cab.capture_pause_bmp(&out.join("pausa-editar.bmp"))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    cab.set_pause_draft(None, 0, "");

    // Os diálogos dentro do vidro: salvar, carregar, print, o nome e o menu.
    let slots = |n: usize, load: bool| -> Vec<(String, bool)> {
        (0..n)
            .map(|i| match i % 3 {
                0 => (format!("Slot {i}"), true),
                _ => (format!("Slot {i} (vazio)"), !load),
            })
            .collect()
    };
    let menu: Vec<(String, bool)> = [
        "Continuar",
        "Salvar estado",
        "Carregar estado",
        "Print",
        "Anotações",
        "Reset",
        "Desligar",
        "Ejetar (voltar à estante)",
        "Sair do app",
    ]
    .map(|l| (l.to_string(), true))
    .to_vec();
    let shot_modal = |cab: &mut sixteen_platform::Cabinet, file: &str| {
        cab.capture_modal_bmp(&out.join(file))
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    };
    cab.set_modal("Salvar estado", &slots(10, false));
    shot_modal(&mut cab, "modal-salvar.bmp")?;
    cab.set_modal("Carregar estado", &slots(10, true));
    shot_modal(&mut cab, "modal-carregar.bmp")?;
    cab.set_modal("Onde salvar o print?", &slots(15, false));
    cab.move_modal_cursor(0, 9, 0);
    shot_modal(&mut cab, "modal-print.bmp")?;
    cab.set_modal_draft(Some("chefe da fase 3"), 40, "nome do print (opcional)");
    shot_modal(&mut cab, "modal-nome.bmp")?;
    cab.clear_modal();
    cab.set_modal("Menu do jogo", &menu);
    cab.move_modal_cursor(0, 2, 0);
    cab.set_powered(false);
    shot_modal(&mut cab, "modal-menu-desligado.bmp")?;
    cab.set_powered(true);
    cab.clear_modal();

    // As telas de configuração: controles e imagem & som.
    let cfg = sixteen_app::config::Config::defaults();
    for (sec, file) in [
        ("controls", "config-controles.bmp"),
        ("imagem", "config-imagem.bmp"),
        ("jogo", "config-jogo.bmp"),
    ] {
        sixteen_app::settings::capture_preview(&plat, &mut cab, &cfg, sec, &out.join(file))?;
        println!("wrote {file}");
    }
    Ok(())
}
