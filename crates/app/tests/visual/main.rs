//! Regressão visual do cabinet e da estante: cada cena renderiza headless
//! pelo mesmo caminho das capturas BMP dos examples (`capture_2d`,
//! `capture_bmp`, `capture_static_bmp`, `capture_shelf`...) e compara com
//! um golden PNG em `tests/visual/golden/`, com tolerância de pixels no
//! estilo do `toHaveScreenshot` do Playwright.
//!
//! Rodar:      cargo test -p sixteen-app --test visual
//! Filtrar:    cargo test -p sixteen-app --test visual -- shelf chin
//! Atualizar:  SIXTEEN_UPDATE_GOLDENS=1 cargo test -p sixteen-app --test visual
//!             (ou `scripts/update-goldens.sh [filtro...]`)
//!
//! Em falha, `target/visual/` guarda `actual/<cena>.png` (o render novo, já
//! no formato do golden), `diff/<cena>.png` (vermelho = pixel fora da
//! tolerância) e `expected/<cena>.png`. O CI sobe essa pasta como artifact.
//!
//! Determinismo: só roda no Linux, com SDL no driver de vídeo `offscreen`,
//! renderer `software` e SIMD desligado (`SDL_CPU_FEATURE_MASK=-all`) — o
//! rasterizador vira C escalar puro, independente de GPU, driver e CPU do
//! runner. HOME/XDG apontam para uma pasta temporária e o idioma é fixo,
//! então nada da máquina de quem roda entra no frame. No macOS e no Windows
//! o teste se declara pulado: renderers diferentes dariam goldens por SO.

// Fora do Linux só o `main` que pula é usado.
#![cfg_attr(not(target_os = "linux"), allow(dead_code, unused_imports))]

mod compare;

#[cfg(target_os = "linux")]
mod scenes;

use std::path::{Path, PathBuf};

use compare::Tolerance;

/// Uma cena: nome (o arquivo do golden), tolerância e a função que
/// escreve o BMP em `out`.
pub struct Scene {
    pub name: &'static str,
    pub tolerance: Tolerance,
    pub render: fn(&mut Ctx, &Path) -> anyhow::Result<()>,
}

/// O que as cenas compartilham: a plataforma SDL (uma só por processo) e a
/// pasta temporária que faz de HOME.
pub struct Ctx {
    pub plat: sixteen_platform::Platform,
    pub home: PathBuf,
}

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn golden_dir() -> PathBuf {
    crate_dir().join("tests/visual/golden")
}

fn report_dir() -> PathBuf {
    // CARGO_TARGET_DIR quando definido; senão o target/ do workspace.
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate_dir().join("../../target"));
    std::fs::canonicalize(&target)
        .unwrap_or(target)
        .join("visual")
}

fn update_mode() -> bool {
    matches!(
        std::env::var("SIXTEEN_UPDATE_GOLDENS").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}

fn save_png(img: &image::RgbImage, path: &Path) -> anyhow::Result<()> {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::ImageEncoder;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    PngEncoder::new_with_quality(file, CompressionType::Best, FilterType::Adaptive).write_image(
        img.as_raw(),
        img.width(),
        img.height(),
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(())
}

enum Verdict {
    Pass(String),
    Updated,
    Fail(String),
}

fn check(ctx: &mut Ctx, scene: &Scene, scratch: &Path, update: bool) -> Verdict {
    let bmp = scratch.join(format!("{}.bmp", scene.name));
    if let Err(e) = (scene.render)(ctx, &bmp) {
        return Verdict::Fail(format!("render falhou: {e:#}"));
    }
    let actual = match image::open(&bmp) {
        Ok(img) => img.to_rgb8(),
        Err(e) => return Verdict::Fail(format!("BMP ilegível ({}): {e}", bmp.display())),
    };
    let golden = golden_dir().join(format!("{}.png", scene.name));
    let reports = report_dir();
    let actual_png = reports.join("actual").join(format!("{}.png", scene.name));

    if update {
        return match save_png(&actual, &golden) {
            Ok(()) => Verdict::Updated,
            Err(e) => Verdict::Fail(format!("não gravou o golden: {e:#}")),
        };
    }
    let expected = match image::open(&golden) {
        Ok(img) => img.to_rgb8(),
        Err(_) => {
            let _ = save_png(&actual, &actual_png);
            return Verdict::Fail(format!(
                "sem golden em {} — render novo em {}; rode com SIXTEEN_UPDATE_GOLDENS=1",
                golden.display(),
                actual_png.display()
            ));
        }
    };
    match compare::compare(&expected, &actual, scene.tolerance) {
        Err(msg) => {
            let _ = save_png(&actual, &actual_png);
            Verdict::Fail(msg)
        }
        Ok(o) => {
            let summary = format!(
                "{} px diferentes ({:.4}%, limite {} px), maior delta de canal {}",
                o.diff_pixels,
                o.ratio() * 100.0,
                o.allowed,
                o.max_channel_delta
            );
            if o.passed() {
                Verdict::Pass(summary)
            } else {
                let _ = save_png(&actual, &actual_png);
                let _ = save_png(
                    &expected,
                    &reports.join("expected").join(format!("{}.png", scene.name)),
                );
                let _ = save_png(
                    &o.diff_image,
                    &reports.join("diff").join(format!("{}.png", scene.name)),
                );
                Verdict::Fail(format!("{summary} — veja {}", reports.display()))
            }
        }
    }
}

fn main() {
    if !cfg!(target_os = "linux") {
        println!(
            "visual: pulado (goldens só são determinísticos no Linux com o renderer software)"
        );
        return;
    }
    // Filtros posicionais (substrings do nome da cena); flags do libtest
    // repassadas pelo `cargo test` são ignoradas.
    let filters: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .collect();
    let update = update_mode();
    std::process::exit(run(&filters, update));
}

#[cfg(not(target_os = "linux"))]
fn run(_: &[String], _: bool) -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn run(filters: &[String], update: bool) -> i32 {
    let scratch = std::env::temp_dir().join(format!("sixteen-visual-{}", std::process::id()));
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).expect("pasta temporária");
    scenes::pin_environment(&home);

    let plat = match sixteen_platform::Platform::new() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("visual: SDL não iniciou: {e}");
            return 1;
        }
    };
    let mut ctx = Ctx { plat, home };

    let all = scenes::all();
    let picked: Vec<&Scene> = all
        .iter()
        .filter(|s| filters.is_empty() || filters.iter().any(|f| s.name.contains(f.as_str())))
        .collect();
    if picked.is_empty() {
        eprintln!("visual: nenhuma cena casa com {filters:?}");
        return 1;
    }

    let _ = std::fs::remove_dir_all(report_dir());
    println!(
        "\nrunning {} visual scenes{}",
        picked.len(),
        if update { " (atualizando goldens)" } else { "" }
    );
    let mut failed = Vec::new();
    for scene in &picked {
        match check(&mut ctx, scene, &scratch, update) {
            Verdict::Pass(s) => println!("visual {} ... ok ({s})", scene.name),
            Verdict::Updated => println!("visual {} ... golden atualizado", scene.name),
            Verdict::Fail(s) => {
                println!("visual {} ... FALHOU: {s}", scene.name);
                failed.push(scene.name);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);

    if failed.is_empty() {
        println!("\nvisual: {} cenas ok\n", picked.len());
        0
    } else {
        println!(
            "\nvisual: {} de {} cenas falharam: {}\n\
             Se a mudança é intencional, atualize os goldens:\n  \
             SIXTEEN_UPDATE_GOLDENS=1 cargo test -p sixteen-app --test visual -- {}\n\
             (sem Linux à mão: baixe o artifact `visual-diff` do CI e copie\n  \
             actual/*.png para crates/app/tests/visual/golden/)\n",
            failed.len(),
            picked.len(),
            failed.join(", "),
            failed.join(" ")
        );
        1
    }
}
