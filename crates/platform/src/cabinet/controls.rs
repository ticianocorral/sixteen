//! Controles desenhados: vidro da TV, botões do queixo, teclas, LEDs e
//! chaves rocker.

use super::ui_font::{measure, Ui};
use super::ui_shapes::{round_rect, round_rect_vgradient};
use super::*;

/// Um disco com alpha em coordenadas absolutas — o halo do afterglow do
/// tubo (usado pelo vidro da fase, estático e gameplay).
pub(super) fn disco_alpha(
    canvas: &mut WindowCanvas,
    cx: i32,
    cy: i32,
    r: i32,
    c: (u8, u8, u8, u8),
) {
    canvas.set_draw_color(Color::RGBA(c.0, c.1, c.2, c.3));
    for dy in -r..=r {
        let dx = ((r * r - dy * dy) as f32).sqrt().round() as i32;
        let _ = canvas.fill_rect(Rect::new(cx - dx, cy + dy, (dx * 2) as u32, 1));
    }
}

/// O reflexo diagonal do vidro (a faixa clara dos mocks) — alpha baixo,
/// desenhado sobre o vidro morto para ele não ser preto chapado.
pub(super) fn glass_reflection(
    canvas: &mut WindowCanvas,
    sx: i32,
    sy: i32,
    sw: i32,
    sh: i32,
    base: u8,
) {
    let len = (sw / 3).min(sh / 2);
    let esp = 26i32;
    canvas.set_blend_mode(BlendMode::Blend);
    for i in 0..len {
        for e in 0..esp {
            let x = sx + i;
            let y = sy + sh / 4 + esp - i - e;
            if x >= sx && x < sx + sw && y >= sy && y < sy + sh {
                let a = reflection_alpha(e, base);
                if a > 0 {
                    canvas.set_draw_color(Color::RGBA(255, 255, 255, a));
                    let _ = canvas.fill_rect(Rect::new(x, y, 1, 1));
                }
            }
        }
    }
}

/// O alpha do reflexo diagonal na faixa `e` (0..26) — a mesma escada de
/// [`glass_reflection`].
fn reflection_alpha(e: i32, base: u8) -> u8 {
    match e {
        0..=3 => base,
        4..=18 => base / 2,
        _ => base / 4,
    }
}

/// O vidro morto (`TvPhase::Dead`) já composto em RGBA32 opaco, `w`x`h`:
/// as linhas do gradiente quase preto e o reflexo diagonal misturado por
/// cima (`src*a + dst*(1-a)`, arredondado como a GPU faz). Pixel a pixel
/// o que [`draw_tv_glass_phase`] desenha com ~600 `fill_rect` + milhares
/// de retângulos 1x1 por quadro — o frame vivo sobe isto UMA vez numa
/// textura ([`DeadGlass`]) e só copia.
pub(super) fn dead_glass_rgba(w: u32, h: u32) -> Vec<u8> {
    let (sw, sh) = (w as i32, h as i32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    for row in 0..sh {
        let t = row as f32 / sh as f32;
        let v = 5.0 + 3.0 * t;
        let c = [v as u8, v as u8, (v + 1.0) as u8, 255];
        let base = (row * sw * 4) as usize;
        for p in px[base..base + (sw * 4) as usize].as_chunks_mut::<4>().0 {
            p.copy_from_slice(&c);
        }
    }
    // O reflexo: cada (i, e) cai num pixel distinto (x fixa i, y fixa e),
    // então nenhum pixel recebe duas misturas — como no desenho direto.
    let len = (sw / 3).min(sh / 2);
    let esp = 26i32;
    for i in 0..len {
        for e in 0..esp {
            let (x, y) = (i, sh / 4 + esp - i - e);
            if x < 0 || x >= sw || y < 0 || y >= sh {
                continue;
            }
            let a = reflection_alpha(e, 5) as u32;
            if a == 0 {
                continue;
            }
            let o = ((y * sw + x) * 4) as usize;
            for ch in &mut px[o..o + 3] {
                let d = *ch as u32;
                *ch = ((255 * a + d * (255 - a) + 127) / 255) as u8;
            }
        }
    }
    px
}

/// O vidro morto pronto numa textura, refeita só quando o tamanho do tubo
/// muda — é tudo de que ele depende (cores e reflexo são constantes; a
/// posição entra só no `copy`). Textura estática, não render target:
/// sobrevive a um reset dos alvos do renderer.
pub(super) struct DeadGlass {
    pub size: (u32, u32),
    pub tex: super::Tex,
}

/// O que a fase do tubo manda desenhar NO VIDRO (`tv_phase`), como função
/// pura — o frame vivo (`draw_tv_phase_glass`) e os captures (que não
/// podem pegar `&mut self`) desenham o MESMO vidro, sobre a NEVE no
/// estático ou sobre a IMAGEM DO JOGO no gameplay. A área é sempre
/// `screen` (o glass; o bezel desenha por cima depois).
pub(super) fn draw_tv_glass_phase(canvas: &mut WindowCanvas, screen: Rect, phase: &TvPhase) {
    let (sw, sh) = (screen.width() as i32, screen.height() as i32);
    let sx = screen.x();
    let sy = screen.y();
    match phase {
        TvPhase::On => {}
        TvPhase::Dead => {
            // TV desligada: o vidro morto por cima de tudo — quase preto
            // com um resíduo mínimo e o reflexo diagonal fraco.
            for row in 0..sh {
                let t = row as f32 / sh as f32;
                let v = 5.0 + 3.0 * t;
                canvas.set_draw_color(Color::RGB(v as u8, v as u8, (v + 1.0) as u8));
                let _ = canvas.fill_rect(Rect::new(sx, sy + row, sw as u32, 1));
            }
            glass_reflection(canvas, sx, sy, sw, sh, 5);
        }
        TvPhase::Raster { open, hot, ponto } => {
            if *ponto {
                // afterglow: o ponto quente no centro, o resto do tubo morto
                let (cx, cy) = (sx + sw / 2, sy + sh / 2);
                let glow = (hot * 255.0) as u8;
                for r in (2..=16).rev() {
                    let a = (hot * (16 - r) as f32 / 16.0 * 80.0) as u8;
                    disco_alpha(canvas, cx, cy, (r as f32 * 1.8) as i32, (255, 240, 200, a));
                }
                disco_alpha(canvas, cx, cy, 4, (255, 255, 245, glow));
                let dead = (5.0 + 3.0) as u8;
                canvas.set_draw_color(Color::RGBA(dead, dead, dead + 1, 255));
            } else if *open < 1.0 {
                let virt_h = ((sh as f32 * open.clamp(0.02, 1.0)).round() as i32).max(2);
                let top = sy + sh / 2 - virt_h / 2;
                let bottom = top + virt_h;
                // o tubo fora do raster: morto
                canvas.set_draw_color(Color::RGB(5, 5, 6));
                if top > sy {
                    let _ = canvas.fill_rect(Rect::new(sx, sy, sw as u32, (top - sy) as u32));
                }
                if bottom < sy + sh {
                    let _ = canvas.fill_rect(Rect::new(
                        sx,
                        bottom,
                        sw as u32,
                        (sy + sh - bottom) as u32,
                    ));
                }
                // a borda do raster: gradiente âmbar quente
                for i in 0..8 {
                    let k = 1.0 - i as f32 / 8.0;
                    let a = (200.0 * hot * k) as u8;
                    canvas.set_draw_color(Color::RGBA(255, 214, 150, a));
                    let _ =
                        canvas.fill_rect(Rect::new(sx, (top + i).min(bottom - 1), sw as u32, 1));
                    let _ =
                        canvas.fill_rect(Rect::new(sx, (bottom - 1 - i).max(top), sw as u32, 1));
                }
                // a lavagem do brilho dentro do raster (o fósforo estourado)
                if *hot > 0.0 {
                    canvas.set_draw_color(Color::RGBA(255, 250, 235, (hot * 60.0) as u8));
                    let _ = canvas.fill_rect(Rect::new(sx, top, sw as u32, virt_h as u32));
                }
            } else if *hot > 0.0 {
                // raster aberto ainda assentando: um véu quente que decai
                canvas.set_draw_color(Color::RGBA(255, 250, 235, (hot * 26.0) as u8));
                let _ = canvas.fill_rect(Rect::new(sx, sy, sw as u32, sh as u32));
            }
        }
    }
}

/// Um disco preenchido em coordenadas absolutas do canvas — o assento do
/// Os controles físicos do queixo da TV (plan revision: knob de POWER +
/// par VOL-/VOL+ no `tom prateado como tv antiga`): numa função livre a
/// função da captura estática (`capture_static_bmp`, cuja passada não pode
/// usar `&mut self`) e o frame vivo (`draw_tv_chin`) desenham EXATAMENTE
/// o mesmo conjunto. Devolve os rects para hit-test —
/// `(power, vol_down, vol_up)`, noops quando o queixo é curto demais.
/// NADA de pintura própria da faixa: o bezel mesh já desenha o plástico do
/// queixo (mesma interpolação linear dos outros lados); daqui saem só os
/// controles — e o nameplate (`draw_brand`) segue por cima no caller.
///
/// Revision (a foto do painel real da TV): a fileira completa — TV/VIDEO
/// (tecla redonda pequena), par VOL com rótulo gravado embaixo, par CH
/// com rótulo embaixo, o dial POWER e o LED verde à direita dele.
/// A placa de controles do queixo, nas medidas do protótipo (queixo de
/// 106 px: placa de 313×64 encostada na direita do tubo, centrada 58 px
/// abaixo dele), na escala de `chin_scale`.
struct ChinPlate {
    s: f32,
    /// O meio vertical da fileira (logo e placa).
    mid: f32,
    plate: (f32, f32, f32, f32),
}

/// A escala dos controles e da logo do queixo: a placa enche a faixa com
/// 8 px de folga em cima e embaixo, até 15% acima do protótipo para a altura
/// da janela, e nunca mais larga que 60% do tubo.
pub(super) fn chin_scale(screen: Rect, out_h: u32) -> f32 {
    let chin_h = out_h as f32 - screen.bottom() as f32;
    ((chin_h - 16.0) / ChinPlate::H)
        .min(out_h as f32 / 800.0 * 1.15)
        .min(screen.width() as f32 * 0.6 / ChinPlate::W)
        .max(0.55)
}

impl ChinPlate {
    const W: f32 = 313.0;
    const H: f32 = 64.0;

    fn new(screen: Rect, out_h: u32) -> Option<Self> {
        let chin_top = screen.bottom() as f32;
        let chin_h = out_h as f32 - chin_top;
        if chin_h < 40.0 {
            return None;
        }
        let s = chin_scale(screen, out_h);
        let mid = chin_top + chin_h * 0.52;
        let (w, h) = (Self::W * s, Self::H * s);
        let plate = (screen.right() as f32 - w, mid - h / 2.0, w, h);
        Some(Self { s, mid, plate })
    }

    /// Um ponto da placa em unidades do protótipo (origem no canto de cima
    /// à esquerda da placa).
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.plate.0 + x * self.s, self.plate.1 + y * self.s)
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let (px, py) = self.at(x, y);
        Rect::new(
            px.round() as i32,
            py.round() as i32,
            (w * self.s).round().max(1.0) as u32,
            (h * self.s).round().max(1.0) as u32,
        )
    }
}

/// Onde a logo do app mora no queixo: 40 px de altura (escalada), na
/// borda esquerda do tubo, centrada na fileira — fora (`None`) se pisaria
/// na placa de controles.
pub(super) fn brand_logo_rect(
    screen: Rect,
    out_h: u32,
    logo_w_per_h: f32,
    _height: f32,
) -> Option<Rect> {
    let g = ChinPlate::new(screen, out_h)?;
    let bh = 40.0 * g.s;
    let bw = bh * logo_w_per_h;
    let x = screen.left() as f32;
    (x + bw + 14.0 <= g.plate.0).then(|| {
        Rect::new(
            x.round() as i32,
            (g.mid - bh / 2.0).round() as i32,
            bw.round() as u32,
            bh.round() as u32,
        )
    })
}

/// O botão escuro do queixo: degradê #3d3936→#24211f, sombra sólida de
/// 2 px embaixo e o fio de luz #5a5550 no topo.
fn chin_key(canvas: &mut WindowCanvas, r: (f32, f32, f32, f32), radius: f32, s: f32) {
    let (x, y, w, h) = r;
    round_rect(canvas, x, y + 2.0 * s, w, h, radius, (6, 6, 6, 255));
    round_rect_vgradient(canvas, x, y, w, h, radius, (61, 57, 54), (36, 33, 31));
    canvas.set_draw_color(Color::RGB(90, 85, 80));
    let inset = radius.min(w / 2.0) * 0.7;
    let _ = canvas.fill_rect(Rect::new(
        (x + inset).round() as i32,
        y.round() as i32,
        (w - 2.0 * inset).max(1.0) as u32,
        1,
    ));
}

pub(super) fn draw_tv_chin_controls(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    screen: Rect,
    out_h: u32,
    look: ChinLook,
) -> TvChinControls {
    let Some(g) = ChinPlate::new(screen, out_h) else {
        return TvChinControls::offscreen();
    };
    let s = g.s;
    let on = look.on;
    // A placa rebaixada: #100f0e, raio 12, sombra interna em cima e o fio
    // de luz #3a3632 embaixo.
    let (px, py, pw, ph) = g.plate;
    round_rect(canvas, px, py + 1.0, pw, ph, 12.0 * s, (58, 54, 50, 255));
    round_rect(canvas, px, py, pw, ph, 12.0 * s, (16, 15, 14, 255));
    for (k, a) in [(0.0, 150u8), (1.0, 90), (2.0, 45), (3.0, 20)] {
        canvas.set_draw_color(Color::RGBA(0, 0, 0, a));
        let _ = canvas.fill_rect(Rect::new(
            (px + 10.0 * s) as i32,
            (py + k) as i32,
            (pw - 20.0 * s) as u32,
            1,
        ));
    }

    let label_st = Ui::new(9.0 * s, (127, 122, 115)).semi().track(0.16);
    let label = |font: &mut Fonts, canvas: &mut WindowCanvas, cx: f32, text: &str| {
        let w = measure(label_st, text);
        let (x, y) = g.at(cx, 47.0);
        font.text(canvas, x - w / 2.0, y, label_st, text);
    };
    let key_ink = if on { (217, 212, 204) } else { (150, 145, 138) };

    // VOLUME: o par − + numa pílula de 68×28 (x 18, y 14).
    let (vx, vy) = g.at(18.0, 14.0);
    chin_key(canvas, (vx, vy, 68.0 * s, 28.0 * s), 8.0 * s, s);
    canvas.set_draw_color(Color::RGB(20, 18, 17));
    let (dx, _) = g.at(18.0 + 34.0, 0.0);
    let _ = canvas.fill_rect(Rect::new(
        dx as i32,
        (vy + 1.0) as i32,
        1,
        (28.0 * s - 1.0) as u32,
    ));
    let vol_down = g.rect(18.0, 14.0, 34.0, 28.0);
    let vol_up = g.rect(52.0, 14.0, 34.0, 28.0);
    let glyph_st = Ui::new(15.0 * s, key_ink).semi();
    font.text_in(canvas, vol_down, glyph_st, "−");
    font.text_in(canvas, vol_up, glyph_st, "+");
    label(font, canvas, 18.0 + 34.0, tr!("VOLUME", "VOLUME"));

    // CHANNEL: o "3", o botão giratório de 34 e o "4" (x 106, y 8).
    let current = if look.knob < 0.5 { 3 } else { 4 };
    let num_st =
        |lit: bool| Ui::new(14.0 * s, if lit { (168, 162, 154) } else { (95, 90, 84) }).lcd();
    let (n3x, n3y) = g.at(106.0, 8.0 + 14.0);
    font.text(canvas, n3x, n3y, num_st(current == 3), "3");
    let (n4x, n4y) = g.at(106.0 + 50.0, 8.0 + 14.0);
    font.text(canvas, n4x, n4y, num_st(current == 4), "4");
    let (kx, ky) = g.at(106.0 + 12.0, 8.0);
    let kr = 17.0 * s;
    let (kcx, kcy) = (kx + kr, ky + kr);
    // sombra sólida, o corpo com a luz em cima à esquerda
    round_rect(
        canvas,
        kcx - kr,
        kcy - kr + 2.0 * s,
        2.0 * kr,
        2.0 * kr,
        kr,
        (6, 6, 6, 255),
    );
    for i in 0..12 {
        let t = i as f32 / 11.0;
        let rr = kr * (1.0 - t * 0.92);
        let c = lerp_rgb((28, 26, 24), (77, 73, 70), t);
        let off = t * kr * 0.25;
        round_rect(
            canvas,
            kcx - rr - off * 0.4,
            kcy - rr - off * 0.6,
            2.0 * rr,
            2.0 * rr,
            rr,
            (c.0, c.1, c.2, 255),
        );
    }
    // o ponteiro: barra de 3×11, a 35° do canal da vez (anima entre eles)
    let t = look.knob.clamp(0.0, 1.0);
    let ox = (-9.5 + 19.0 * t) * s;
    let oy = -4.5 * s;
    let ang = (-35.0 + 70.0 * t).to_radians();
    let (ax, ay) = (ang.sin(), -ang.cos());
    let pc = (kcx + ox, kcy + oy);
    let pointer = |k: f32| (pc.0 + ax * k * s, pc.1 + ay * k * s);
    for i in 0..=10 {
        let (x, y) = pointer(-5.5 + i as f32 * 1.1);
        round_rect(
            canvas,
            x - 1.5 * s,
            y - 1.5 * s,
            3.0 * s,
            3.0 * s,
            1.5 * s,
            (226, 221, 213, 255),
        );
    }
    let ch = g.rect(106.0, 8.0, 56.0, 34.0);
    label(font, canvas, 106.0 + 28.0, tr!("CHANNEL", "CANAL"));

    // MENU: pílula de 48×24 (x 182, y 18).
    let menu = g.rect(182.0, 18.0, 48.0, 24.0);
    let (mx, my) = g.at(182.0, 18.0);
    chin_key(canvas, (mx, my, 48.0 * s, 24.0 * s), 12.0 * s, s);
    font.text_in(
        canvas,
        menu,
        Ui::new(10.0 * s, key_ink).semi().track(0.08),
        "MENU",
    );
    label(font, canvas, 182.0 + 24.0, "MENU");

    // POWER: botão redondo de 30 com o anel, e o LED (x 250, y 12).
    let (bx, by) = g.at(250.0, 12.0);
    chin_key(canvas, (bx, by, 30.0 * s, 30.0 * s), 15.0 * s, s);
    let (rcx, rcy) = g.at(250.0 + 15.0, 12.0 + 15.0);
    let ring = if on {
        (189, 183, 174, 255)
    } else {
        (130, 125, 118, 255)
    };
    round_rect(
        canvas,
        rcx - 6.0 * s,
        rcy - 6.0 * s,
        12.0 * s,
        12.0 * s,
        6.0 * s,
        ring,
    );
    let mid_c = lerp_rgb((61, 57, 54), (36, 33, 31), 0.5);
    round_rect(
        canvas,
        rcx - 4.0 * s,
        rcy - 4.0 * s,
        8.0 * s,
        8.0 * s,
        4.0 * s,
        (mid_c.0, mid_c.1, mid_c.2, 255),
    );
    let (lx, ly) = g.at(250.0 + 38.0 + 3.5, 12.0 + 15.0);
    if on {
        for (r, a) in [(8.0, 30u8), (6.0, 50), (5.0, 80)] {
            round_rect(
                canvas,
                lx - r * s,
                ly - r * s,
                2.0 * r * s,
                2.0 * r * s,
                r * s,
                (61, 220, 90, a),
            );
        }
        round_rect(
            canvas,
            lx - 3.5 * s,
            ly - 3.5 * s,
            7.0 * s,
            7.0 * s,
            3.5 * s,
            (61, 220, 90, 255),
        );
    } else {
        round_rect(
            canvas,
            lx - 3.5 * s,
            ly - 3.5 * s,
            7.0 * s,
            7.0 * s,
            3.5 * s,
            (28, 52, 32, 255),
        );
    }
    let power = g.rect(250.0, 12.0, 45.0, 30.0);
    label(font, canvas, 250.0 + 22.5, "POWER");

    TvChinControls {
        vol_down,
        vol_up,
        ch,
        power,
        menu,
    }
}

/// O que o queixo precisa saber do estado da TV para se desenhar.
#[derive(Clone, Copy)]
pub(super) struct ChinLook {
    pub on: bool,
    /// Onde o botão do canal está: 0 = canal 3, 1 = canal 4 (no meio do
    /// giro, um pouco além — o tranco do detent).
    pub knob: f32,
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

/// Horizontal inset of scanline `row` in a bar `h` rows tall with corner
/// radius `radius` — quarter-circle steps, the same fake-a-circle trick
/// `draw_led` uses, stacked into whole rows here. Clamped so a bar can never
/// be narrower than its own radius.
pub(super) fn corner_inset(row: i32, h: i32, radius: i32) -> i32 {
    let r = radius.min(h / 2).max(0);
    let from_end = row.min(h - 1 - row);
    if from_end >= r {
        return 0;
    }
    let dx = r - from_end;
    r - ((r * r - dx * dx) as f32).sqrt().floor() as i32
}

/// Draw one clickable panel button: a filled box (brighter/bordered when
/// `lit`, flush with the panel background otherwise) with `text` centered
/// inside — clipped to fit the box, with a trailing `...` if it doesn't
/// (plan revision: `text` used to just draw past the box's edge unclipped
/// when too long for it, visually merging into whatever sat next to it —
/// harmless while every label here was short, a real problem once longer
/// labels started coming through).
/// Returns the box's rect for hit-testing.
pub(super) fn draw_button(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    rect: Rect,
    text: &str,
    lit: bool,
) -> Rect {
    let (bg, border, fg) = if lit {
        (PANEL_BTN_BG, PANEL_TEXT, PANEL_TEXT)
    } else {
        (PANEL_BG, PANEL_BTN_BG, PANEL_DIM)
    };
    canvas.set_draw_color(Color::RGB(border.0, border.1, border.2));
    let _ = canvas.fill_rect(rect);
    let inset = Rect::new(
        rect.x() + 1,
        rect.y() + 1,
        rect.width() - 2,
        rect.height() - 2,
    );
    canvas.set_draw_color(Color::RGB(bg.0, bg.1, bg.2));
    let _ = canvas.fill_rect(inset);

    let side_pad = 6i32;
    let max_chars = (((rect.width() as i32 - side_pad * 2) / GLYPH_W as i32).max(1)) as usize;
    let shown = clip_label(text, max_chars);
    let text_w = (GLYPH_W as i32) * shown.chars().count() as i32;
    let tx = rect.x() + (rect.width() as i32 - text_w).max(4) / 2;
    let ty = rect.y() + (rect.height() as i32 - GLYPH_H as i32) / 2;
    draw_text_absolute(
        canvas,
        font,
        tx,
        ty,
        TextStyle::new(1, fg),
        &shown,
        usize::MAX,
    );
    rect
}

/// Truncate `text` to at most `max_chars`, replacing the last one with an
/// ellipsis when it doesn't fit — plain `...` rather than `…` since the
/// font atlas only covers Basic Latin through Latin-1 Supplement (see
/// `GLYPH_FIRST`/`GLYPH_LAST`), which that single-character ellipsis falls
/// outside of. A no-op (returns `text` unchanged, borrowed) when it
/// already fits.
pub(super) fn clip_label(text: &str, max_chars: usize) -> Cow<'_, str> {
    if text.chars().count() <= max_chars {
        return Cow::Borrowed(text);
    }
    if max_chars <= 3 {
        // No room for both content and "...": just hard-crop.
        return Cow::Owned(text.chars().take(max_chars).collect());
    }
    let keep: String = text.chars().take(max_chars - 3).collect();
    Cow::Owned(format!("{keep}..."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_glass_matches_the_drawn_rows_and_reflection() {
        let (w, h) = (640u32, 480u32);
        let px = dead_glass_rgba(w, h);
        assert_eq!(px.len(), (w * h * 4) as usize);
        assert!(px.as_chunks::<4>().0.iter().all(|p| p[3] == 255), "opaco");
        let at = |x: u32, y: u32| {
            let o = ((y * w + x) * 4) as usize;
            [px[o], px[o + 1], px[o + 2]]
        };
        // As linhas: 5 no topo, quase 8 embaixo, o azul +1.
        assert_eq!(at(w - 1, 0), [5, 5, 6]);
        assert_eq!(at(w - 1, h - 1), [7, 7, 8]);
        // O reflexo: começa em (0, h/4 + 26) na faixa clara (alpha 5).
        let y0 = h / 4 + 26;
        let row = at(w - 1, y0);
        let lit = at(0, y0);
        assert!(lit[0] > row[0], "reflexo mais claro: {lit:?} vs {row:?}");
        // Mistura arredondada: dst 6, a 5 → (1275 + 6*250 + 127)/255 = 11.
        let d = row[0] as u32;
        assert_eq!(lit[0] as u32, (255 * 5 + d * 250 + 127) / 255);
        // Quantos pixels o desenho direto toca (dentro do tubo, alpha > 0).
        let len = (w as i32 / 3).min(h as i32 / 2);
        let mut touched = 0;
        let mut brighter = 0;
        for i in 0..len {
            for e in 0..26 {
                let y = h as i32 / 4 + 26 - i - e;
                if y >= 0 && y < h as i32 && reflection_alpha(e, 5) > 0 {
                    touched += 1;
                    let base = at(w - 1, y as u32);
                    if at(i as u32, y as u32) != base {
                        brighter += 1;
                    }
                }
            }
        }
        assert!(touched > 0);
        assert_eq!(brighter, touched, "cada pixel do reflexo misturado");
    }

    #[test]
    fn dead_glass_tiny_and_empty_sizes() {
        assert!(dead_glass_rgba(0, 0).is_empty());
        let px = dead_glass_rgba(3, 2);
        assert_eq!(px.len(), 24);
    }
}
