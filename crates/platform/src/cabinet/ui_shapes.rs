//! Formas do acabamento novo: retângulos arredondados com borda suave
//! (cobertura parcial no pixel da borda), círculos, degradês verticais e o
//! botão "chip" das telas — o que o CSS do protótipo desenha com
//! `border-radius` e `linear-gradient`.

use sdl3::pixels::{Color, FColor};
use sdl3::render::{FPoint, FRect, Texture, Vertex, WindowCanvas};

/// O trecho horizontal [l, r) da linha de pixel `py` dentro do retângulo
/// arredondado.
fn span(x: f32, y: f32, w: f32, h: f32, r: f32, py: i32) -> Option<(f32, f32)> {
    let cy = py as f32 + 0.5;
    let inset = if cy < y + r {
        let d = y + r - cy;
        r - (r * r - d * d).max(0.0).sqrt()
    } else if cy > y + h - r {
        let d = cy - (y + h - r);
        r - (r * r - d * d).max(0.0).sqrt()
    } else {
        0.0
    };
    let (l, rr) = (x + inset, x + w - inset);
    (rr > l).then_some((l, rr))
}

/// Uma linha de pixel de `l` a `rr`, com cobertura parcial nas pontas.
/// `l`, `rr` e `py` em pixels físicos (o canvas em escala `k`).
pub(crate) fn row(
    canvas: &mut WindowCanvas,
    py: i32,
    l: f32,
    rr: f32,
    c: (u8, u8, u8, u8),
    k: f32,
) {
    canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
    let px = |x: f32, w: f32| FRect::new(x / k, py as f32 / k, w / k, 1.0 / k);
    let li = l.ceil();
    let ri = rr.floor();
    if ri > li {
        canvas.set_draw_color(Color::RGBA(c.0, c.1, c.2, c.3));
        let _ = canvas.fill_rect(px(li, ri - li));
    }
    let lf = li - l;
    if lf > 0.01 {
        canvas.set_draw_color(Color::RGBA(c.0, c.1, c.2, (c.3 as f32 * lf) as u8));
        let _ = canvas.fill_rect(px(li - 1.0, 1.0));
    }
    let rf = rr - ri;
    if rf > 0.01 && ri >= li {
        canvas.set_draw_color(Color::RGBA(c.0, c.1, c.2, (c.3 as f32 * rf) as u8));
        let _ = canvas.fill_rect(px(ri, 1.0));
    }
}

/// A escala do canvas (2 em tela Retina): as formas são calculadas linha
/// a linha em pixels físicos.
fn dpi(canvas: &WindowCanvas) -> f32 {
    canvas.scale().0.max(1.0)
}

/// Retângulo cheio de cantos arredondados (raio `r`), com a borda
/// horizontal anti-serrilhada linha a linha.
pub fn round_rect(
    canvas: &mut WindowCanvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    c: (u8, u8, u8, u8),
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = dpi(canvas);
    let (x, y, w, h, r) = (x * k, y * k, w * k, h * k, r * k);
    for py in y.round() as i32..(y + h).round() as i32 {
        if let Some((l, rr)) = span(x, y, w, h, r, py) {
            row(canvas, py, l, rr, c, k);
        }
    }
}

/// Retângulo arredondado com borda de `bw` px: a borda por fora, o fundo
/// por dentro.
#[allow(clippy::too_many_arguments)]
pub fn round_rect_border(
    canvas: &mut WindowCanvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    bw: f32,
    border: (u8, u8, u8, u8),
    fill: (u8, u8, u8, u8),
) {
    round_rect(canvas, x, y, w, h, r, border);
    round_rect(
        canvas,
        x + bw,
        y + bw,
        w - 2.0 * bw,
        h - 2.0 * bw,
        (r - bw).max(0.0),
        fill,
    );
}

/// Degradê vertical num retângulo reto.
pub fn vgradient(
    canvas: &mut WindowCanvas,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    top: (u8, u8, u8),
    bottom: (u8, u8, u8),
) {
    let col = |c: (u8, u8, u8)| FColor {
        r: c.0 as f32 / 255.0,
        g: c.1 as f32 / 255.0,
        b: c.2 as f32 / 255.0,
        a: 1.0,
    };
    let (x0, y0, x1, y1) = (
        x as f32,
        y as f32,
        (x + w as i32) as f32,
        (y + h as i32) as f32,
    );
    let v = |px: f32, py: f32, c: FColor| Vertex {
        position: FPoint::new(px, py),
        color: c,
        tex_coord: FPoint::new(0.0, 0.0),
    };
    let verts = [
        v(x0, y0, col(top)),
        v(x1, y0, col(top)),
        v(x1, y1, col(bottom)),
        v(x0, y1, col(bottom)),
    ];
    let _ = canvas.render_geometry(&verts, None::<&Texture>, &[0i32, 1, 2, 0, 2, 3][..]);
}

/// Retângulo arredondado com degradê vertical: cada linha na cor
/// interpolada.
#[allow(clippy::too_many_arguments)]
pub fn round_rect_vgradient(
    canvas: &mut WindowCanvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    top: (u8, u8, u8),
    bottom: (u8, u8, u8),
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = dpi(canvas);
    let (x, y, w, h, r) = (x * k, y * k, w * k, h * k, r * k);
    let y0 = y.round() as i32;
    let y1 = (y + h).round() as i32;
    let n = (y1 - y0 - 1).max(1) as f32;
    let lerp = |a: u8, b: u8, t: f32| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    for py in y0..y1 {
        let t = (py - y0) as f32 / n;
        let c = (
            lerp(top.0, bottom.0, t),
            lerp(top.1, bottom.1, t),
            lerp(top.2, bottom.2, t),
            255,
        );
        if let Some((l, rr)) = span(x, y, w, h, r, py) {
            row(canvas, py, l, rr, c, k);
        }
    }
}

/// Traça poli-linhas com espessura `w` e pontas redondas, anti-serrilhado
/// pela distância de cada pixel ao traço (os ícones SVG do protótipo).
pub fn stroke(canvas: &mut WindowCanvas, lines: &[Vec<(f32, f32)>], w: f32, c: (u8, u8, u8)) {
    let k = dpi(canvas);
    let scaled: Vec<Vec<(f32, f32)>>;
    let (lines, w) = if k != 1.0 {
        scaled = lines
            .iter()
            .map(|l| l.iter().map(|&(x, y)| (x * k, y * k)).collect())
            .collect();
        (&scaled[..], w * k)
    } else {
        (lines, w)
    };
    let px = |x: i32, y: i32, w: i32| FRect::new(x as f32 / k, y as f32 / k, w as f32 / k, 1.0 / k);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for l in lines {
        for &(x, y) in l {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x0 > x1 {
        return;
    }
    canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
    let half = w / 2.0;
    let seg_d = |px: f32, py: f32, a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (qx, qy) = (a.0 + dx * t - px, a.1 + dy * t - py);
        (qx * qx + qy * qy).sqrt()
    };
    let full = Color::RGBA(c.0, c.1, c.2, 255);
    for py in (y0 - half - 1.0).floor() as i32..=(y1 + half + 1.0).ceil() as i32 {
        // as corridas de cobertura cheia viram um retângulo só; só as
        // bordas vão pixel a pixel
        let mut run: Option<i32> = None;
        let xs = (x0 - half - 1.0).floor() as i32;
        let xe = (x1 + half + 1.0).ceil() as i32;
        for x in xs..=xe + 1 {
            let cov = if x > xe {
                0.0
            } else {
                let (cx, cy) = (x as f32 + 0.5, py as f32 + 0.5);
                let mut d = f32::MAX;
                for l in lines {
                    if l.len() == 1 {
                        d = d.min(seg_d(cx, cy, l[0], l[0]));
                    }
                    for s in l.windows(2) {
                        d = d.min(seg_d(cx, cy, s[0], s[1]));
                    }
                }
                (half + 0.5 - d).clamp(0.0, 1.0)
            };
            if cov >= 0.999 {
                run.get_or_insert(x);
                continue;
            }
            if let Some(start) = run.take() {
                canvas.set_draw_color(full);
                let _ = canvas.fill_rect(px(start, py, x - start));
            }
            if cov > 0.02 {
                canvas.set_draw_color(Color::RGBA(c.0, c.1, c.2, (cov * 255.0) as u8));
                let _ = canvas.fill_rect(px(x, py, 1));
            }
        }
    }
}

/// Um arco de círculo como poli-linha (ângulos em graus, sentido da tela).
pub fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let n = 10;
    (0..=n)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / n as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

/// Um quadrilátero cheio (os cantos em ordem), para formas giradas.
pub fn quad(canvas: &mut WindowCanvas, pts: [(f32, f32); 4], c: (u8, u8, u8, u8)) {
    canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
    let col = FColor {
        r: c.0 as f32 / 255.0,
        g: c.1 as f32 / 255.0,
        b: c.2 as f32 / 255.0,
        a: c.3 as f32 / 255.0,
    };
    let verts = pts.map(|(x, y)| Vertex {
        position: FPoint::new(x, y),
        color: col,
        tex_coord: FPoint::new(0.0, 0.0),
    });
    let _ = canvas.render_geometry(&verts, None::<&Texture>, &[0i32, 1, 2, 0, 2, 3][..]);
}
