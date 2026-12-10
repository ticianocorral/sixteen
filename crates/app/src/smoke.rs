//! `sixteen --smoke`: o teste de fumaça dos pacotes de release.
//!
//! A 1.8.1 corrigiu um bug que só existia dentro do AppImage — o binário
//! solto funcionava, o pacote não. Este modo existe para o workflow de
//! release abrir cada pacote final (DMG, zip, AppImage, Flatpak) e provar
//! que ele sobe antes de publicar: inicia o SDL, abre a janela do gabinete,
//! carrega o núcleo snes9x, roda a ROM de exemplo embutida
//! ([`crate::devmenu::DEMO_ROM`]) pelo mesmo laço de jogo do app
//! ([`run_game`]) por N quadros, grava o último quadro composto e sai com 0.
//! Qualquer falha no caminho sai com código ≠ 0.
//!
//! Feito para rodar sem tela: `SDL_VIDEODRIVER=dummy` (e, sem placa de som,
//! `SDL_AUDIODRIVER=dummy` — de todo modo o jogo segue mudo se o áudio não
//! abrir). Nada toca a raiz de dados do jogador: config de fábrica, saves e
//! notas numa pasta temporária apagada no fim. O núcleo não vem no pacote
//! (licença não comercial, ver THIRD-PARTY-NOTICES.md) — chega por
//! `--core`/`$SIXTEEN_CORE` ou pelo `core/` da raiz de dados.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use sixteen_platform::Platform;

use crate::config::Config;
use crate::runner::{run_game, GameExit, GameSpec};

/// Quadros emulados por padrão: ~2 s a 60 Hz — o bastante para a ROM sair
/// do boot e o laço passar por vídeo, áudio e input várias vezes.
pub const DEFAULT_FRAMES: u32 = 120;

/// Roda o teste. `Ok` só se o núcleo carregou, a ROM rodou `frames`
/// quadros de verdade e o quadro final foi gravado.
pub fn run(core: &Path, frames: u32) -> Result<()> {
    if frames == 0 {
        bail!("--smoke-frames precisa ser ≥ 1");
    }
    if !core.is_file() {
        bail!("smoke: núcleo não encontrado em {}", core.display());
    }
    let work = std::env::temp_dir().join(format!("sixteen-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&work).with_context(|| format!("smoke: criando {}", work.display()))?;
    let result = run_in(&work, core, frames);
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn run_in(work: &Path, core: &Path, frames: u32) -> Result<()> {
    let rom = work.join(crate::devmenu::DEMO_ROM_NAME);
    std::fs::write(&rom, crate::devmenu::DEMO_ROM)
        .with_context(|| format!("smoke: gravando {}", rom.display()))?;
    let saves = work.join("saves");
    let notes = work.join("notes");
    std::fs::create_dir_all(&saves)?;
    std::fs::create_dir_all(&notes)?;
    let shot: PathBuf = work.join("smoke.bmp");

    let mut cfg = Config::defaults();
    // Janela, não tela cheia: o driver dummy não tem modo de vídeo a trocar.
    cfg.fullscreen = false;
    sixteen_platform::tr::set_lang(Some(cfg.lang.tr_lang()));

    let mut plat = Platform::new().map_err(|e| anyhow!("smoke: SDL não iniciou: {e}"))?;
    let mut cab = plat
        .create_cabinet("SixteeN", 1280, 800, false)
        .map_err(|e| anyhow!("smoke: janela não abriu: {e}"))?;

    let spec = GameSpec {
        core: core.to_path_buf(),
        rom,
        system_dir: saves.clone(),
        save_dir: saves,
        notes_dir: notes,
        shot: Some((shot.clone(), frames)),
        logo: None,
        cartridge: None,
        shot_off: false,
        debug_note_capture: false,
        debug_shot_pause: false,
        debug_shot_modal: None,
        debug_cart_anim: None,
        debug_blow: None,
    };
    match run_game(&mut plat, &mut cab, &spec, &cfg)? {
        GameExit::Quit => {}
        GameExit::Ejected { .. } => bail!("smoke: o jogo saiu por eject antes dos quadros"),
    }

    // O `--shot` só grava ao atingir `frames` quadros emulados; janela
    // fechada no meio também volta `Quit`, mas sem arquivo.
    let len = std::fs::metadata(&shot)
        .map(|m| m.len())
        .map_err(|_| anyhow!("smoke: o laço terminou antes de {frames} quadros"))?;
    if len == 0 {
        bail!("smoke: quadro final vazio");
    }
    Ok(())
}
