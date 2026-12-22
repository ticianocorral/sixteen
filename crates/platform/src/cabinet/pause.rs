//! O livro de pausa e os modais (salvar, carregar, print, cheats).

use super::ui_font::{ellipsize, measure, wrap, Ui};
use super::ui_shapes::{quad, round_rect, round_rect_border, round_rect_vgradient};
use super::*;

/// O jogo parado por baixo do caderno: `brightness(0.3)` do protótipo.
pub(super) fn pause_dim(canvas: &mut WindowCanvas, screen: Rect) {
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 178));
    let _ = canvas.fill_rect(screen);
}

/// Onde o desenho do caderno (828×650, o tubo do protótipo) cabe inteiro
/// dentro de `glass`: escala pelo lado que limita e centra a sobra. Só pela
/// largura, um vidro mais largo (tela cheia) empurrava o pé para fora.
pub(super) fn pause_area(glass: Rect) -> Rect {
    let (gw, gh) = (glass.width(), glass.height());
    let s = (gw as f32 / 828.0).min(gh as f32 / 650.0);
    let (w, h) = ((828.0 * s) as u32, (650.0 * s) as u32);
    Rect::new(
        glass.x() + (gw.saturating_sub(w) / 2) as i32,
        glass.y() + (gh.saturating_sub(h) / 2) as i32,
        w,
        h,
    )
}

const BOOK_PAPER: (u8, u8, u8) = (243, 236, 218);
const BOOK_INK: (u8, u8, u8) = (44, 38, 30);
const BOOK_DIM: (u8, u8, u8) = (138, 127, 104);
const BOOK_RULE: (u8, u8, u8) = (214, 205, 182);
const PEN: (u8, u8, u8) = (35, 58, 122);
const STAMP: (u8, u8, u8) = (192, 40, 27);

/// Como um botão do caderno aparece: apagado, normal (contorno de tinta)
/// ou aceso (tinta cheia — o "Desafixar" de algo fixado).
#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Off,
    On,
    Full,
}

struct BookBtn {
    kind: PanelButton,
    label: String,
    ink: Ink,
}

fn btn(kind: PanelButton, label: &str, ink: Ink) -> BookBtn {
    BookBtn {
        kind,
        label: label.to_string(),
        ink,
    }
}

/// A fileira de botões do pé da página (`flex-wrap`): 30 de altura, 8
/// entre eles, quebrando de linha quando não cabem; o bloco termina em
/// `bottom`. Devolve os rects e o topo do bloco.
fn book_buttons(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    x: f32,
    bottom: f32,
    w: f32,
    s: f32,
    btns: &[BookBtn],
) -> (Vec<(PanelButton, Rect)>, f32) {
    let st = Ui::new(12.0 * s, BOOK_INK).semi();
    let (h, gap) = (30.0 * s, 8.0 * s);
    let widths: Vec<f32> = btns
        .iter()
        .map(|b| (measure(st, &b.label) + 18.0 * s).min(w))
        .collect();
    // as linhas, da esquerda para a direita
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, bw) in widths.iter().enumerate() {
        let need = if used > 0.0 { used + gap + bw } else { *bw };
        if need > w + 0.5 && used > 0.0 {
            rows.push(vec![i]);
            used = *bw;
        } else {
            rows.last_mut().unwrap().push(i);
            used = need;
        }
    }
    let top = bottom - rows.len() as f32 * h - (rows.len() as f32 - 1.0) * gap;
    let mut out = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        let y = top + r as f32 * (h + gap);
        let mut bx = x;
        for &i in row {
            let b = &btns[i];
            let (border, fill, text) = match b.ink {
                Ink::Off => ((200, 190, 166), BOOK_PAPER, (169, 159, 136)),
                Ink::On => ((59, 52, 42), BOOK_PAPER, BOOK_INK),
                Ink::Full => ((59, 52, 42), (59, 52, 42), BOOK_PAPER),
            };
            round_rect_border(
                canvas,
                bx,
                y,
                widths[i],
                h,
                6.0 * s,
                1.5 * s,
                (border.0, border.1, border.2, 255),
                (fill.0, fill.1, fill.2, 255),
            );
            let rect = Rect::new(bx as i32, y as i32, widths[i] as u32, h as u32);
            let label = ellipsize(st, &b.label, widths[i] - 12.0 * s);
            font.text_in(canvas, rect, Ui { color: text, ..st }, &label);
            out.push((b.kind, rect));
            bx += widths[i] + gap;
        }
    }
    (out, top)
}

/// O rótulo pequeno em versal ("NOTES"), com o carimbo PINNED ao lado
/// quando fixado. Devolve a altura da linha.
fn page_caption(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    x: f32,
    top: f32,
    s: f32,
    text: &str,
    pinned: bool,
) -> f32 {
    let st = Ui::new(11.0 * s, BOOK_DIM).bold().track(0.16);
    let line = st.line_h();
    if !pinned {
        font.text(canvas, x, top, st, text);
        return line;
    }
    let stamp = Ui::new(10.0 * s, STAMP).bold().track(0.14);
    let sh = stamp.line_h() + 2.0 * s + 3.0 * s;
    let mid = top + sh / 2.0;
    let w = font.text_mid(canvas, x, mid, st, text);
    let label = tr!("PINNED", "FIXADO");
    let sx = x + w + 8.0 * s;
    let sw = measure(stamp, label) + 12.0 * s + 3.0 * s;
    round_rect_border(
        canvas,
        sx,
        top,
        sw,
        sh,
        4.0 * s,
        1.5 * s,
        (STAMP.0, STAMP.1, STAMP.2, 255),
        (BOOK_PAPER.0, BOOK_PAPER.1, BOOK_PAPER.2, 255),
    );
    font.text_in(
        canvas,
        Rect::new(sx as i32, top as i32, sw as u32, sh as u32),
        stamp,
        label,
    );
    sh
}

/// O alfinete vermelho (16 px, brilho em cima à esquerda, sombra embaixo).
fn red_pin(canvas: &mut WindowCanvas, x: f32, y: f32, s: f32) {
    let r = 8.0 * s;
    round_rect(canvas, x, y + 3.0 * s, 2.0 * r, 2.0 * r, r, (0, 0, 0, 70));
    round_rect(canvas, x, y, 2.0 * r, 2.0 * r, r, (192, 40, 27, 255));
    round_rect(
        canvas,
        x + 2.0 * s,
        y + 2.0 * s,
        r * 1.3,
        r * 1.3,
        r * 0.65,
        (232, 90, 76, 255),
    );
    round_rect(
        canvas,
        x + 3.5 * s,
        y + 3.5 * s,
        r * 0.7,
        r * 0.7,
        r * 0.35,
        (255, 122, 107, 255),
    );
}

/// Um parágrafo pautado: linhas de 28, a pauta 1 px embaixo de cada uma,
/// a caneta azul em itálico. Corta com "…" o que não cabe.
#[allow(clippy::too_many_arguments)]
fn ruled_text(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    x: f32,
    top: f32,
    w: f32,
    bottom: f32,
    s: f32,
    text: Option<&str>,
    placeholder: &str,
) {
    let pitch = 28.0 * s;
    canvas.set_draw_color(Color::RGB(BOOK_RULE.0, BOOK_RULE.1, BOOK_RULE.2));
    let mut y = top + 23.0 * s;
    while y < bottom {
        let _ = canvas.fill_rect(Rect::new(
            x as i32,
            y as i32,
            w as u32,
            s.round().max(1.0) as u32,
        ));
        y += pitch;
    }
    let (st, text) = match text {
        Some(t) => (Ui::new(17.0 * s, PEN).italic(), t),
        None => (Ui::new(17.0 * s, BOOK_DIM).italic(), placeholder),
    };
    let max = (((bottom - top) / pitch).floor() as usize).max(1);
    let mut lines = wrap(st, text, w);
    if lines.len() > max {
        lines.truncate(max);
        let last = lines.pop().unwrap_or_default();
        lines.push(ellipsize(st, &format!("{last}…"), w));
    }
    for (i, l) in lines.iter().enumerate() {
        font.draw_baseline(canvas, x, top + 20.0 * s + pitch * i as f32, st, l);
    }
}

/// Gira (px, py) em `deg` graus em volta de (cx, cy).
fn rot(p: (f32, f32), c: (f32, f32), deg: f32) -> (f32, f32) {
    let (sn, cs) = deg.to_radians().sin_cos();
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    (c.0 + dx * cs - dy * sn, c.1 + dx * sn + dy * cs)
}

/// Os quatro cantos de um retângulo girado em volta do centro `c`.
fn rot_rect(x: f32, y: f32, w: f32, h: f32, c: (f32, f32), deg: f32) -> [(f32, f32); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)].map(|p| rot(p, c, deg))
}

/// O caderno aberto sobre o jogo, dentro de `glass` (o vidro): as duas
/// páginas creme de 370×520 (board "Pause"), a nota à esquerda e o print
/// em polaroide à direita, e o "Voltar ao jogo" embaixo.
pub(super) fn draw_pause_book(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    images: &ImageMap,
    pause: Option<&PauseNote>,
    glass: Rect,
) -> Vec<(PanelButton, Rect)> {
    let Some(pause) = pause else {
        return Vec::new();
    };
    let area = pause_area(glass);
    canvas.set_blend_mode(BlendMode::Blend);
    let s = area.width() as f32 / 828.0;
    let (ax, ay) = (area.x() as f32, area.y() as f32);
    let (bx, by, bw, bh) = (ax + 44.0 * s, ay + 46.0 * s, 740.0 * s, 520.0 * s);
    let page = 370.0 * s;

    // drop-shadow(0 20px 30px rgba(0,0,0,.7))
    for k in 0..10 {
        let e = (10 - k) as f32 * 2.4 * s;
        round_rect(
            canvas,
            bx - e,
            by + 20.0 * s - e,
            bw + 2.0 * e,
            bh + 2.0 * e,
            8.0 * s + e,
            (0, 0, 0, 20),
        );
    }
    round_rect(
        canvas,
        bx,
        by,
        bw,
        bh,
        8.0 * s,
        (BOOK_PAPER.0, BOOK_PAPER.1, BOOK_PAPER.2, 255),
    );
    // a lombada: as duas páginas escurecem para o meio
    let mid = bx + page;
    let fold = (16.0 * s) as i32;
    for i in 0..fold {
        let t = 1.0 - i as f32 / fold as f32;
        canvas.set_draw_color(Color::RGBA(0, 0, 0, (64.0 * t * t) as u8));
        let _ = canvas.fill_rect(Rect::new(mid as i32 - 1 - i, by as i32, 1, bh as u32));
        let _ = canvas.fill_rect(Rect::new(mid as i32 + i, by as i32, 1, bh as u32));
    }

    let mut buttons = Vec::new();

    // Página da esquerda: padding 30 28 22 34.
    let lx = bx + 34.0 * s;
    let lw = page - 62.0 * s;
    let top = by + 30.0 * s;
    let bottom = by + bh - 22.0 * s;
    let title_st = Ui::new(26.0 * s, BOOK_INK).semi().italic();
    let title = ellipsize(title_st, &pause.title, lw - 24.0 * s);
    font.text(canvas, lx, top, title_st, &title);
    if pause.text_pinned && pause.draft.is_none() {
        red_pin(canvas, bx + page - 26.0 * s - 16.0 * s, by + 26.0 * s, s);
    }
    let cap_top = top + 34.0 * s + 6.0 * s + 4.0 * s;

    if let Some(draft) = &pause.draft {
        // Escrevendo: a página vira o editor (a nota ou o nome do print,
        // `draft_heading` diz qual); o resto some até salvar ou cancelar.
        // "editando anotação (deixe vazio…)": o rótulo em versal e a
        // explicação embaixo, quebrada na largura da página.
        let (head, hint) = pause
            .draft_heading
            .split_once(" (")
            .map(|(h, t)| (h, t.trim_end_matches(')')))
            .unwrap_or((&pause.draft_heading, ""));
        let mut cap_h = page_caption(canvas, font, lx, cap_top, s, &head.to_uppercase(), false);
        if !hint.is_empty() {
            let st = Ui::new(12.0 * s, BOOK_DIM).italic();
            let y = cap_top + cap_h + 3.0 * s;
            cap_h = font.wrapped(canvas, lx, y, lw, 0.0, st, hint) - cap_top;
        }
        let (btns, btn_top) = book_buttons(
            canvas,
            font,
            lx,
            bottom,
            lw,
            s,
            &[
                btn(
                    PanelButton::PauseDraftSave,
                    tr!("Save", "Salvar"),
                    Ink::Full,
                ),
                btn(
                    PanelButton::PauseDraftCancel,
                    tr!("Cancel", "Cancelar"),
                    Ink::On,
                ),
            ],
        );
        buttons.extend(btns);
        let count_top = btn_top - 6.0 * s - Ui::new(12.0 * s, BOOK_DIM).line_h();
        font.text(
            canvas,
            lx,
            count_top,
            Ui::new(12.0 * s, BOOK_DIM),
            &format!("{} / {}", draft.chars().count(), pause.draft_limit),
        );
        let para_top = cap_top + cap_h + 10.0 * s;
        ruled_text(
            canvas,
            font,
            lx,
            para_top,
            lw,
            count_top - 14.0 * s,
            s,
            Some(&format!("{draft}_")),
            "",
        );
    } else {
        let cap_h = page_caption(
            canvas,
            font,
            lx,
            cap_top,
            s,
            tr!("NOTES", "ANOTAÇÕES"),
            pause.text_pinned,
        );
        let pinned = pause.text_pinned;
        let has = pause.text_content.is_some();
        let on = |b: bool| if b { Ink::On } else { Ink::Off };
        let (btns, btn_top) = book_buttons(
            canvas,
            font,
            lx,
            bottom,
            lw,
            s,
            &[
                btn(
                    PanelButton::PauseTextPrev,
                    tr!("‹ prev", "‹ anterior"),
                    on(pause.text_page > 0),
                ),
                btn(
                    PanelButton::PauseTextNext,
                    tr!("next ›", "próxima ›"),
                    on(pause.text_page + 1 < pause.captures),
                ),
                btn(
                    PanelButton::PauseWrite,
                    if has {
                        tr!("Edit", "Editar")
                    } else {
                        tr!("Write", "Escrever")
                    },
                    on(!pinned),
                ),
                if pinned {
                    btn(
                        PanelButton::PauseTextPin,
                        tr!("Unpin", "Desafixar"),
                        Ink::Full,
                    )
                } else {
                    btn(PanelButton::PauseTextPin, tr!("Pin", "Fixar"), Ink::On)
                },
                btn(
                    PanelButton::PauseTextDelete,
                    tr!("Delete", "Apagar"),
                    on(has && !pinned),
                ),
            ],
        );
        buttons.extend(btns);
        let count_st = Ui::new(12.0 * s, BOOK_DIM);
        let count_top = btn_top - 6.0 * s - count_st.line_h();
        font.text(
            canvas,
            lx,
            count_top,
            count_st,
            &format!("{} / {}", pause.text_page + 1, pause.captures.max(1)),
        );
        let para_top = cap_top + cap_h + 10.0 * s;
        ruled_text(
            canvas,
            font,
            lx,
            para_top,
            lw,
            count_top - 14.0 * s,
            s,
            pause.text_content.as_deref(),
            tr!("empty slot", "slot vazio"),
        );
    }

    // Página da direita: padding 30 34 22 28.
    let rx = mid + 28.0 * s;
    let rw = page - 62.0 * s;
    let cap_h = page_caption(
        canvas,
        font,
        rx,
        top,
        s,
        tr!("SCREENSHOTS", "PRINTS"),
        pause.pinned,
    );
    // A polaroide: 10 de borda, 34 embaixo, girada 2 graus.
    let (pw, ph) = (290.0 * s, 244.0 * s);
    let px = rx + (rw - pw) / 2.0;
    let py = top + cap_h + 20.0 * s;
    let c = (px + pw / 2.0, py + ph / 2.0);
    for k in 0..6 {
        let e = (6 - k) as f32 * 1.6 * s;
        let pts = rot_rect(px - e, py + 6.0 * s - e, pw + 2.0 * e, ph + 2.0 * e, c, 2.0);
        quad(canvas, pts, (0, 0, 0, 14));
    }
    quad(
        canvas,
        rot_rect(px, py, pw, ph, c, 2.0),
        (255, 255, 255, 255),
    );
    let (iw, ih) = (270.0 * s, 200.0 * s);
    let img_c = rot((px + 10.0 * s + iw / 2.0, py + 10.0 * s + ih / 2.0), c, 2.0);
    match images.get(&PAUSE_THUMB_IMG).filter(|_| pause.has_thumb) {
        Some(img) => {
            // o quadro inteiro, no 4:3 da TV
            let src = Rect::new(0, 0, img.w, img.h);
            let dst = sdl3::render::FRect::new(img_c.0 - iw / 2.0, img_c.1 - ih / 2.0, iw, ih);
            img.copy_ex_to(canvas, src, dst, 2.0);
        }
        None => {
            let pts = rot_rect(img_c.0 - iw / 2.0, img_c.1 - ih / 2.0, iw, ih, img_c, 2.0);
            quad(canvas, pts, (226, 220, 204, 255));
            font.text_in(
                canvas,
                Rect::new(
                    (img_c.0 - iw / 2.0) as i32,
                    (img_c.1 - ih / 2.0) as i32,
                    iw as u32,
                    ih as u32,
                ),
                Ui::new(15.0 * s, BOOK_DIM).italic(),
                tr!("empty slot", "slot vazio"),
            );
        }
    }
    if !pause.slot_label.is_empty() {
        let st = Ui::new(15.0 * s, BOOK_INK).italic();
        let at = rot((px + 12.0 * s, py + ph - 12.0 * s), c, 2.0);
        let label = ellipsize(st, &pause.slot_label, pw - 24.0 * s);
        font.draw_baseline(canvas, at.0, at.1, st, &label);
    }
    if pause.pinned {
        let at = rot((px + 145.0 * s, py + 2.0 * s), c, 2.0);
        red_pin(canvas, at.0 - 8.0 * s, at.1 - 8.0 * s, s);
    } else {
        // a fita adesiva em cima
        let tc = rot((px + 148.0 * s, py), c, 2.0);
        let pts = rot_rect(
            tc.0 - 30.0 * s,
            tc.1 - 10.0 * s,
            60.0 * s,
            20.0 * s,
            tc,
            -1.0,
        );
        quad(canvas, pts, (240, 220, 140, 191));
    }

    let on = |b: bool| if b { Ink::On } else { Ink::Off };
    let (btns, btn_top) = book_buttons(
        canvas,
        font,
        rx,
        bottom,
        rw,
        s,
        &[
            btn(
                PanelButton::PauseNotePrev,
                tr!("‹ prev", "‹ anterior"),
                on(pause.page > 0),
            ),
            btn(
                PanelButton::PauseNoteNext,
                tr!("next ›", "próxima ›"),
                on(pause.page + 1 < pause.captures),
            ),
            if pause.pinned {
                btn(
                    PanelButton::PauseNotePin,
                    tr!("Unpin", "Desafixar"),
                    Ink::Full,
                )
            } else {
                btn(PanelButton::PauseNotePin, tr!("Pin", "Fixar"), Ink::On)
            },
            btn(
                PanelButton::PauseNoteName,
                if pause.slot_label.is_empty() {
                    tr!("Name shot", "Nomear print")
                } else {
                    tr!("Rename", "Renomear")
                },
                Ink::On,
            ),
        ],
    );
    buttons.extend(btns);
    let count_st = Ui::new(12.0 * s, BOOK_DIM);
    font.text(
        canvas,
        rx,
        btn_top - 10.0 * s - count_st.line_h(),
        count_st,
        &format!("slot {} / {}", pause.page + 1, pause.captures.max(1)),
    );

    // "Voltar ao jogo" com a tecla B, embaixo do livro (some ao escrever).
    if pause.draft.is_none() {
        let (cx, cy, cw, chh) = (ax + 289.0 * s, ay + 586.0 * s, 250.0 * s, 40.0 * s);
        round_rect(
            canvas,
            cx,
            cy + 2.0 * s,
            cw,
            chh,
            10.0 * s,
            (59, 40, 115, 255),
        );
        round_rect_vgradient(
            canvas,
            cx,
            cy,
            cw,
            chh,
            10.0 * s,
            (138, 111, 214),
            (91, 64, 166),
        );
        canvas.set_draw_color(Color::RGB(169, 147, 234));
        let _ = canvas.fill_rect(Rect::new(
            (cx + 6.0 * s) as i32,
            cy as i32 + 1,
            (cw - 12.0 * s) as u32,
            1,
        ));
        let st = Ui::new(14.0 * s, (243, 239, 255)).semi();
        let label = tr!("Back to game", "Voltar ao jogo");
        let total = measure(st, label) + 10.0 * s + 20.0 * s;
        let mid_y = cy + chh / 2.0;
        let tx = cx + (cw - total) / 2.0;
        let w = font.text_mid(canvas, tx, mid_y, st, label);
        let kx = tx + w + 10.0 * s;
        round_rect(
            canvas,
            kx,
            mid_y - 10.0 * s,
            20.0 * s,
            20.0 * s,
            10.0 * s,
            (228, 223, 215, 255),
        );
        font.text_in(
            canvas,
            Rect::new(
                kx as i32,
                (mid_y - 10.0 * s) as i32,
                (20.0 * s) as u32,
                (20.0 * s) as u32,
            ),
            Ui::new(10.0 * s, (27, 25, 22)).bold(),
            "B",
        );
        buttons.push((
            PanelButton::PauseContinue,
            Rect::new(cx as i32, cy as i32, cw as u32, chh as u32),
        ));
    }

    buttons
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_always_fits_inside_the_glass() {
        for (w, h) in [(828, 621), (1171, 878), (1404, 878), (600, 900), (320, 240)] {
            let glass = Rect::new(46, 44, w, h);
            let a = pause_area(glass);
            assert!(a.left() >= glass.left() && a.right() <= glass.right());
            assert!(a.top() >= glass.top() && a.bottom() <= glass.bottom());
        }
    }
}
