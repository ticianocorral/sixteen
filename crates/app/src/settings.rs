//! The settings screen — the idle screen's/shelf's "Configurações" button,
//! redrawn on the shelf's own layout (plan revision: "a tela de
//! configurações não está no padrão do resto do app — faça a tv na mesma
//! proporção e coloque o painel"): rows inside the tube, exactly like the
//! shelf's grid area, and a flat side panel carrying the section buttons
//! ("jogo", "vídeo", "sistema", "controles") plus "Voltar". No nesting
//! deeper than a section: click a row to act on it (or gamepad nav +
//! Confirm/Back — plan revision: no keyboard shortcuts). Edits save to
//! `sixteen.cfg` immediately, not on some later "apply" step — there's
//! nothing to lose by backing out.

use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use anyhow::Result;
#[allow(unused_imports)]
use sixteen_platform::tr;
use sixteen_platform::{
    ui_ellipsize, Cabinet, MenuMode, MenuNav, Platform, Screen, SettingsButton, SettingsPanelInfo,
    Ui,
};

use crate::config::Config;
use crate::controls_screen::{self, ControlsScreen};
use crate::core_update::{self, CoreUpdateMsg};
use crate::rom_rename::{self, RenameOutcome};

/// O fundo do tubo nas configurações e as cores do protótipo.
const BG: (u8, u8, u8) = (21, 18, 15);
const CAPTION: (u8, u8, u8) = (138, 133, 126);
const TITLE: (u8, u8, u8) = (241, 237, 230);
const ROW_TEXT: (u8, u8, u8) = (232, 227, 219);
const ARROW: (u8, u8, u8) = (143, 137, 127);

/// A coluna de conteúdo: 716 px centrados (o protótipo põe 56 de cada lado).
const CONTENT_W: f32 = 716.0;
/// Uma linha tem 52 de altura e 4 até a próxima.
const ROW_H: i32 = 56;
/// Onde as linhas começam: embaixo do "CONFIGURAÇÕES" e do título (que
/// ficam em 34 e 52) e da folga de 14. Compartilhado pelo desenho e pelo
/// clique.
const LIST_TOP: i32 = 105;

/// The settings sections, in panel order — the tube shows one section's
/// rows at a time; the panel's `Section(i)` buttons switch between them
/// (plan revision: "se for interessante faça secoes na configuração").
/// Labels read the active language on every call (not a `const`: the
/// English base and the pt-BR fallback are picked at runtime).
fn section_names() -> [&'static str; 5] {
    [
        tr!("controls", "controles"),
        tr!("game", "jogo"),
        tr!("picture & sound", "imagem e som"),
        tr!("shelf", "estante"),
        tr!("system", "sistema"),
    ]
}
const SEC_CONTROLES: usize = 0;
const SEC_JOGO: usize = 1;
const SEC_IMAGEM: usize = 2;
const SEC_ESTANTE: usize = 3;
const SEC_SISTEMA: usize = 4;

/// LB/RB (ou LT/RT): a seção vizinha, com volta nas pontas — todas as
/// seções ficam a um aperto de ombro, sem precisar do mouse no painel.
fn step_section(sec: usize, forward: bool) -> usize {
    let n = section_names().len();
    if forward {
        (sec + 1) % n
    } else {
        (sec + n - 1) % n
    }
}

/// How many rows a section shows — shared by the nav clamps and the click
/// hit-test so they can't drift apart.
fn row_count(sec: usize) -> usize {
    match sec {
        SEC_CONTROLES => controls_screen::ROWS,
        // mau contato / soprar / Cheat Genius
        SEC_JOGO => 3,
        // tela cheia / som do jogo / chiado / flyback / burn-in / visual
        SEC_IMAGEM => 7,
        // tema / sugestão da noite / renomear ROMs
        SEC_ESTANTE => 3,
        // núcleo / checar updates / idioma
        SEC_SISTEMA => 3,
        _ => 0,
    }
}

/// Which row (if any) a screen-local click y lands in, given how many rows
/// are actually on screen right now — settings rows span the full width, so
/// only y matters. Shared by the draw functions and the click handling in
/// `run`, so they can't drift apart.
fn row_at(sec: usize, y: i32) -> Option<usize> {
    if sec == SEC_CONTROLES {
        // A tela de controles tem layout em duas dimensões: o clique dela
        // passa por `ControlsScreen::row_at` com x e a largura da tela.
        return None;
    }
    let count = row_count(sec);
    if y < LIST_TOP {
        return None;
    }
    let i = ((y - LIST_TOP) / ROW_H) as usize;
    (i < count).then_some(i)
}

/// Where the "Núcleo" row's background download stands right now — drives
/// both its label and whether `Confirm` on it starts a new one.
enum CoreStatus {
    Idle,
    Downloading { downloaded: u64, total: Option<u64> },
    Done,
    Failed(String),
}

/// Run the settings screen until the player backs all the way out. Returns
/// `true` if the whole app should quit (window closed / Cmd-Q) instead of
/// returning to the shelf.
/// A tela de configurações. Os ajustes valem na hora (idioma, tela cheia,
/// hiss...), mas o `sixteen.cfg` é gravado UMA vez, ao sair, se algo mudou
/// — segurar uma seta num ajuste gerava uma gravação por passo.
pub fn run(plat: &mut Platform, cab: &mut Cabinet, cfg: &mut Config) -> Result<bool> {
    // O menu de imagem da TV e a tela cheia podem ter mudado desde a última
    // gravação: entram no `cfg` antes, para não salvar o valor velho.
    let stale = crate::sync_from_cabinet(cfg, cab);
    let before = cfg.to_toml();
    let result = run_screen(plat, cab, cfg);
    plat.set_hold_pad_order(false);
    if stale || cfg.to_toml() != before {
        if let Err(e) = cfg.save() {
            log::warn!("settings: saving config: {e}");
        }
    }
    result
}

fn run_screen(plat: &mut Platform, cab: &mut Cabinet, cfg: &mut Config) -> Result<bool> {
    let mut sec = SEC_CONTROLES;
    let mut sel: usize = 0;
    let mut controls = ControlsScreen::new();
    let mut core_status = CoreStatus::Idle;
    let mut core_worker: Option<Receiver<CoreUpdateMsg>> = None;
    // The last "Renomear ROMs" result, shown as that row's own label until
    // the next click (plan revision) — synchronous (plain disk renames, no
    // network), so unlike the core download there's no worker/progress to
    // track, just a one-shot summary.
    let mut rename_status: Option<String> = None;
    let frame_time = crate::runner::UI_FRAME;
    let mut next = Instant::now();
    cab.set_close_button(true);

    loop {
        if let Some(rx) = &core_worker {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    CoreUpdateMsg::Progress { downloaded, total } => {
                        core_status = CoreStatus::Downloading { downloaded, total };
                    }
                    CoreUpdateMsg::Done => {
                        core_status = CoreStatus::Done;
                        core_worker = None;
                        break;
                    }
                    CoreUpdateMsg::Failed(e) => {
                        core_status = CoreStatus::Failed(e);
                        core_worker = None;
                        break;
                    }
                }
            }
        }

        plat.set_hold_pad_order(sec == SEC_CONTROLES);
        let poll_mode = if sec == SEC_CONTROLES && controls.capturing() {
            MenuMode::CaptureKey
        } else {
            MenuMode::Nav
        };
        let m = plat.poll_menu(poll_mode);
        if m.quit {
            return Ok(true);
        }

        if sec == SEC_CONTROLES && controls.capturing() {
            // Teclado no teclado, botão no controle escolhido: a tela de
            // controles decide o que vale (e o Esc / clique cancelam).
            controls.on_capture(plat, cfg, &m);
        } else {
            // Mouse click — the panel's section buttons (and "Voltar") come
            // first, then the rows inside the tube. Every action here also
            // has a gamepad-nav path below (`m.nav`), this just adds the
            // click-driven one (plan revision: no keyboard shortcuts).
            if let Some((cx, cy)) = m.click {
                let (ox, oy) = cab.window_to_output(cx, cy);
                if cab.hit_close_button(ox, oy) {
                    return Ok(true);
                }
                if cab.click_window_buttons(ox, oy) {
                    // a linha "Tela cheia" acompanha
                    cfg.fullscreen = cab.is_fullscreen();
                    continue;
                }
                match cab.hit_settings_button(ox, oy) {
                    Some(SettingsButton::Back) => return Ok(false),
                    Some(SettingsButton::Section(i)) => {
                        sec = i.min(section_names().len() - 1);
                        sel = 0;
                        controls.cancel();
                    }
                    None => {
                        if let Some((lx, ly)) = cab.hit_screen_point(ox, oy) {
                            let hit = if sec == SEC_CONTROLES {
                                controls.row_at(lx, ly)
                            } else {
                                row_at(sec, ly)
                            };
                            if let Some(i) = hit {
                                if sec == SEC_CONTROLES {
                                    controls.sel = i;
                                    controls.activate(plat, cfg);
                                    continue;
                                }
                                sel = i;
                                activate_row(
                                    cab,
                                    cfg,
                                    &mut sec,
                                    i,
                                    &mut core_status,
                                    &mut core_worker,
                                    &mut rename_status,
                                );
                            }
                        }
                    }
                }
            }
            for nav in &m.nav {
                // LB/RB (ou LT/RT): seção anterior/próxima — todas ao alcance
                // do controle.
                if matches!(
                    nav,
                    MenuNav::PageUp | MenuNav::PageDown | MenuNav::TabPrev | MenuNav::TabNext
                ) {
                    sec = step_section(sec, matches!(nav, MenuNav::PageDown | MenuNav::TabNext));
                    sel = 0;
                    controls.cancel();
                    continue;
                }
                if sec == SEC_CONTROLES {
                    match nav {
                        MenuNav::Up => controls.sel = controls.sel.saturating_sub(1),
                        MenuNav::Down => {
                            controls.sel = (controls.sel + 1).min(controls_screen::ROWS - 1)
                        }
                        MenuNav::Left => controls.adjust(false),
                        MenuNav::Right => controls.adjust(true),
                        MenuNav::Confirm => controls.activate(plat, cfg),
                        MenuNav::Back => return Ok(false),
                        _ => {}
                    }
                    if controls.capturing() {
                        // O resto deste quadro já é captura.
                        break;
                    }
                    continue;
                }
                match nav {
                    MenuNav::Up => sel = sel.saturating_sub(1),
                    MenuNav::Down => {
                        sel = (sel + 1).min(row_count(sec).saturating_sub(1));
                    }
                    MenuNav::Back => return Ok(false),
                    MenuNav::Confirm => {
                        let cur = sel;
                        activate_row(
                            cab,
                            cfg,
                            &mut sec,
                            cur,
                            &mut core_status,
                            &mut core_worker,
                            &mut rename_status,
                        );
                    }
                    // The toggle/slider rows keep their old left/right
                    // feel; everything else ignores them.
                    MenuNav::Left => adjust_row(cfg, sec, sel, cab, false),
                    MenuNav::Right => adjust_row(cfg, sec, sel, cab, true),
                    _ => {}
                }
            }
        }

        // The flat side panel — section buttons + Voltar, rebuilt every
        // frame like the shelf's own panel.
        cab.set_settings_panel(SettingsPanelInfo {
            title: tr!("settings", "configurações").to_string(),
            sections: section_names().iter().map(|s| s.to_string()).collect(),
            selected: sec,
        });

        let view = View {
            sec,
            sel,
            core_status: &core_status,
            rename_status: rename_status.as_deref(),
            controls: Some((&controls, &*plat)),
        };
        cab.frame_settings(BG, |d| draw_section(d, cfg, &view));

        crate::runner::pace_ui(&mut next, frame_time, plat, cab);
    }
}

/// O que uma linha pede além de mexer no `cfg` — o que precisa de thread,
/// ou disco fica fora da parte pura ([`activate_cfg`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowAction {
    /// Só o `cfg` mudou (ou nada); o efeito no gabinete vem junto.
    Cfg(RowEffect),
    RenameRoms,
    CoreDownload,
}

/// O que o gabinete precisa ouvir depois que uma linha mudou o `cfg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowEffect {
    None,
    /// Tela cheia trocou: alterna a janela e reaplica a TV.
    Fullscreen,
    /// Chiado no sinal desligado trocou: avisa o gabinete e reaplica a TV.
    Hiss,
    /// Algum ajuste de imagem/som da TV: reaplica a TV.
    Tv,
    /// O idioma trocou: os `tr!` do próximo quadro já leem o novo.
    Lang,
}

/// A parte pura de [`activate_row`]: muda o `cfg` e diz o que falta fazer.
fn activate_cfg(cfg: &mut Config, sec: usize, i: usize) -> RowAction {
    match sec {
        SEC_JOGO => {
            match i {
                0 => cfg.bad_contact = cfg.bad_contact.cycle(),
                1 => cfg.blow_mic = !cfg.blow_mic,
                _ => cfg.cheat_genius = !cfg.cheat_genius,
            }
            RowAction::Cfg(RowEffect::None)
        }
        SEC_IMAGEM => RowAction::Cfg(flip_picture_cfg(cfg, i)),
        SEC_ESTANTE => match i {
            0 => {
                cfg.shelf_theme = cfg.shelf_theme.cycle();
                RowAction::Cfg(RowEffect::None)
            }
            1 => {
                cfg.night_pick = !cfg.night_pick;
                RowAction::Cfg(RowEffect::None)
            }
            _ => RowAction::RenameRoms,
        },
        SEC_SISTEMA => match i {
            0 => RowAction::CoreDownload,
            1 => {
                cfg.check_updates_on_start = !cfg.check_updates_on_start;
                RowAction::Cfg(RowEffect::None)
            }
            // The language row: english ↔ português, applied live — the
            // very next frame's `tr!` calls read the new one, so this
            // screen re-renders in the chosen language at once.
            _ => {
                cfg.lang = cfg.lang.cycle();
                RowAction::Cfg(RowEffect::Lang)
            }
        },
        _ => RowAction::Cfg(RowEffect::None),
    }
}

/// Act on row `i` of the current section — the click path and the gamepad's
/// Confirm both land here, so they can't drift apart.
// One row action touches every screen knob at once; splitting it into
// parameter structs just to appease the arity lint would obscure the
// actual wiring.
#[allow(clippy::too_many_arguments)]
fn activate_row(
    cab: &mut Cabinet,
    cfg: &mut Config,
    sec: &mut usize,
    i: usize,
    core_status: &mut CoreStatus,
    core_worker: &mut Option<Receiver<CoreUpdateMsg>>,
    rename_status: &mut Option<String>,
) {
    match activate_cfg(cfg, *sec, i) {
        RowAction::Cfg(effect) => apply_effect(effect, cfg, cab),
        RowAction::RenameRoms => *rename_status = Some(run_rom_rename()),
        RowAction::CoreDownload => start_core_download(core_status, core_worker),
    }
}

/// The left/right adjustments — toggles flip, multi-value rows step in the
/// pressed direction. Rows without a horizontal feel ignore them.
fn adjust_row(cfg: &mut Config, sec: usize, sel: usize, cab: &mut Cabinet, right: bool) {
    let effect = adjust_cfg(cfg, sec, sel, right);
    apply_effect(effect, cfg, cab);
}

/// A parte pura de [`adjust_row`]: o `cfg` muda, o efeito volta.
fn adjust_cfg(cfg: &mut Config, sec: usize, sel: usize, right: bool) -> RowEffect {
    match (sec, sel) {
        (SEC_JOGO, 0) => {
            cfg.bad_contact = if right {
                cfg.bad_contact.cycle()
            } else {
                cfg.bad_contact.cycle_back()
            };
            RowEffect::None
        }
        (SEC_JOGO, 1) => {
            cfg.blow_mic = !cfg.blow_mic;
            RowEffect::None
        }
        (SEC_JOGO, 2) => {
            cfg.cheat_genius = !cfg.cheat_genius;
            RowEffect::None
        }
        (SEC_IMAGEM, 5) => {
            cfg.screen_look = if right {
                cfg.screen_look.cycle()
            } else {
                cfg.screen_look.cycle_back()
            };
            RowEffect::Tv
        }
        (SEC_IMAGEM, 6) => {
            cfg.screen_lines = if right {
                cfg.screen_lines.cycle()
            } else {
                cfg.screen_lines.cycle_back()
            };
            RowEffect::Tv
        }
        (SEC_IMAGEM, i) => flip_picture_cfg(cfg, i),
        (SEC_ESTANTE, 0) => {
            cfg.shelf_theme = cfg.shelf_theme.cycle();
            RowEffect::None
        }
        (SEC_ESTANTE, 1) => {
            cfg.night_pick = !cfg.night_pick;
            RowEffect::None
        }
        (SEC_SISTEMA, 1) => {
            cfg.check_updates_on_start = !cfg.check_updates_on_start;
            RowEffect::None
        }
        (SEC_SISTEMA, 2) => {
            cfg.lang = cfg.lang.cycle();
            RowEffect::Lang
        }
        _ => RowEffect::None,
    }
}

/// As linhas de "imagem e som": alternam no `cfg`; o efeito diz o que o
/// gabinete precisa ouvir para valer na hora.
fn flip_picture_cfg(cfg: &mut Config, row: usize) -> RowEffect {
    match row {
        0 => {
            cfg.fullscreen = !cfg.fullscreen;
            return RowEffect::Fullscreen;
        }
        1 => cfg.tv_speaker = !cfg.tv_speaker,
        2 => {
            cfg.hiss_on_static = !cfg.hiss_on_static;
            return RowEffect::Hiss;
        }
        3 => cfg.flyback_whine = !cfg.flyback_whine,
        4 => cfg.burn_in = !cfg.burn_in,
        5 => cfg.screen_look = cfg.screen_look.cycle(),
        6 => cfg.screen_lines = cfg.screen_lines.cycle(),
        _ => return RowEffect::None,
    }
    RowEffect::Tv
}

/// Leva ao gabinete (ou ao seletor de idioma) o que uma linha mudou.
fn apply_effect(effect: RowEffect, cfg: &Config, cab: &mut Cabinet) {
    match effect {
        RowEffect::None => {}
        RowEffect::Fullscreen => {
            cab.toggle_fullscreen();
            crate::apply_tv_settings(cfg, cab);
        }
        RowEffect::Hiss => {
            cab.set_static_hiss(cfg.hiss_on_static);
            crate::apply_tv_settings(cfg, cab);
        }
        RowEffect::Tv => crate::apply_tv_settings(cfg, cab),
        RowEffect::Lang => apply_lang(cfg),
    }
}

/// Push the config's language into the string picker — at startup the bins
/// apply the same value through `tr::set_lang`.
fn apply_lang(cfg: &Config) {
    sixteen_platform::tr::set_lang(Some(cfg.lang.tr_lang()));
}

/// The language row's value. "English"/"Português" are proper names — each
/// shown in its own language on both sides; only the row word translates.
fn lang_value_name(lang: crate::config::LangOpt) -> &'static str {
    match lang {
        crate::config::LangOpt::En => tr!("English", "Inglês"),
        crate::config::LangOpt::Pt => "Português (Brasil)",
    }
}

/// The bad-contact row's value — how often the first Power after inserting
/// a cartridge fails until you blow on it.
fn bad_contact_name(level: crate::config::BadContact) -> &'static str {
    match level {
        crate::config::BadContact::Off => tr!("off", "desligado"),
        crate::config::BadContact::Rare => tr!("rare", "raro"),
        crate::config::BadContact::Nineties => tr!("like the 90s", "anos 90"),
    }
}

/// The shelf row's value — the furniture the games stand on.
fn shelf_theme_name(theme: crate::config::ShelfTheme) -> &'static str {
    match theme {
        crate::config::ShelfTheme::Wood => tr!("wooden bookcase", "móvel de madeira"),
        crate::config::ShelfTheme::Metal => {
            tr!("metal rental-store rack", "expositor de metal da locadora")
        }
        crate::config::ShelfTheme::HiFi => tr!("black stereo rack", "rack de som preto"),
        crate::config::ShelfTheme::Memphis => tr!("90s bedroom", "quarto anos 90"),
        crate::config::ShelfTheme::Arcade => tr!("arcade", "fliperama"),
    }
}

/// Kick off a background download of the snes9x core (plan: "opção pra
/// baixar o snes9x... e opção de update do núcleo" — one action serves both,
/// the buildbot only ever serves "latest"). No-op while one is already in
/// flight. The standard background-thread + `mpsc` shape of this app —
/// `settings::run`'s loop drains it with `try_recv()` every frame.
fn start_core_download(status: &mut CoreStatus, worker: &mut Option<Receiver<CoreUpdateMsg>>) {
    if matches!(status, CoreStatus::Downloading { .. }) {
        return;
    }
    let Some(url) = core_update::core_download_url() else {
        *status = tr!(
            CoreStatus::Failed("no automatic download for this system".to_string()),
            CoreStatus::Failed("sem download automático para este sistema".to_string())
        );
        return;
    };
    let (tx, rx) = mpsc::channel();
    let dest = crate::dirs::core_dir();
    std::thread::spawn(move || core_update::download_and_install(&url, &dest, &tx));
    *worker = Some(rx);
    *status = CoreStatus::Downloading {
        downloaded: 0,
        total: None,
    };
}

/// How long since the installed core was written, in the coarse terms
/// `draw_sistema`'s row wants — `None` if there's no core installed at all.
///
/// O desenho chama a cada quadro: o `stat()` do arquivo fica em cache por
/// alguns segundos (o rótulo só muda quando um download termina, e aí a
/// linha mostra "atualizado!" antes de voltar a ele).
fn core_installed_label() -> Option<String> {
    use std::cell::RefCell;
    use std::time::Instant;
    thread_local! {
        static CACHE: RefCell<Option<(Instant, Option<String>)>> = const { RefCell::new(None) };
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((at, label)) = c.as_ref() {
            if at.elapsed() < std::time::Duration::from_secs(5) {
                return label.clone();
            }
        }
        let label = core_installed_label_uncached();
        *c = Some((Instant::now(), label.clone()));
        label
    })
}

fn core_installed_label_uncached() -> Option<String> {
    let path = crate::dirs::core_dir().join(core_update::core_file_name());
    let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
    let days = modified.elapsed().unwrap_or_default().as_secs() / 86_400;
    Some(match days {
        0 => tr!("installed today", "instalado hoje").to_string(),
        1 => tr!("installed 1 day ago", "instalado há 1 dia").to_string(),
        n => tr!(
            format!("installed {n} days ago"),
            format!("instalado há {n} dias")
        ),
    })
}

/// Run the rename synchronously (plain disk renames — fast enough even for
/// a few hundred ROMs that there's no need for `start_core_download`'s
/// background-thread treatment) and turn the result into the row's next
/// label (plan: "renomear automaticamente no padrao no-intro").
fn run_rom_rename() -> String {
    let outcome = rom_rename::rename_to_nointro(
        &crate::dirs::roms_dir(),
        &crate::dirs::nointro_dat_path(),
        &crate::dirs::saves_dir(),
        &crate::dirs::notes_dir(),
        &crate::dirs::assets_dir(),
    );
    match outcome {
        RenameOutcome::Renamed(list) => {
            for r in &list {
                log::info!("rom rename: {} -> {}", r.old, r.new);
            }
            match list.len() {
                1 => tr!("1 ROM renamed", "1 ROM renomeada").to_string(),
                n => tr!(format!("{n} ROMs renamed"), format!("{n} ROMs renomeadas")),
            }
        }
        RenameOutcome::NothingToDo => tr!(
            "every ROM already has its proper name",
            "todas já têm o nome certinho"
        )
        .to_string(),
        RenameOutcome::NoDat => {
            tr!("nointro.dat not found", "nointro.dat não encontrado").to_string()
        }
    }
}

fn core_row_label(status: &CoreStatus) -> String {
    match status {
        CoreStatus::Downloading { downloaded, total } => {
            let mb = *downloaded as f64 / 1_048_576.0;
            match total {
                Some(t) => tr!(
                    format!(
                        "Core: downloading... {mb:.1}/{:.1} MB",
                        *t as f64 / 1_048_576.0
                    ),
                    format!(
                        "Núcleo: baixando... {mb:.1}/{:.1} MB",
                        *t as f64 / 1_048_576.0
                    )
                ),
                None => tr!(
                    format!("Core: downloading... {mb:.1} MB"),
                    format!("Núcleo: baixando... {mb:.1} MB")
                ),
            }
        }
        CoreStatus::Done => tr!("Core: updated!", "Núcleo: atualizado!").to_string(),
        CoreStatus::Failed(e) => tr!(
            format!("Core: update failed — {e}"),
            format!("Núcleo: falha na atualização — {e}")
        ),
        CoreStatus::Idle => match core_installed_label() {
            Some(installed) => tr!(
                format!("Core: update ({installed})"),
                format!("Núcleo: atualizar ({installed})")
            ),
            None => tr!("Core: download", "Núcleo: baixar").to_string(),
        },
    }
}

/// Tudo o que o desenho de uma seção lê num quadro.
struct View<'a> {
    sec: usize,
    sel: usize,
    core_status: &'a CoreStatus,
    rename_status: Option<&'a str>,
    controls: Option<(&'a ControlsScreen, &'a Platform)>,
}

fn draw_section(d: &mut Screen, cfg: &Config, v: &View) {
    draw_header(d, section_names()[v.sec.min(4)]);
    draw_section_body(d, cfg, v);
    draw_pad_legend(d, v.sec);
}

/// "CONFIGURAÇÕES" pequeno e o nome da seção grande, como no protótipo.
fn draw_header(d: &mut Screen, title: &str) {
    let x = content_left(d);
    d.ui(
        x,
        34.0,
        Ui::new(12.0, CAPTION).semi().track(0.16),
        &tr!("settings", "configurações").to_uppercase(),
    );
    d.ui(x, 52.5, Ui::new(28.0, TITLE).bold(), title);
}

/// A esquerda do conteúdo: 716 px centrados no tubo.
fn content_left(d: &Screen) -> f32 {
    ((d.size().0 as f32 - CONTENT_W) / 2.0).round()
}

/// A legenda de botões no pé do tubo — as teclas do controle e o que
/// fazem. LB/RB trocam de seção.
fn draw_pad_legend(d: &mut Screen, sec: usize) {
    let (w, h) = d.size();
    let items: Vec<(&str, &str)> = if sec == SEC_CONTROLES {
        vec![
            ("✥", tr!("choose button", "escolhe o botão")),
            ("A", tr!("change", "muda")),
            ("LB RB", tr!("section", "seção")),
            ("B", tr!("back", "volta")),
        ]
    } else {
        vec![
            ("↕", tr!("row", "linha")),
            ("↔", tr!("adjust", "ajusta")),
            ("A", tr!("change", "muda")),
            ("LB RB", tr!("section", "seção")),
            ("B", tr!("back", "volta")),
        ]
    };
    crate::key_legend::draw(d, &items, w, h as f32 - 50.0, crate::key_legend::Caps::Pill);
}

fn draw_section_body(d: &mut Screen, cfg: &Config, v: &View) {
    match v.sec {
        SEC_CONTROLES => {
            if let Some((controls, plat)) = v.controls {
                controls.draw(d, plat, cfg);
            }
        }
        SEC_IMAGEM => draw_imagem(d, cfg, v.sel),
        SEC_ESTANTE => draw_estante(d, cfg, v.sel, v.rename_status),
        SEC_SISTEMA => draw_sistema(d, cfg, v.sel, v.core_status),
        _ => draw_jogo(d, cfg, v.sel),
    }
}

/// O que uma linha mostra à direita: uma chave, um valor com ‹ › ou nada
/// (as que executam algo).
enum Val {
    Switch(bool),
    Pick(String),
    Act,
}

struct Row {
    label: String,
    val: Val,
}

fn row(label: &str, val: Val) -> Row {
    Row {
        label: label.to_string(),
        val,
    }
}

/// As linhas de uma seção simples: 52 de altura, 4 entre elas; a
/// escolhida ganha o fundo lilás e a barrinha à esquerda.
fn draw_rows(d: &mut Screen, rows: &[Row], sel: usize) {
    let x = content_left(d);
    for (i, r) in rows.iter().enumerate() {
        let y = (LIST_TOP + i as i32 * ROW_H) as f32;
        let mid = y + 26.0;
        if i == sel {
            d.round_rect(x, y, CONTENT_W, 52.0, 8.0, (138, 111, 214, 46));
            // a barrinha de 3 px acompanha a curva do canto
            for py in y as i32..(y + 52.0) as i32 {
                let cy = py as f32 + 0.5;
                let k = if cy < y + 8.0 {
                    y + 8.0 - cy
                } else if cy > y + 44.0 {
                    cy - (y + 44.0)
                } else {
                    0.0
                };
                let l = x + 8.0 - (64.0 - k * k).max(0.0).sqrt();
                if l < x + 3.0 {
                    d.hspan(py, l, x + 3.0, (138, 111, 214, 255));
                }
            }
        }
        let right = x + CONTENT_W - 18.0;
        let room = match &r.val {
            Val::Switch(on) => {
                let (bg, knob, kx) = if *on {
                    ((106, 79, 179, 255), (243, 239, 255, 255), 18.0)
                } else {
                    ((58, 54, 49, 255), (143, 137, 127, 255), 2.0)
                };
                let sx = right - 40.0;
                d.round_rect(sx, mid - 12.0, 40.0, 24.0, 12.0, bg);
                d.disc(sx + kx + 10.0, mid, 10.0, knob);
                40.0
            }
            Val::Pick(v) => {
                let arrow = Ui::new(16.0, ARROW);
                let st = Ui::new(16.0, TITLE);
                let mut rx = right;
                rx -= d.ui_right(rx, mid, arrow, "›") + 10.0;
                let shown = ui_ellipsize(st, v, CONTENT_W * 0.55);
                rx -= d.ui_right(rx, mid, st, &shown) + 10.0;
                rx -= d.ui_right(rx, mid, arrow, "‹");
                right - rx
            }
            Val::Act => 0.0,
        };
        let st = Ui::new(16.0, ROW_TEXT);
        let label = ui_ellipsize(st, &r.label, CONTENT_W - 36.0 - room - 16.0);
        d.ui_mid(x + 18.0, mid, st, &label);
    }
}

fn draw_jogo(d: &mut Screen, cfg: &Config, sel: usize) {
    let rows = [
        row(
            tr!("Cartridge bad contact", "Mau contato do cartucho"),
            Val::Pick(bad_contact_name(cfg.bad_contact).to_string()),
        ),
        row(
            tr!("Blow into the microphone", "Soprar no microfone"),
            Val::Switch(cfg.blow_mic),
        ),
        row(
            tr!("Cheat Genius at power-on", "Cheat Genius ao ligar o jogo"),
            Val::Switch(cfg.cheat_genius),
        ),
    ];
    draw_rows(d, &rows, sel);
}

fn draw_imagem(d: &mut Screen, cfg: &Config, sel: usize) {
    let sound = if cfg.tv_speaker {
        tr!("TV speaker (mono)", "alto-falante da TV (mono)")
    } else {
        tr!("3-in-1 stereo", "3 em 1 estéreo")
    };
    let rows = [
        row(tr!("Fullscreen", "Tela cheia"), Val::Switch(cfg.fullscreen)),
        row(
            tr!("Game sound", "Som do jogo"),
            Val::Pick(sound.to_string()),
        ),
        row(
            tr!("TV static hiss", "Chiado da TV fora do ar"),
            Val::Switch(cfg.hiss_on_static),
        ),
        row(
            tr!("Flyback whine (~15 kHz)", "Chiado do flyback (~15 kHz)"),
            Val::Switch(cfg.flyback_whine),
        ),
        row(
            tr!("Tube burn-in", "Burn-in do tubo"),
            Val::Switch(cfg.burn_in),
        ),
        row(
            tr!("Screen look", "Visual da tela"),
            Val::Pick(cfg.screen_look.label().to_string()),
        ),
        row(
            tr!("Lines & mask", "Linhas e máscara"),
            Val::Pick(cfg.screen_lines.label().to_string()),
        ),
    ];
    draw_rows(d, &rows, sel);
}

fn draw_estante(d: &mut Screen, cfg: &Config, sel: usize, rename_status: Option<&str>) {
    let rows = [
        row(
            tr!("Theme", "Tema"),
            Val::Pick(shelf_theme_name(cfg.shelf_theme).to_string()),
        ),
        row(
            tr!("Tonight's pick", "Sugestão da noite"),
            Val::Switch(cfg.night_pick),
        ),
        row(
            rename_status.unwrap_or(tr!(
                "Rename ROMs to No-Intro names",
                "Renomear ROMs para nomes No-Intro"
            )),
            Val::Act,
        ),
    ];
    draw_rows(d, &rows, sel);
}

fn draw_sistema(d: &mut Screen, cfg: &Config, sel: usize, core_status: &CoreStatus) {
    let rows = [
        row(&core_row_label(core_status), Val::Act),
        row(
            tr!(
                "Check for updates on launch",
                "Verificar atualizações ao abrir"
            ),
            Val::Switch(cfg.check_updates_on_start),
        ),
        row(
            tr!("Language", "Idioma"),
            Val::Pick(lang_value_name(cfg.lang).to_string()),
        ),
    ];
    draw_rows(d, &rows, sel);
}

/// Headless preview of one section (dev/testing) — not part of the
/// interactive `run` loop. Accepts the section names, plus the old
/// "main"/"controls" aliases.
pub fn capture_preview(
    plat: &Platform,
    cab: &mut Cabinet,
    cfg: &Config,
    screen: &str,
    path: &std::path::Path,
) -> Result<()> {
    let sec = match screen {
        "jogo" | "game" | "main" => SEC_JOGO,
        "video" | "imagem" => SEC_IMAGEM,
        "estante" | "shelf" => SEC_ESTANTE,
        "sistema" => SEC_SISTEMA,
        _ => SEC_CONTROLES,
    };
    cab.set_settings_panel(SettingsPanelInfo {
        title: tr!("settings", "configurações").to_string(),
        sections: section_names().iter().map(|s| s.to_string()).collect(),
        selected: sec,
    });
    let controls = ControlsScreen::new();
    let view = View {
        sec,
        sel: 0,
        core_status: &CoreStatus::Idle,
        rename_status: None,
        controls: Some((&controls, plat)),
    };
    cab.set_close_button(true);
    cab.capture_settings(BG, |d| draw_section(d, cfg, &view), path)
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoulders_walk_every_section_and_wrap() {
        let n = section_names().len();
        // RB passa por todas as seções e volta ao começo.
        let mut seen = vec![SEC_CONTROLES];
        let mut sec = SEC_CONTROLES;
        for _ in 0..n {
            sec = step_section(sec, true);
            seen.push(sec);
        }
        assert_eq!(seen.last(), Some(&SEC_CONTROLES));
        for want in [
            SEC_CONTROLES,
            SEC_JOGO,
            SEC_IMAGEM,
            SEC_ESTANTE,
            SEC_SISTEMA,
        ] {
            assert!(seen.contains(&want), "seção {want} inalcançável");
        }
        // LB é o inverso, com volta no início.
        assert_eq!(step_section(SEC_CONTROLES, false), n - 1);
        assert_eq!(step_section(step_section(SEC_JOGO, true), false), SEC_JOGO);
    }

    use crate::config::tests::defaults;
    use crate::config::{BadContact, LangOpt, ShelfTheme};

    #[test]
    fn row_counts_match_each_section() {
        assert_eq!(row_count(SEC_CONTROLES), controls_screen::ROWS);
        assert_eq!(row_count(SEC_JOGO), 3);
        assert_eq!(row_count(SEC_IMAGEM), 7);
        assert_eq!(row_count(SEC_ESTANTE), 3);
        assert_eq!(row_count(SEC_SISTEMA), 3);
        assert_eq!(row_count(section_names().len()), 0, "seção inexistente");
    }

    #[test]
    fn row_at_hits_rows_and_misses_outside_them() {
        for sec in [SEC_JOGO, SEC_IMAGEM, SEC_ESTANTE, SEC_SISTEMA] {
            let n = row_count(sec);
            assert_eq!(row_at(sec, LIST_TOP - 1), None, "acima da lista");
            assert_eq!(row_at(sec, 0), None);
            assert_eq!(row_at(sec, LIST_TOP), Some(0));
            assert_eq!(row_at(sec, LIST_TOP + ROW_H - 1), Some(0));
            assert_eq!(row_at(sec, LIST_TOP + ROW_H), Some(1));
            let last = LIST_TOP + ROW_H * (n as i32 - 1);
            assert_eq!(row_at(sec, last + ROW_H / 2), Some(n - 1));
            assert_eq!(row_at(sec, last + ROW_H), None, "abaixo da última");
        }
    }

    #[test]
    fn value_names_are_distinct_per_option() {
        let all_distinct = |v: &[&str]| {
            let mut s = v.to_vec();
            s.sort();
            s.dedup();
            s.len() == v.len() && v.iter().all(|x| !x.is_empty())
        };
        assert!(all_distinct(&[
            bad_contact_name(BadContact::Off),
            bad_contact_name(BadContact::Rare),
            bad_contact_name(BadContact::Nineties),
        ]));
        assert!(all_distinct(&[
            shelf_theme_name(ShelfTheme::Wood),
            shelf_theme_name(ShelfTheme::Metal),
            shelf_theme_name(ShelfTheme::HiFi),
            shelf_theme_name(ShelfTheme::Memphis),
            shelf_theme_name(ShelfTheme::Arcade),
        ]));
        assert!(all_distinct(&[
            lang_value_name(LangOpt::En),
            lang_value_name(LangOpt::Pt)
        ]));
        // "Português (Brasil)" é nome próprio: igual nos dois idiomas.
        assert_eq!(lang_value_name(LangOpt::Pt), "Português (Brasil)");
        assert!(all_distinct(&section_names()));
    }

    #[test]
    fn core_row_label_reports_progress_and_outcome() {
        let half = core_row_label(&CoreStatus::Downloading {
            downloaded: 1_572_864,
            total: Some(3 * 1_048_576),
        });
        assert!(half.contains("1.5/3.0 MB"), "{half}");
        let unknown = core_row_label(&CoreStatus::Downloading {
            downloaded: 0,
            total: None,
        });
        assert!(
            unknown.contains("0.0 MB") && !unknown.contains('/'),
            "{unknown}"
        );
        let failed = core_row_label(&CoreStatus::Failed("sem rede".into()));
        assert!(failed.ends_with("sem rede"), "{failed}");
        assert_ne!(core_row_label(&CoreStatus::Done), failed);
    }

    #[test]
    fn core_download_never_starts_twice() {
        let mut status = CoreStatus::Downloading {
            downloaded: 10,
            total: Some(20),
        };
        let mut worker = None;
        start_core_download(&mut status, &mut worker);
        assert!(worker.is_none());
        assert!(matches!(
            status,
            CoreStatus::Downloading {
                downloaded: 10,
                total: Some(20)
            }
        ));
    }

    #[test]
    fn activate_routes_each_row_to_its_action() {
        let mut cfg = defaults();
        assert_eq!(
            activate_cfg(&mut cfg, SEC_ESTANTE, 2),
            RowAction::RenameRoms
        );
        assert_eq!(
            activate_cfg(&mut cfg, SEC_SISTEMA, 0),
            RowAction::CoreDownload
        );
        // Nenhuma dessas mexeu no cfg.
        assert_eq!(cfg.to_toml(), defaults().to_toml());
        // A seção de controles tem tela própria: aqui é no-op.
        assert_eq!(
            activate_cfg(&mut cfg, SEC_CONTROLES, 0),
            RowAction::Cfg(RowEffect::None)
        );
        assert_eq!(cfg.to_toml(), defaults().to_toml());
    }

    #[test]
    fn activate_toggles_flip_and_flip_back() {
        type Toggle = (usize, usize, fn(&Config) -> bool);
        let cases: &[Toggle] = &[
            (SEC_JOGO, 1, |c| c.blow_mic),
            (SEC_JOGO, 2, |c| c.cheat_genius),
            (SEC_ESTANTE, 1, |c| c.night_pick),
            (SEC_SISTEMA, 1, |c| c.check_updates_on_start),
            (SEC_IMAGEM, 0, |c| c.fullscreen),
            (SEC_IMAGEM, 1, |c| c.tv_speaker),
            (SEC_IMAGEM, 2, |c| c.hiss_on_static),
            (SEC_IMAGEM, 3, |c| c.flyback_whine),
            (SEC_IMAGEM, 4, |c| c.burn_in),
        ];
        for &(sec, row, get) in cases {
            let mut cfg = defaults();
            let before = get(&cfg);
            activate_cfg(&mut cfg, sec, row);
            assert_ne!(get(&cfg), before, "seção {sec}, linha {row}");
            activate_cfg(&mut cfg, sec, row);
            assert_eq!(get(&cfg), before, "seção {sec}, linha {row} volta");
            // O mesmo toggle pelas setas, para os dois lados.
            adjust_cfg(&mut cfg, sec, row, true);
            assert_ne!(get(&cfg), before);
            adjust_cfg(&mut cfg, sec, row, false);
            assert_eq!(get(&cfg), before);
        }
    }

    #[test]
    fn picture_rows_report_what_the_cabinet_must_hear() {
        let mut cfg = defaults();
        assert_eq!(flip_picture_cfg(&mut cfg, 0), RowEffect::Fullscreen);
        assert_eq!(flip_picture_cfg(&mut cfg, 2), RowEffect::Hiss);
        for row in [1, 3, 4, 5, 6] {
            assert_eq!(
                flip_picture_cfg(&mut cfg, row),
                RowEffect::Tv,
                "linha {row}"
            );
        }
        let snapshot = cfg.to_toml();
        assert_eq!(flip_picture_cfg(&mut cfg, 7), RowEffect::None);
        assert_eq!(cfg.to_toml(), snapshot, "linha fora da seção não muda nada");
    }

    #[test]
    fn arrows_step_multi_value_rows_both_ways() {
        let mut cfg = defaults();
        let start = cfg.bad_contact;
        assert_eq!(adjust_cfg(&mut cfg, SEC_JOGO, 0, true), RowEffect::None);
        assert_eq!(cfg.bad_contact, start.cycle());
        adjust_cfg(&mut cfg, SEC_JOGO, 0, false);
        assert_eq!(cfg.bad_contact, start);
        adjust_cfg(&mut cfg, SEC_JOGO, 0, false);
        assert_eq!(cfg.bad_contact, start.cycle_back());

        let look = cfg.screen_look;
        assert_eq!(adjust_cfg(&mut cfg, SEC_IMAGEM, 5, true), RowEffect::Tv);
        assert_eq!(cfg.screen_look, look.cycle());
        assert_eq!(adjust_cfg(&mut cfg, SEC_IMAGEM, 5, false), RowEffect::Tv);
        assert_eq!(cfg.screen_look, look);

        let lines = cfg.screen_lines;
        assert_eq!(adjust_cfg(&mut cfg, SEC_IMAGEM, 6, false), RowEffect::Tv);
        assert_eq!(cfg.screen_lines, lines.cycle_back());
        adjust_cfg(&mut cfg, SEC_IMAGEM, 6, true);
        assert_eq!(cfg.screen_lines, lines);

        let theme = cfg.shelf_theme;
        adjust_cfg(&mut cfg, SEC_ESTANTE, 0, true);
        assert_eq!(cfg.shelf_theme, theme.cycle());
        assert_eq!(
            activate_cfg(&mut cfg, SEC_ESTANTE, 0),
            RowAction::Cfg(RowEffect::None)
        );
        assert_eq!(cfg.shelf_theme, theme.cycle().cycle());
    }

    #[test]
    fn language_row_cycles_and_asks_for_a_live_switch() {
        let mut cfg = defaults();
        assert_eq!(cfg.lang, LangOpt::En);
        assert_eq!(adjust_cfg(&mut cfg, SEC_SISTEMA, 2, true), RowEffect::Lang);
        assert_eq!(cfg.lang, LangOpt::Pt);
        assert_eq!(
            activate_cfg(&mut cfg, SEC_SISTEMA, 2),
            RowAction::Cfg(RowEffect::Lang)
        );
        assert_eq!(cfg.lang, LangOpt::En);
    }

    #[test]
    fn rows_without_a_horizontal_feel_ignore_the_arrows() {
        let mut cfg = defaults();
        let snapshot = cfg.to_toml();
        for (sec, row) in [
            (SEC_ESTANTE, 2),
            (SEC_SISTEMA, 0),
            (SEC_CONTROLES, 0),
            (99, 0),
        ] {
            for right in [true, false] {
                assert_eq!(adjust_cfg(&mut cfg, sec, row, right), RowEffect::None);
            }
        }
        assert_eq!(cfg.to_toml(), snapshot);
    }
}
