//! Comparação de imagens no estilo do `toHaveScreenshot` do Playwright:
//! um pixel conta como diferente quando algum canal RGB muda mais que
//! `threshold`, e a cena só falha quando os pixels diferentes passam de
//! `max_diff_pixel_ratio` da imagem (ou de `max_diff_pixels`, o que for
//! maior). Tamanhos diferentes falham sempre.

use image::{Rgb, RgbImage};

/// Tolerância de uma cena. O render headless é bit a bit determinístico
/// (ver `main.rs`), então o padrão é apertado: absorve ruído de
/// arredondamento (delta pequeno de canal, um punhado de pixels de
/// antialias) e ainda pega a troca de UMA letra de texto (~25 px).
#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    /// Diferença máxima por canal (0–255) para o pixel ainda contar como igual.
    pub threshold: u8,
    /// Fração máxima de pixels diferentes (0.0–1.0).
    pub max_diff_pixel_ratio: f64,
    /// Piso absoluto de pixels diferentes tolerados.
    pub max_diff_pixels: u64,
}

impl Default for Tolerance {
    fn default() -> Self {
        Self {
            threshold: 16,
            max_diff_pixel_ratio: 0.0,
            max_diff_pixels: 10,
        }
    }
}

pub struct Outcome {
    pub diff_pixels: u64,
    pub total_pixels: u64,
    pub max_channel_delta: u8,
    pub allowed: u64,
    /// Cópia esmaecida do golden com os pixels diferentes em vermelho.
    pub diff_image: RgbImage,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.diff_pixels <= self.allowed
    }

    pub fn ratio(&self) -> f64 {
        self.diff_pixels as f64 / self.total_pixels.max(1) as f64
    }
}

pub fn compare(expected: &RgbImage, actual: &RgbImage, tol: Tolerance) -> Result<Outcome, String> {
    if expected.dimensions() != actual.dimensions() {
        return Err(format!(
            "tamanho mudou: golden {:?}, atual {:?}",
            expected.dimensions(),
            actual.dimensions()
        ));
    }
    let (w, h) = expected.dimensions();
    let total = u64::from(w) * u64::from(h);
    let mut diff_image = RgbImage::new(w, h);
    let mut diff_pixels = 0u64;
    let mut max_delta = 0u8;
    for ((e, a), out) in expected
        .pixels()
        .zip(actual.pixels())
        .zip(diff_image.pixels_mut())
    {
        let delta = (0..3).map(|c| e[c].abs_diff(a[c])).max().unwrap_or(0);
        max_delta = max_delta.max(delta);
        *out = if delta > tol.threshold {
            diff_pixels += 1;
            Rgb([255, 0, 0])
        } else {
            // Luma esmaecida do golden, para dar contexto ao vermelho.
            let l = (u32::from(e[0]) * 299 + u32::from(e[1]) * 587 + u32::from(e[2]) * 114) / 1000;
            let l = (l / 3 + 40) as u8;
            Rgb([l, l, l])
        };
    }
    let allowed =
        ((total as f64 * tol.max_diff_pixel_ratio).floor() as u64).max(tol.max_diff_pixels);
    Ok(Outcome {
        diff_pixels,
        total_pixels: total,
        max_channel_delta: max_delta,
        allowed,
        diff_image,
    })
}
