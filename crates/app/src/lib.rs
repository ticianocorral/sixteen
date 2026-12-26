//! Shared bits for the `sixteen-app` binaries.
//!
//! - [`config`] — `sixteen.cfg` (run-ahead, fullscreen, key binds).
//! - [`core_update`] — download/update the snes9x core from the libretro buildbot.
//! - [`dirs`] — the portable app layout (one root: next to the executable
//!   on Windows/Linux, `~/Documents/SixteeN` on macOS).
//! - [`devmenu`] — the dev-mode menu (Konami-code secret; blank for now).
//! - [`exemplo`] — the built-in example art seeded into the data folder.
//! - [`idle`] — the idle/root screen (`sixteen`'s home: TV off, "Inserir cartucho").
//! - [`rom_rename`] — rename ROMs to their canonical No-Intro name (settings-screen action).
//! - [`runner`] — the emulator run-loop (`emu-run`, and `sixteen` between games).
//! - [`settings`] — the settings screen (`sixteen` only, opened with `O` on the shelf).
//! - [`sfx`] — the console's embedded foley sounds (insert/eject/power/reset).
//! - [`shelf`] — the selector grid (`selector`, and `sixteen` between games).
//! - [`smoke`] — `sixteen --smoke`: the release packages' boot-and-play check.
//! - [`update_check`] — startup checks for a newer release/snes9x core.

pub mod album;
pub mod config;
pub mod console_art;
mod contato;
mod controls_screen;
pub mod core_update;
pub mod dat_update;
pub mod devmenu;
pub mod dirs;
pub mod exemplo;
pub mod genius;
pub mod idle;
pub mod imgutil;
mod key_legend;
pub mod logo;
pub mod manual;
pub mod migrar;
pub mod night_pick;
pub mod rom_rename;
pub mod runner;
pub mod settings;
pub mod sfx;
pub mod shelf;
pub mod sixt_src;
pub mod smoke;
pub mod update_check;
pub mod update_sig;

use sixteen_platform::{Cabinet, Picture, TvSound};

/// Passa as opções da TV e do quarto para o gabinete — na abertura e a
/// cada mudança na tela de configurações.
pub fn apply_tv_settings(cfg: &config::Config, cab: &mut Cabinet) {
    cab.set_tv_sound(if cfg.tv_speaker {
        TvSound::Speaker
    } else {
        TvSound::Stereo
    });
    cab.set_flyback(cfg.flyback_whine);
    cab.set_burn_in(cfg.burn_in);
    cab.set_screen_look(cfg.screen_look);
    cab.set_screen_lines(cfg.screen_lines);
    let [brilho, contraste, cor, nitidez] = cfg.tv_picture;
    cab.set_picture(Picture {
        brilho,
        contraste,
        cor,
        nitidez,
    });
}

/// Traz para o `cfg` o que se ajusta direto no gabinete, fora das
/// configurações: o menu de imagem da TV e a tela cheia (botão de
/// maximizar). `true` se algo mudou (aí vale gravar).
pub fn sync_from_cabinet(cfg: &mut config::Config, cab: &Cabinet) -> bool {
    let p = cab.picture();
    let now = [p.brilho, p.contraste, p.cor, p.nitidez];
    let full = cab.is_fullscreen();
    let changed = cfg.tv_picture != now || cfg.fullscreen != full;
    cfg.tv_picture = now;
    cfg.fullscreen = full;
    changed
}

/// O sinal (preset do filtro NTSC) de cada visual da tela.
pub fn look_preset(look: sixteen_platform::ScreenLook) -> sixteen_ntsc::Preset {
    use sixteen_ntsc::Preset;
    use sixteen_platform::ScreenLook as L;
    match look {
        L::Rf => Preset::Rf,
        L::Composite => Preset::Composite,
        L::SVideo | L::Trinitron => Preset::SVideo,
        L::Pvm => Preset::Rgb,
        L::Lcd => Preset::Sharp,
        L::Mono => Preset::Monochrome,
    }
}

/// O menu de imagem da TV em ajustes do filtro NTSC: 50 = o preset puro,
/// e os extremos vão até onde a imagem ainda é imagem.
pub fn ntsc_picture(p: Picture) -> sixteen_ntsc::Picture {
    let k = |v: u8, span: f64| (v as f64 - 50.0) / 50.0 * span;
    sixteen_ntsc::Picture {
        brightness: k(p.brilho, 0.45),
        contrast: k(p.contraste, 0.45),
        saturation: k(p.cor, 0.9),
        sharpness: k(p.nitidez, 0.8),
    }
}

/// O "H" do HowLongToBeat (o favicon do site, embutida) — a estante registra
/// no `Cabinet` para o cabeçalho do bloco de tempos
/// (as barras "história / + extras / 100% / todos" da aba informações).
pub const HLTB_ICON_PNG: &[u8] = include_bytes!("../assets/hltb-icon.png");

/// A logo da IGDB (o quadrado roxo do press kit, embutida) — a estante
/// registra no `Cabinet` para o cabeçalho da seção de nota.
pub const IGDB_ICON_PNG: &[u8] = include_bytes!("../assets/igdb-icon.png");
