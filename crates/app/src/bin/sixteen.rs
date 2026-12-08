//! The whole thing: idle → selector → game → idle → …, in one process, no
//! shell glue, no installation. Portable: `roms/`, `core/`, `assets/`,
//! `saves/`, `notes/` and a `config/` folder (sixteen.cfg, nointro.dat,
//! library.json, hashcache.json) all live in one root (see
//! `sixteen_app::dirs`) — next to the executable on Windows/Linux,
//! `~/Documents/SixteeN` on macOS — drop ROMs in `roms/` and go.
//!
//! The idle screen (TV off, "Inserir cartucho"/"Configurações" in place of
//! the logo) is the app's home: it's what you see at startup, after backing
//! out of the shelf, and after ejecting a game — only closing the window
//! ends the app. Nothing here uses the keyboard (plan revision:
//! mouse/gamepad only) — in a game, the panel's Power button powers off
//! (state, saves, TV to snow) and back on again, and Eject only takes once
//! off, landing back on the idle screen (plan §3.3). "Configurações" (idle
//! screen or shelf) opens settings (controls, run-ahead, fullscreen, snes9x
//! core download/update) — see `sixteen_app::settings`.
//!
//! Usage:
//!   sixteen [--core path/to/snes9x_libretro.{dylib,so,dll}]
//!             [--config sixteen.cfg] [--save-dir DIR] [--system-dir DIR]
//!             [--order shelf|name]
//!
//! No `--core`/`$SIXTEEN_CORE`? Looks for one already downloaded into
//! `core/` (see the settings screen, "Núcleo") — not included in the app
//! itself, non-commercial snes9x license (see THIRD-PARTY-NOTICES.md).

// GUI app: sem a janela de console do Windows na inicialização (só no
// release — no dev o terminal continua mostrando os logs do env_logger).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use anyhow::{anyhow, Context, Result};
use sixteen_app::album;
use sixteen_app::config::Config;
use sixteen_app::core_update;
use sixteen_app::idle::{self, IdleExit};
use sixteen_app::runner::{run_game, GameExit, GameSpec};
use sixteen_app::settings;
use sixteen_app::shelf::{self, Pick, ShelfOpts};
use sixteen_app::update_check::{self, UpdateNotice};
use sixteen_domain::{Catalog, NoIntroDat, Order};
use sixteen_platform::{Cabinet, MenuMode, MenuNav, Platform, RaStatus, Screen};

struct Args {
    /// Explicit override; `None` means "look in `core/` at launch, and again
    /// each time a game is picked" (the settings screen may have just
    /// downloaded one).
    core: Option<PathBuf>,
    config: Option<PathBuf>,
    save_dir: PathBuf,
    system_dir: PathBuf,
    notes_dir: PathBuf,
    order: Order,
    /// Headless: render one settings screen ("main"|"controls") to `--shot`
    /// and exit, instead of starting the shelf (dev/testing).
    debug_settings: Option<String>,
    /// Headless: render the idle screen to `--shot` and exit (dev/testing) —
    /// shows the first-run setup screen when the core or the DAT is missing.
    debug_idle: bool,
    shot: Option<PathBuf>,
    /// `--smoke`: o teste de fumaça dos pacotes de release (ver
    /// `sixteen_app::smoke`) — `Some(quadros)`.
    smoke: Option<u32>,
}

fn default_core_path() -> Option<PathBuf> {
    let p = sixteen_app::dirs::core_dir().join(core_update::core_file_name());
    p.is_file().then_some(p)
}

fn parse_args() -> Result<Args> {
    let mut core = std::env::var_os("SIXTEEN_CORE").map(PathBuf::from);
    let mut config = None;
    let mut save_dir = None;
    let mut system_dir = None;
    let mut notes_dir = None;
    let mut order = Order::Shelf;
    let mut debug_settings = None;
    let mut debug_idle = false;
    let mut shot = None;
    let mut smoke = false;
    let mut smoke_frames = sixteen_app::smoke::DEFAULT_FRAMES;

    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| anyhow!("{a} needs a value"));
        match a.as_str() {
            "--core" => core = Some(val()?.into()),
            "--config" => config = Some(val()?.into()),
            "--save-dir" => save_dir = Some(val()?.into()),
            "--system-dir" => system_dir = Some(val()?.into()),
            "--notes-dir" => notes_dir = Some(val()?.into()),
            "--debug-settings" => debug_settings = Some(val()?),
            "--debug-idle-shot" => debug_idle = true,
            "--shot" => shot = Some(val()?.into()),
            "--smoke" => smoke = true,
            "--smoke-frames" => {
                smoke_frames = val()?
                    .parse()
                    .map_err(|_| anyhow!("--smoke-frames wants a number"))?
            }
            "--order" => {
                order = match val()?.as_str() {
                    "name" => Order::Name,
                    "shelf" => Order::Shelf,
                    other => anyhow::bail!("--order wants shelf|name, got {other:?}"),
                }
            }
            "-h" | "--help" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            other => anyhow::bail!("unexpected argument: {other}"),
        }
    }

    let save_dir = save_dir.unwrap_or_else(sixteen_app::dirs::saves_dir);
    let system_dir = system_dir.unwrap_or_else(|| save_dir.clone());
    let notes_dir = notes_dir.unwrap_or_else(sixteen_app::dirs::notes_dir);
    Ok(Args {
        core,
        config,
        save_dir,
        system_dir,
        notes_dir,
        order,
        debug_settings,
        debug_idle,
        shot,
        smoke: smoke.then_some(smoke_frames),
    })
}

const HELP: &str = "sixteen [--core <lib>] [--config sixteen.cfg]\n\
       [--save-dir DIR] [--system-dir DIR] [--notes-dir DIR]\n\
       [--order shelf|name] \n\
       [--debug-settings main|controls --shot out.bmp]\n\
       [--smoke [--smoke-frames N]]\n\
\n\
Idle (TV off) → selector → game → idle, one process. Mouse/gamepad only —\n\
no keyboard shortcut for anything but gameplay input (D-pad/buttons). The\n\
idle screen's \"Inserir cartucho\" opens the shelf; it's what you land on at\n\
startup, after backing out of the shelf, and after ejecting a game. In a\n\
game, the panel's Power button powers off (saves, TV to snow) and back on\n\
again; Eject only takes once off, back to idle.\n\
\"Configurações\" (idle screen or shelf) opens settings (controls, núcleo\n\
snes9x, run-ahead, fullscreen, checar atualizações ao abrir) — saved\n\
straight to sixteen.cfg. Window-close on the idle screen, or closing a\n\
game window, ends the app — no ceremony there.\n\
\n\
The cabinet's nameplate shows the app's own version and, once a core is\n\
loaded, snes9x's. Unless turned off in settings, startup also checks\n\
GitHub for a newer release and the buildbot for a fresher snes9x core —\n\
when either finds something, a green dot lights up in the nameplate next\n\
to that version (silently skipped on any network hiccup, never a hard\n\
failure). First run without the snes9x core or nointro.dat? The idle\n\
screen opens on a setup page inside the TV, one download button each.\n\
\n\
Portable: roms/, core/, assets/ (cover/logo art, matched by ROM file name),\n\
saves/, notes/, sixteen.cfg, library.json all live in one root — next to\n\
this executable on Windows/Linux, ~/Documents/SixteeN on macOS.\n\
Drop ROMs into roms/ and go; no --core/$SIXTEEN_CORE? Use\n\
the settings screen's \"Núcleo\" to download snes9x automatically, or drop\n\
it into core/ by hand (not included — non-commercial license, see\n\
THIRD-PARTY-NOTICES.md). An optional nointro.dat at the root gives games\n\
their canonical No-Intro name.\n\
\n\
--smoke: release-package check. Boots SDL, the cabinet window and the core,\n\
runs the built-in demo ROM for N frames (default 120) through the real game\n\
loop and exits 0 — non-zero on any failure. Factory config, saves in a temp\n\
dir; the player's data root is never touched. Meant for CI with\n\
SDL_VIDEODRIVER=dummy (and SDL_AUDIODRIVER=dummy); needs a core via\n\
--core, $SIXTEEN_CORE or core/.";

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    install_panic_hook();
    let args = parse_args()?;
    // Smoke test dos pacotes de release: antes de qualquer migração, update
    // pendente ou pasta criada na raiz de dados — só sobe, joga e sai.
    if let Some(frames) = args.smoke {
        let core = args
            .core
            .clone()
            .or_else(default_core_path)
            .ok_or_else(|| {
                anyhow!("--smoke: no core — pass --core, set $SIXTEEN_CORE or put it in core/")
            })?;
        sixteen_app::smoke::run(&core, frames)?;
        println!("smoke ok: {frames} frames with {}", core.display());
        return Ok(());
    }
    // O app mudou de nome (SNES Xperience → SixteeN) — a raiz de dados e o
    // cfg seguem primeiro, antes de qualquer leitura/criação nos caminhos
    // novos (criar pasta bloquearia o rename da raiz).
    sixteen_app::dirs::migrate_renamed_root();
    // A pasta de updates mudou de lugar (plan revision 1.1.5) — o pacote
    // pendente que ficou em saves/update/ precisa estar no caminho novo
    // antes de o apply olhar pra ele.
    migrate_update_out_of_saves();
    // O "será atualizado ao reiniciar" (plan revision): um update baixado
    // pela tela do app vale aqui — substitui o binário/bundle antes de
    // qualquer SDL. Melhor-esforço; falha loga e segue com o atual.
    sixteen_app::update_check::apply_pending_update();

    for dir in [
        sixteen_app::dirs::roms_dir(),
        sixteen_app::dirs::core_dir(),
        sixteen_app::dirs::assets_dir().join("logo"),
        sixteen_app::dirs::assets_dir().join("cover"),
        sixteen_app::dirs::assets_dir().join("cartridge"),
        sixteen_app::dirs::assets_dir().join("backcover"),
        sixteen_app::dirs::assets_dir().join("manual"),
        args.save_dir.clone(),
        args.notes_dir.clone(),
        sixteen_app::dirs::retroachievements_dir(),
        sixteen_app::dirs::config_dir(),
    ] {
        let _ = std::fs::create_dir_all(&dir);
    }
    // Artes de exemplo (mocks embutidos) nas pastas de arte — molde pro
    // jogador; arquivo já existente nunca é tocado.
    sixteen_app::exemplo::seed(&sixteen_app::dirs::assets_dir());
    migrate_old_data();

    let mut cfg = Config::load(args.config.as_deref())?;
    if let Some(p) = &cfg.source {
        log::info!("config: {}", p.display());
    }
    // The settings screen's language choice (config `lang = en|pt`, English
    // by default) — applied before any draw, and again live on every
    // settings change.
    sixteen_platform::tr::set_lang(Some(cfg.lang.tr_lang()));

    // Re-run whenever the player hits "Atualizar" on the shelf (plan
    // revision) — a fresh scan of roms/ merged with the same persisted
    // sidecar, no app restart needed. The DAT is re-read each time too, so
    // a first-run download (setup screen) counts without restarting.
    let open_catalog = || {
        let dat = NoIntroDat::load(&sixteen_app::dirs::nointro_dat_path());
        if let Err(e) = &dat {
            log::info!("no-intro DAT not loaded ({e}) — using internal/file names");
        }
        Catalog::open(
            &sixteen_app::dirs::roms_dir(),
            &sixteen_app::dirs::library_path(),
            dat.ok().as_ref(),
        )
    };
    let mut catalog = open_catalog().with_context(|| "opening the catalog")?;
    log::info!("{} rom(s) in roms/", catalog.counts()?);

    let mut plat = Platform::new().map_err(|e| anyhow!(e.to_string()))?;
    plat.set_pad_map(0, cfg.padmap.clone());
    plat.set_pad_map(1, cfg.padmap2.clone());
    // One window for the whole session — shelf and game both draw into it.
    let mut cab = plat
        .create_cabinet("SixteeN", 1280, 800, cfg.fullscreen)
        .map_err(|e| anyhow!(e.to_string()))?;
    // The ambient static hiss (opt-in, settings "vídeo") — gate applied once
    // here and live on every settings toggle after.
    cab.set_static_hiss(cfg.hiss_on_static);
    // A TV e o quarto: som, flyback, burn-in, luz e o menu de imagem.
    sixteen_app::apply_tv_settings(&cfg, &mut cab);
    // RetroAchievements, uma vez para todas as telas (início, estante, jogo):
    // a logo oficial (favicon embutido) do badge e o badge em si — conta
    // configurada = "RA ATIVADO" no queixo do que for que a tela esteja na TV.
    if let Ok(icon) = image::load_from_memory(sixteen_app::RA_ICON_PNG) {
        let icon = icon.to_rgba8();
        cab.set_image(
            sixteen_platform::RA_LOGO_IMG,
            icon.width(),
            icon.height(),
            icon.as_raw(),
        );
    }
    // O RA exige a conta conectada (senha na tela de configurações): sem o
    // token Connect não há lógica das conquistas nem envio — só metadados.
    // Reavaliado a cada volta das configurações: o login acontece com o app
    // aberto, e selo/estante têm que religar na hora (sem reiniciar).
    let mut shelf_opts = ShelfOpts {
        order: args.order,
        max_frames: None,
        shot: None,
        fade_in: None,
        preset_filter: None,
        ra: None,
        theme: Default::default(),
        night_pick: false,
    };
    refresh_ra(&cfg, &mut cab, &mut shelf_opts);

    // Headless self-check: render one settings screen and exit.
    if let (Some(screen), Some(path)) = (&args.debug_settings, &args.shot) {
        settings::capture_preview(&plat, &mut cab, &cfg, screen, path)?;
        log::info!("wrote {} (settings preview: {screen})", path.display());
        return Ok(());
    }
    if let (true, Some(path)) = (args.debug_idle, &args.shot) {
        let core_path = args.core.clone().or_else(default_core_path);
        cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
        idle::capture_preview(
            &mut cab,
            idle::RESTING_STATIC,
            core_path.is_some(),
            sixteen_app::dat_update::dat_installed(),
            path,
        )?;
        log::info!("wrote {} (idle preview)", path.display());
        return Ok(());
    }

    let mut idle_static = idle::RESTING_STATIC;
    let mut core_path = args.core.clone().or_else(default_core_path);
    cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));

    // Startup update checks (plan revision: "verificar se tem update... e se
    // o snes9x esta atualizado" — later revision: not a modal anymore, the
    // result lights the green dots in the nameplate), opt-out in settings —
    // network calls, so they run on their own thread; `idle::run` drains
    // the result whenever it's ready.
    let mut update_rx: Option<Receiver<UpdateNotice>> = None;
    if cfg.check_updates_on_start {
        let (tx, rx) = mpsc::channel();
        let core_dir = sixteen_app::dirs::core_dir();
        let app_version = env!("CARGO_PKG_VERSION").to_string();
        std::thread::spawn(move || update_check::check(core_dir, app_version, tx));
        update_rx = Some(rx);
    }

    'app: loop {
        // O código Konami (↑↑↓↓←→←→BA) só é escutado na tela inicial — o
        // watcher liga aqui e desliga ao sair dela, para que navegar com
        // d-pad na estante/configurações nunca engula um Back/Confirm nem
        // complete a sequência por acidente (plan revision: devmode ultra
        // secreto). Em memória, nunca persistido.
        plat.set_konami_watch(true);
        let exit = idle::run(
            &mut plat,
            &mut cab,
            idle_static,
            &mut update_rx,
            core_path.is_some(),
            sixteen_app::dat_update::dat_installed(),
            catalog.counts().unwrap_or(0),
        )?;
        plat.set_konami_watch(false);
        // The idle screen's own "Baixar núcleo" button may have just
        // installed one — re-resolve (cheap when core/ is unchanged) and
        // refresh the nameplate either way.
        core_path = args.core.clone().or_else(default_core_path);
        cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
        match exit {
            IdleExit::Quit => break 'app,
            IdleExit::OpenShelf => shelf_opts.fade_in = Some(idle_static),
            IdleExit::OpenDev => {
                // O menu do devmode (plan revision: "por enquanto criar menu
                // em branco apenas com o botão voltar") — `true` aqui é o
                // fechamento da janela dentro dele, que encerra o app.
                if sixteen_app::devmenu::run(&mut plat, &mut cab)? {
                    break 'app;
                }
                continue 'app;
            }
            IdleExit::OpenSettings => {
                if settings::run(&mut plat, &mut cab, &mut cfg)? {
                    break 'app;
                }
                refresh_ra(&cfg, &mut cab, &mut shelf_opts);
                // A core download may have just finished.
                core_path = args.core.clone().or_else(default_core_path);
                cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
                continue 'app;
            }
        }

        'shelf: loop {
            let (rom, logo, cartridge) =
                match shelf::run(&mut plat, &mut cab, &catalog, &shelf_opts)? {
                    Pick::Quit => break 'app,
                    Pick::Back => {
                        idle_static = idle::RESTING_STATIC;
                        break 'shelf;
                    }
                    Pick::Settings => {
                        let quit = settings::run(&mut plat, &mut cab, &mut cfg)?;
                        if quit {
                            break 'app;
                        }
                        refresh_ra(&cfg, &mut cab, &mut shelf_opts);
                        // A core download may have just finished.
                        core_path = args.core.clone().or_else(default_core_path);
                        cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
                        continue;
                    }
                    // "Histórico" (plan revision) — a `Pick::Back` from in
                    // there means "back to the shelf", not all the way to
                    // idle, so it's handled here rather than falling through
                    // to the `Pick::Back` arm above.
                    // "Álbum de prints": mesmo vai-e-volta do histórico — Voltar
                    // de lá cai na estante.
                    Pick::Album => match album::run(&mut plat, &mut cab, &args.notes_dir)? {
                        Pick::Settings => {
                            let quit = settings::run(&mut plat, &mut cab, &mut cfg)?;
                            if quit {
                                break 'app;
                            }
                            refresh_ra(&cfg, &mut cab, &mut shelf_opts);
                            core_path = args.core.clone().or_else(default_core_path);
                            cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
                            continue;
                        }
                        Pick::Quit => break 'app,
                        _ => continue,
                    },
                    Pick::History => match shelf::run_history(&mut plat, &mut cab, &catalog)? {
                        Pick::Play {
                            rom,
                            wheel,
                            cartridge,
                        } => (rom, wheel, cartridge),
                        Pick::Settings => {
                            let quit = settings::run(&mut plat, &mut cab, &mut cfg)?;
                            if quit {
                                break 'app;
                            }
                            refresh_ra(&cfg, &mut cab, &mut shelf_opts);
                            core_path = args.core.clone().or_else(default_core_path);
                            cab.set_nameplate(&core_update::nameplate_text(core_path.as_deref()));
                            continue;
                        }
                        Pick::Quit => break 'app,
                        _ => continue,
                    },
                    Pick::Play {
                        rom,
                        wheel,
                        cartridge,
                    } => (rom, wheel, cartridge),
                    // "Atualizar" (plan revision) — rescan roms/ and come
                    // straight back to the shelf with the fresh catalog.
                    Pick::Refresh => {
                        catalog = open_catalog().with_context(|| "refreshing the catalog")?;
                        log::info!("{} rom(s) in roms/", catalog.counts()?);
                        continue;
                    }
                };
            shelf_opts.fade_in = None; // consumed

            let Some(core) = &core_path else {
                if no_core_screen(&mut plat, &mut cab)? {
                    break 'app;
                }
                continue;
            };
            let spec = GameSpec {
                core: core.clone(),
                rom,
                system_dir: args.system_dir.clone(),
                save_dir: args.save_dir.clone(),
                notes_dir: args.notes_dir.clone(),
                shot: None,
                logo,
                cartridge,
                shot_off: false,
                debug_note_capture: false,
                debug_shot_pause: false,
                debug_shot_modal: None,
                debug_cart_anim: None,
                debug_blow: None,
            };
            // Um jogo que não abre (ROM sumiu — microSD tirado no Deck —,
            // ROM corrompida ou recusada pelo núcleo, núcleo estragado, sem
            // saída de áudio) não derruba o app: avisa na tela e volta à
            // tela inicial, que limpa o painel do cartucho.
            plat.set_game_session(true);
            let result = run_game(&mut plat, &mut cab, &spec, &cfg);
            plat.set_game_session(false);
            plat.set_playing(false);
            let outcome = match result {
                Ok(outcome) => outcome,
                Err(e) => {
                    log::error!("o jogo não abriu: {e:#}");
                    let body = format!(
                        "{} — {e:#}",
                        sixteen_platform::tr!(
                            "this cartridge could not be started. check that the rom file \
                             is still there and is a valid snes rom.",
                            "não deu para ligar este cartucho. confira se o arquivo da rom \
                             continua lá e é uma rom de snes válida."
                        )
                    );
                    if message_screen(
                        &mut plat,
                        &mut cab,
                        sixteen_platform::tr!("the game did not start", "o jogo não abriu"),
                        &body,
                    )? {
                        break 'app;
                    }
                    idle_static = idle::RESTING_STATIC;
                    break 'shelf;
                }
            };
            match outcome {
                // The power-off ritual (desligar, snow, wait for eject)
                // already ran inside run_game — the idle screen just eases
                // in over what it left (plan §3.3, "a estante entra por
                // cima" now applies to the idle screen, not the shelf).
                GameExit::Ejected { static_level } => {
                    idle_static = static_level;
                    break 'shelf;
                }
                GameExit::Quit => break 'app,
            }
        }
    }

    // O menu de imagem da TV é ajustado no queixo, fora da tela de
    // configurações: grava aqui, na saída, se mudou.
    if sixteen_app::sync_tv_picture(&mut cfg, &cab) {
        if let Err(e) = cfg.save() {
            log::warn!("salvando o menu de imagem da TV: {e}");
        }
    }
    log::info!("bye");
    Ok(())
}

/// A game was picked but no core is available yet — points at the settings
/// screen instead of crashing the whole app (which used to happen at
/// startup, before there was anything to download a core *from*). Returns
/// `true` if the whole app should quit.
/// (Re)avalia o estado do RA — selo no queixo e credenciais que a estante
/// carrega. Chamado no arranque e a cada volta das configurações: o login
/// por senha acontece com o app aberto, e sem isto o token novo só seria
/// visto no próximo arranque (o RA "sumia" até reiniciar). Leva junto o
/// tema do móvel, trocado na mesma tela.
fn refresh_ra(cfg: &Config, cab: &mut Cabinet, shelf_opts: &mut ShelfOpts) {
    shelf_opts.theme = cfg.shelf_theme;
    shelf_opts.night_pick = cfg.night_pick;
    let on = !cfg.ra_user.is_empty() && cfg.ra_connect.is_some();
    cab.set_ra_status(on.then_some(RaStatus {
        hardcore: cfg.ra_hardcore,
    }));
    shelf_opts.ra = on.then(|| {
        (
            cfg.ra_user.clone(),
            cfg.ra_token.clone(),
            cfg.ra_connect.clone().unwrap_or_default(),
        )
    });
}

fn no_core_screen(plat: &mut Platform, cab: &mut Cabinet) -> Result<bool> {
    message_screen(
        plat,
        cab,
        sixteen_platform::tr!("core not found", "núcleo não encontrado"),
        sixteen_platform::tr!(
            "to play, the console needs the snes9x core: back out and click \
             \"download the snes9x core\" — or get it from settings, or \
             drop the file into core/ yourself.",
            "para jogar, o console precisa do núcleo snes9x: volte à tela \
             inicial e clique em \"Baixar núcleo snes9x\" — ou baixe nas \
             configurações, ou coloque o arquivo em core/ à mão."
        ),
    )
}

/// Uma tela de aviso (título + texto) até o jogador confirmar ou voltar —
/// teclado, mouse ou controle. Devolve `true` se o app inteiro deve sair.
fn message_screen(plat: &mut Platform, cab: &mut Cabinet, title: &str, body: &str) -> Result<bool> {
    let frame = sixteen_app::runner::UI_FRAME;
    let mut next = std::time::Instant::now();
    // Um A/B ainda segurado de antes não fecha o aviso antes de ser lido.
    plat.prime_menu_edges();
    loop {
        // `CaptureKey`: qualquer tecla ou botão do controle volta cru — o
        // aviso fecha com o que estiver na mão (no `Nav` o teclado não chega).
        let m = plat.poll_menu(MenuMode::CaptureKey);
        if m.quit {
            return Ok(true);
        }
        if let Some((x, y)) = m.click {
            let (ox, oy) = cab.window_to_output(x, y);
            if cab.hit_close_button(ox, oy) {
                return Ok(true);
            }
            if cab.hit_minimize_button(ox, oy) {
                cab.minimize();
            } else {
                return Ok(false);
            }
        }
        if m.captured_key.is_some()
            || m.captured_pad.is_some()
            || m.capture_cancelled
            || m.nav
                .iter()
                .any(|n| matches!(n, MenuNav::Confirm | MenuNav::Back))
        {
            return Ok(false);
        }
        let render = |d: &mut Screen| {
            d.text(40, 40, 2, (232, 232, 232), title);
            d.text_wrapped(40, 90, 700, 1, (150, 150, 158), body);
            d.text(
                40,
                d.size().1 as i32 - 40,
                1,
                (150, 150, 158),
                sixteen_platform::tr!("A, B, enter or esc: back", "A, B, enter ou esc: voltar"),
            );
        };
        cab.frame_2d((18, 18, 20), render);
        sixteen_app::runner::pace_ui(&mut next, frame, plat, cab);
    }
}

/// Um panic vai para o log E para `<raiz>/crash.log` (no Game Mode do Steam
/// Deck ninguém vê o stderr): o app que "sumiu" deixa o porquê. O hook
/// padrão roda depois, igual a antes.
fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        log::error!("panic: {info}\n{bt}");
        let path = sixteen_app::dirs::app_root().join("crash.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            use std::io::Write;
            let when = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(
                f,
                "--- SixteeN (unix {when}) v{}\n{info}\n{bt}",
                env!("CARGO_PKG_VERSION")
            );
        }
        default(info);
    }));
}

/// Plan revision: "colocar o update na raiz das pastas do app nao dentro
/// dos saves" — a pasta de pacotes pendentes sai de `saves/update/` e
/// passa a ser `<raiz>/update/`. Move o que estiver pendente (ex.: um dmg
/// baixado e ainda não aplicado), pula dotfiles e remove a pasta antiga se
/// restar vazia. Roda antes do `apply_pending_update`, que olha o caminho
/// novo. Idempotente: destino já existente fica como está, nada é
/// sobrescrito.
fn migrate_update_out_of_saves() {
    let old = sixteen_app::dirs::saves_dir().join("update");
    let new = sixteen_app::dirs::app_root().join("update");
    let Ok(entries) = std::fs::read_dir(&old) else {
        return;
    };
    let _ = std::fs::create_dir_all(&new);
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let dst = new.join(&name);
        if dst.exists() {
            continue;
        }
        match std::fs::rename(entry.path(), &dst) {
            Ok(()) => log::info!("migrado: saves/update/{name} -> update/{name}"),
            Err(e) => log::warn!("migrando saves/update/{name}: {e}"),
        }
    }
    let _ = std::fs::remove_dir(&old); // best-effort — só sai se ficou vazia
}

/// One-time, best-effort copy of real play progress (saves/notebooks) from
/// the pre-portable `~/.local/share/sixteen` location, if the new
/// folders are still empty and the old ones exist. The catalog's play-count
/// history is deliberately NOT migrated (fresh start) — but a save state or
/// SRAM file is actual game progress, worth not losing silently just because
/// the app changed where it looks. macOS/Linux only (old installs on native
/// Windows used `%APPDATA%`, not covered here — lower value to chase).
fn migrate_old_data() {
    if let Some(home) = std::env::var_os("HOME") {
        let old_base = PathBuf::from(home).join(".local/share/sixteen");
        migrate_pairs([
            (old_base.join("saves"), sixteen_app::dirs::saves_dir()),
            (old_base.join("notes"), sixteen_app::dirs::notes_dir()),
        ]);
    }
    migrate_macos_bundle_sibling();
    migrate_ra_out_of_saves();
    migrate_root_files_into_config();
}

/// Plan revision: "criar pasta config e colocar o cfg, o dat, library e o
/// hash" — move `sixteen.cfg`, `nointro.dat`, `library.json` e
/// `hashcache.json` da raiz do app para `config/`. Idempotente: só move
/// quando o destino não existe (um `--config` explícito nunca é tocado —
/// a migração só trata os nomes padrão na raiz). Roda antes do
/// `Config::load` e da abertura do catálogo, que leem os caminhos novos.
fn migrate_root_files_into_config() {
    let config = sixteen_app::dirs::config_dir();
    // (nome na raiz, nome em config/) — o cfg carrega o nome antigo em
    // instalações de antes do rebrand; o novo nome cobre quem já rodou uma
    // build SixteeN sem pasta config/.
    for (src_name, dst_name) in [
        ("xperience.cfg", "sixteen.cfg"),
        ("sixteen.cfg", "sixteen.cfg"),
        ("nointro.dat", "nointro.dat"),
        ("library.json", "library.json"),
        ("hashcache.json", "hashcache.json"),
    ] {
        let src = sixteen_app::dirs::app_root().join(src_name);
        let dst = config.join(dst_name);
        if !src.is_file() || dst.exists() {
            continue;
        }
        match std::fs::rename(&src, &dst) {
            Ok(()) => log::info!("migrado: {src_name} -> config/{dst_name}"),
            Err(e) => log::warn!("migrando {src_name} para config/: {e}"),
        }
    }
}

/// Plan revision: "dados do retroachievements da pasta save devem ficar em
/// uma pasta 'retroachievements' na raiz - pasta save apenas são os saves
/// dos jogos" — move os quatro itens do RA (`ra-cache/`, `ra-earned/`,
/// `ra-progress/`, `ra-pending.jsonl`) de `saves/` para
/// `retroachievements/`. Idempotente: só move quando o destino não existe
/// (dois lados vivos = fica como está; nada do RA é sobrescrito).
fn migrate_ra_out_of_saves() {
    let ra = sixteen_app::dirs::retroachievements_dir();
    let saves = sixteen_app::dirs::saves_dir();
    for item in ["ra-cache", "ra-earned", "ra-progress", "ra-pending.jsonl"] {
        let src = saves.join(item);
        let dst = ra.join(item);
        if !src.exists() || dst.exists() {
            continue;
        }
        match std::fs::rename(&src, &dst) {
            Ok(()) => log::info!("migrado: saves/{item} -> retroachievements/{item}"),
            Err(e) => log::warn!("migrando saves/{item}: {e}"),
        }
    }
}

/// macOS only, and only relevant for the brief window before `dirs::app_root`
/// moved to `~/Documents/SixteeN`: the very first 0.4.0 DMG builds
/// created `roms/`/`core/`/`assets/`/`saves/`/`notes/` next to the `.app`
/// (typically inside `/Applications`, not writable/expected for user data on
/// this platform). If that old layout exists next to the running `.app` and
/// the new Documents folders are still empty, copy it over once.
#[cfg(target_os = "macos")]
fn migrate_macos_bundle_sibling() {
    use std::ffi::OsStr;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let old_root = (|| {
        if dir.file_name() != Some(OsStr::new("MacOS")) {
            return None;
        }
        let contents = dir.parent()?;
        if contents.file_name() != Some(OsStr::new("Contents")) {
            return None;
        }
        let bundle = contents.parent()?;
        if bundle.extension() != Some(OsStr::new("app")) {
            return None;
        }
        bundle.parent().map(Path::to_path_buf)
    })();
    let Some(old_root) = old_root else {
        return; // dev build, not a packaged .app — nothing to migrate
    };
    migrate_pairs([
        (old_root.join("roms"), sixteen_app::dirs::roms_dir()),
        (old_root.join("core"), sixteen_app::dirs::core_dir()),
        (old_root.join("assets"), sixteen_app::dirs::assets_dir()),
        (old_root.join("saves"), sixteen_app::dirs::saves_dir()),
        (old_root.join("notes"), sixteen_app::dirs::notes_dir()),
    ]);
}

#[cfg(not(target_os = "macos"))]
fn migrate_macos_bundle_sibling() {}

fn migrate_pairs<const N: usize>(pairs: [(PathBuf, PathBuf); N]) {
    for (old_dir, new_dir) in pairs {
        if !old_dir.is_dir() {
            continue;
        }
        let new_has_data = std::fs::read_dir(&new_dir)
            .map(|mut it| it.next().is_some())
            .unwrap_or(false);
        if new_has_data {
            continue;
        }
        match copy_dir_all(&old_dir, &new_dir) {
            Ok(()) => log::info!("migrated {} -> {}", old_dir.display(), new_dir.display()),
            Err(e) => log::warn!("migrating {}: {e}", old_dir.display()),
        }
    }
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let dst_path = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_all(&entry.path(), &dst_path)?;
        } else {
            std::fs::copy(entry.path(), &dst_path)?;
        }
    }
    Ok(())
}
