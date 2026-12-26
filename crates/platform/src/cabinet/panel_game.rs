//! O painel lateral durante o jogo, de cima para baixo: a logo, os
//! comandos, as notas fixadas, o console e a faixa do pé (a sessão à
//! esquerda, os cheats à direita). Com notas e
//! pouca altura, os comandos viram 4 blocos (board "DeckGame"). 16 entre
//! os blocos; o console e o visor ficam sempre encostados no pé.

use super::panel_shelf::{caption, INK, TEXT, TILE_BG, TILE_BORDER};
use super::ui_font::{ellipsize, measure, wrap, Fonts, Ui};
use super::ui_shapes::{arc, round_rect, round_rect_border, stroke};
use super::*;

const GAP: f32 = 16.0;
const LCD_H: f32 = 44.0;
const PAD: i32 = 20;
const ICON_INK: (u8, u8, u8) = (189, 183, 174);

/// O ícone de um comando, no desenho dos SVG do protótipo (caixa de 24,
/// traço de 1,8), em `size` px centrado em (cx, cy).
pub(super) fn command_icon(
    canvas: &mut WindowCanvas,
    kind: PanelButton,
    cx: f32,
    cy: f32,
    size: f32,
    c: (u8, u8, u8),
) {
    let k = size / 24.0;
    let p = |x: f32, y: f32| (cx + (x - 12.0) * k, cy + (y - 12.0) * k);
    let line = |pts: &[(f32, f32)]| pts.iter().map(|&(x, y)| p(x, y)).collect::<Vec<_>>();
    let arc_k = |acx: f32, acy: f32, r: f32, a0: f32, a1: f32| {
        arc(acx, acy, r, a0, a1)
            .into_iter()
            .map(|(x, y)| p(x, y))
            .collect::<Vec<_>>()
    };
    let lines: Vec<Vec<(f32, f32)>> = match kind {
        PanelButton::Notebook => {
            let mut body = arc_k(6.0, 5.0, 2.0, 180.0, 270.0);
            body.extend(line(&[(19.0, 3.0), (19.0, 19.0), (6.0, 19.0)]));
            body.extend(arc_k(6.0, 21.0, 2.0, 270.0, 180.0));
            body.push(p(4.0, 5.0));
            vec![
                body,
                line(&[(4.0, 19.0), (4.0, 5.0)]),
                line(&[(9.0, 7.0), (15.0, 7.0)]),
            ]
        }
        PanelButton::PrintScreen => vec![
            line(&[
                (4.0, 8.0),
                (7.0, 8.0),
                (9.0, 5.0),
                (15.0, 5.0),
                (17.0, 8.0),
                (20.0, 8.0),
                (20.0, 19.0),
                (4.0, 19.0),
                (4.0, 8.0),
            ]),
            arc_k(12.0, 13.0, 3.5, 0.0, 360.0),
        ],
        PanelButton::SaveState => vec![
            line(&[(12.0, 4.0), (12.0, 15.0)]),
            line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]),
            line(&[(5.0, 19.0), (19.0, 19.0)]),
        ],
        PanelButton::LoadState => vec![
            line(&[(12.0, 15.0), (12.0, 4.0)]),
            line(&[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)]),
            line(&[(5.0, 19.0), (19.0, 19.0)]),
        ],
        PanelButton::ConsoleManual => {
            let mut body = arc_k(6.0, 5.0, 2.0, 180.0, 270.0);
            body.extend(line(&[(19.0, 3.0), (19.0, 19.0), (6.0, 19.0)]));
            body.extend(arc_k(6.0, 21.0, 2.0, 270.0, 180.0));
            body.push(p(4.0, 5.0));
            vec![body, line(&[(4.0, 19.0), (4.0, 5.0)])]
        }
        PanelButton::Settings => vec![
            arc_k(12.0, 12.0, 3.0, 0.0, 360.0),
            line(&[(12.0, 3.0), (12.0, 6.0)]),
            line(&[(12.0, 18.0), (12.0, 21.0)]),
            line(&[(3.0, 12.0), (6.0, 12.0)]),
            line(&[(18.0, 12.0), (21.0, 12.0)]),
            line(&[(5.6, 5.6), (7.7, 7.7)]),
            line(&[(16.3, 16.3), (18.4, 18.4)]),
            line(&[(5.6, 18.4), (7.7, 16.3)]),
            line(&[(16.3, 7.7), (18.4, 5.6)]),
        ],
        _ => vec![arc_k(12.0, 12.0, 6.0, 0.0, 360.0)],
    };
    stroke(canvas, &lines, 1.8 * k, c);
}

/// O rótulo curto do comando no bloco compacto (Notes / Shot / Save /
/// Load).
fn short_label(kind: PanelButton, label: &str) -> &str {
    match kind {
        PanelButton::Notebook => tr!("Notes", "Notas"),
        PanelButton::PrintScreen => tr!("Shot", "Print"),
        PanelButton::SaveState => tr!("Save", "Salvar"),
        PanelButton::LoadState => tr!("Load", "Carregar"),
        _ => label,
    }
}

/// Altura do seletor de fixados e largura do vão do contador.
const STEP_H: f32 = 24.0;
const STEP_MID: f32 = 44.0;
const STEP_W: f32 = STEP_H * 2.0 + STEP_MID;

/// O seletor "‹ 1 / 3 ›" no pé do papel, encostado à direita em `right`:
/// dois botões redondos cor de tinta em volta do contador. Devolve as áreas
/// de clique (anterior, próximo), um pouco maiores que os botões.
fn pin_stepper(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    right: f32,
    top: f32,
    (pos, count): (usize, usize),
    paper: (u8, u8, u8),
) -> (Rect, Rect) {
    let x = right - STEP_W;
    let mid = top + STEP_H / 2.0;
    round_rect(
        canvas,
        x,
        top,
        STEP_W,
        STEP_H,
        STEP_H / 2.0,
        (46, 40, 30, 30),
    );
    let r = Rect::new(x as i32, top as i32, STEP_W as u32, STEP_H as u32);
    let st = Ui::new(12.0, (74, 66, 50)).semi();
    font.text_in(canvas, r, st, &format!("{pos} / {count}"));
    for (bx, dir) in [(x, -1.0f32), (right - STEP_H, 1.0)] {
        round_rect(
            canvas,
            bx,
            top,
            STEP_H,
            STEP_H,
            STEP_H / 2.0,
            (46, 40, 30, 255),
        );
        let cx = bx + STEP_H / 2.0;
        let tip = (cx + 2.2 * dir, mid);
        let back = cx - 2.2 * dir;
        stroke(
            canvas,
            &[vec![(back, mid - 4.5), tip, (back, mid + 4.5)]],
            2.0,
            paper,
        );
    }
    let hit = |bx: f32| {
        Rect::new(
            bx as i32 - 4,
            top as i32 - 4,
            STEP_H as u32 + 8,
            STEP_H as u32 + 8,
        )
    };
    (hit(x), hit(right - STEP_H))
}

/// O papel com sombra (0 6px 14px rgba(0,0,0,.5)).
fn paper(canvas: &mut WindowCanvas, x: f32, y: f32, w: f32, h: f32, c: (u8, u8, u8)) {
    for i in 0..10 {
        let a = (38.0 * (1.0 - i as f32 / 10.0)) as u8;
        round_rect(
            canvas,
            x - i as f32 * 0.6,
            y + 6.0 - i as f32 * 0.4,
            w + i as f32 * 1.2,
            h + i as f32 * 1.0,
            (i as f32).max(1.0),
            (0, 0, 0, a),
        );
    }
    canvas.set_draw_color(Color::RGB(c.0, c.1, c.2));
    let _ = canvas.fill_rect(Rect::new(x as i32, y as i32, w as u32, h as u32));
}

/// Onde o console fica no painel do jogo: logo acima do visor da sessão. A
/// cena do sopro tira o cartucho daqui.
pub(super) fn console_rect(panel: Rect) -> Rect {
    let w = panel.width().saturating_sub(2 * PAD as u32).max(1);
    let h = console_face_height(w);
    let bottom = panel.bottom() - PAD - (LCD_H + GAP) as i32;
    Rect::new(panel.x() + PAD, bottom - h as i32, w, h)
}

pub(super) fn draw_game_column(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    images: &ImageMap,
    panel: &PanelInfo,
    rect: Rect,
    session: Duration,
) -> Vec<(PanelButton, Rect)> {
    let pad = PAD;
    let x = rect.x() + pad;
    let w = rect.width() as i32 - pad * 2;
    let (xf, wf) = (x as f32, w as f32);
    let text = panel.text_note.as_deref().filter(|t| !t.trim().is_empty());
    let has_pins = panel.has_note_thumb || text.is_some();
    let mut cy = (rect.y() + pad) as f32;
    let n_cmds = panel
        .commands
        .iter()
        .filter(|(k, _)| {
            !matches!(
                k,
                PanelButton::Power | PanelButton::Eject | PanelButton::Reset
            )
        })
        .count();
    // Os comandos ficam sempre agrupados, com ou sem nota fixada: em duas
    // colunas no painel largo (tela cheia), ou em 4 blocos (board "Pinned")
    // quando o resto mais as notas não cabe na altura. A conta reserva o
    // lugar das notas mesmo sem nenhuma, para fixar não mexer no painel.
    let cols = if wf >= 420.0 { 2 } else { 1 };
    let logo_max = (wf * 0.65).max(270.0).min(wf);
    let compact = {
        let logo_h = images
            .get(&PANEL_LOGO_IMG)
            .filter(|_| panel.has_logo)
            .map(|i| (logo_max * i.h as f32 / i.w.max(1) as f32).min(120.0))
            .unwrap_or(30.0);
        let list_h = if n_cmds == 0 {
            0.0
        } else {
            Ui::new(11.0, INK).line_h() + 8.0 + 2.0 + 45.0 * n_cmds.div_ceil(cols) as f32 - 1.0
                + GAP
        };
        // a legenda + o print e a nota lado a lado, com legenda e seletor
        let pins_h = 21.0 + 246.0;
        let full = logo_h + GAP + console_face_height(w as u32) as f32 + GAP + list_h + pins_h;
        let room = (rect.bottom() - pad) as f32 - LCD_H - GAP - cy;
        full > room
    };

    // 1. A logo (220 no painel compacto), centrada, altura natural.
    match images
        .get(&PANEL_LOGO_IMG)
        .filter(|_| panel.has_logo)
        .map(|i| (i.w, i.h))
    {
        Some((iw, ih)) => {
            let lw = if compact { 220.0f32.min(wf) } else { logo_max };
            let lh = (lw * ih as f32 / iw.max(1) as f32).min(if compact { 90.0 } else { 120.0 });
            let lw = lh * iw as f32 / ih.max(1) as f32;
            draw_image_absolute(
                canvas,
                images,
                PANEL_LOGO_IMG,
                (xf + (wf - lw) / 2.0) as i32,
                cy as i32,
                lw as u32,
                lh as u32,
            );
            cy += lh;
        }
        None => {
            cy = font.wrapped(
                canvas,
                xf,
                cy,
                wf,
                0.0,
                Ui::new(20.0, INK).bold(),
                &panel.title,
            );
        }
    }
    cy += GAP;

    // O visor da sessão no pé e o console logo acima; os comandos e as notas
    // ficam entre a logo e ele.
    let mut buttons = Vec::new();
    let lcd_top = (rect.bottom() - pad) as f32 - LCD_H;
    let console = console_rect(rect);
    let limit = console.y() as f32 - GAP;

    // 2. Comandos.
    let commands: Vec<&(PanelButton, String)> = panel
        .commands
        .iter()
        .filter(|(k, _)| {
            !matches!(
                k,
                PanelButton::Power | PanelButton::Eject | PanelButton::Reset
            )
        })
        .collect();
    let icon_ink = if panel.powered {
        ICON_INK
    } else {
        (111, 106, 99)
    };
    if compact && !commands.is_empty() && cy + 48.0 <= limit {
        let n = commands.len() as f32;
        let cw = (wf - 8.0 * (n - 1.0)) / n;
        for (i, (kind, label)) in commands.iter().enumerate() {
            let bx = xf + i as f32 * (cw + 8.0);
            round_rect_border(
                canvas,
                bx,
                cy,
                cw,
                48.0,
                10.0,
                1.0,
                (TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2, 255),
                (TILE_BG.0, TILE_BG.1, TILE_BG.2, 255),
            );
            // ícone de 18 + 4 + texto de 10, centrados juntos
            let st = Ui::new(
                10.0,
                if panel.powered {
                    (201, 195, 185)
                } else {
                    (111, 106, 99)
                },
            );
            let block = 18.0 + 4.0 + st.line_h();
            let top = cy + (48.0 - block) / 2.0;
            command_icon(canvas, *kind, bx + cw / 2.0, top + 9.0, 18.0, icon_ink);
            let l = ellipsize(st, short_label(*kind, label), cw - 6.0);
            let lw = measure(st, &l);
            font.text(canvas, bx + (cw - lw) / 2.0, top + 22.0, st, &l);
            buttons.push((*kind, Rect::new(bx as i32, cy as i32, cw as u32, 48)));
        }
        cy += 48.0 + GAP;
    } else if !commands.is_empty() {
        let cap_h = Ui::new(11.0, INK).line_h() + 8.0;
        let fit = (((limit - cy - cap_h - 2.0) + 1.0) / 45.0).floor().max(0.0) as usize;
        let shown: Vec<_> = commands.into_iter().take(fit * cols).collect();
        if !shown.is_empty() {
            cy = caption(font, canvas, xf, cy, tr!("Commands", "Comandos")) + 8.0;
            let lines = shown.len().div_ceil(cols);
            let card_h = 2.0 + 44.0 * lines as f32 + (lines as f32 - 1.0);
            let col_w = wf / cols as f32;
            round_rect_border(
                canvas,
                xf,
                cy,
                wf,
                card_h,
                10.0,
                1.0,
                (TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2, 255),
                (TILE_BG.0, TILE_BG.1, TILE_BG.2, 255),
            );
            for (i, (kind, label)) in shown.into_iter().enumerate() {
                let (line, col) = (i / cols, i % cols);
                let bx = xf + col as f32 * col_w;
                let ry = cy + 1.0 + 45.0 * line as f32;
                let mid = ry + 22.0;
                command_icon(canvas, *kind, bx + 1.0 + 14.0 + 9.0, mid, 18.0, icon_ink);
                let st = Ui::new(14.0, if panel.powered { TEXT } else { (111, 106, 99) });
                let tx = bx + 1.0 + 14.0 + 18.0 + 12.0;
                let l = ellipsize(st, label, col_w - (tx - bx) - 14.0);
                font.text_mid(canvas, tx, mid, st, &l);
                buttons.push((*kind, Rect::new(bx as i32, ry as i32, col_w as u32, 44)));
                if col == 0 && line + 1 < lines {
                    canvas.set_draw_color(Color::RGB(TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2));
                    let _ = canvas.fill_rect(Rect::new(x + 1, (ry + 44.0) as i32, w as u32 - 2, 1));
                }
            }
            if cols == 2 {
                canvas.set_draw_color(Color::RGB(TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2));
                let mx = (xf + col_w) as i32;
                let _ = canvas.fill_rect(Rect::new(mx, cy as i32 + 1, 1, card_h as u32 - 2));
            }
            cy += card_h + GAP;
        }
    }

    // 3. Notas fixadas: o print num papel claro e a nota no papel amarelo.
    if !has_pins && cy + 21.0 + 68.0 <= limit {
        cy = caption(font, canvas, xf, cy, tr!("Pinned notes", "Notas fixadas")) + 8.0;
        round_rect_border(
            canvas,
            xf,
            cy,
            wf,
            68.0,
            10.0,
            1.0,
            (TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2, 255),
            (20, 19, 17, 255),
        );
        let lines = [
            (
                Ui::new(13.0, (154, 148, 139)),
                tr!(
                    "No pinned screenshots or notes",
                    "Não há print nem anotação fixados"
                ),
                25.0,
            ),
            (
                Ui::new(12.0, (111, 106, 99)),
                tr!("Pin them in the notebook", "Fixe pelo caderno de anotações"),
                45.0,
            ),
        ];
        for (st, line, dy) in lines {
            let l = ellipsize(st, line, wf - 16.0);
            let lw = measure(st, &l);
            font.text_mid(canvas, xf + (wf - lw) / 2.0, cy + dy, st, &l);
        }
    }
    if has_pins && cy + 60.0 <= limit {
        cy = caption(font, canvas, xf, cy, tr!("Pinned notes", "Notas fixadas")) + 8.0;
        let avail = limit - cy;
        let thumb = images.get(&PANEL_NOTE_IMG).filter(|_| panel.has_note_thumb);
        // Os dois fixados ficam lado a lado, para o print caber inteiro; um
        // só usa a largura toda.
        let both = thumb.is_some() && text.is_some();
        let photo_w = if both {
            ((wf - 10.0) * 0.58).round()
        } else {
            wf
        };
        let mut photo_h = 0.0;
        if let Some(img) = thumb {
            let caption_txt = panel.note_caption.trim();
            let many = panel.note_thumb_pos.1 > 1;
            let row_st = Ui::new(12.0, (46, 40, 30));
            // legenda e seletor na mesma linha quando o papel é largo
            let one_row = !both && many && !caption_txt.is_empty();
            let cap_h = if caption_txt.is_empty() || one_row {
                0.0
            } else {
                5.0 + row_st.line_h()
            };
            let step_h = if many { 6.0 + STEP_H } else { 0.0 };
            // o print inteiro, no 4:3 da TV
            let ih = ((photo_w - 16.0) * 0.75)
                .min(avail - 14.0 - cap_h - step_h)
                .floor();
            if ih >= 40.0 {
                let iw = (ih / 0.75).round();
                // sozinho, o papel encolhe com a imagem e fica centrado
                let pw = if both {
                    photo_w
                } else {
                    (iw + 16.0).max(240.0).min(wf)
                };
                let px = if both {
                    xf
                } else {
                    xf + ((wf - pw) / 2.0).round()
                };
                photo_h = 14.0 + ih + cap_h + step_h;
                let sheet = (228, 224, 214);
                paper(canvas, px, cy, pw, photo_h, sheet);
                img.copy_to(
                    canvas,
                    None,
                    Rect::new(
                        (px + (pw - iw) / 2.0) as i32,
                        (cy + 8.0) as i32,
                        iw as u32,
                        ih as u32,
                    ),
                );
                let below = cy + 8.0 + ih;
                if cap_h > 0.0 {
                    let l = ellipsize(row_st, caption_txt, pw - 16.0);
                    let mid = below + 5.0 + row_st.line_h() / 2.0;
                    font.text_mid(canvas, px + 8.0, mid, row_st, &l);
                }
                if many {
                    let top = below + cap_h + 6.0;
                    if one_row {
                        let l = ellipsize(row_st, caption_txt, pw - 16.0 - STEP_W - 10.0);
                        font.text_mid(canvas, px + 8.0, top + STEP_H / 2.0, row_st, &l);
                    }
                    let right = px + pw - 8.0;
                    let (prev, next) =
                        pin_stepper(font, canvas, right, top, panel.note_thumb_pos, sheet);
                    buttons.push((PanelButton::PanelPhotoPrev, prev));
                    buttons.push((PanelButton::PanelPhotoNext, next));
                }
            }
        }

        if let Some(t) = text {
            let (nx, nw) = if both && photo_h > 0.0 {
                (xf + photo_w + 10.0, wf - photo_w - 10.0)
            } else {
                (xf, wf)
            };
            let note_st = Ui::new(13.0, (46, 40, 30));
            let note_lh = 13.0 * 1.35;
            let side = if both { 10.0 } else { 14.0 };
            let lines = wrap(note_st, t, nw - side * 2.0);
            let many = panel.text_note_pos.1 > 1;
            let foot = if many { STEP_H + 12.0 } else { 8.0 };
            let max_lines = ((avail - 16.0 - foot) / note_lh + 0.01).floor().max(0.0) as usize;
            if max_lines > 0 {
                let mut shown: Vec<String> = lines.iter().take(max_lines).cloned().collect();
                if lines.len() > max_lines {
                    if let Some(last) = shown.last_mut() {
                        *last = ellipsize(note_st, &format!("{last}…"), nw - side * 2.0);
                    }
                }
                // ao lado do print, o papel acompanha a altura dele
                let h = (16.0 + note_lh * shown.len() as f32 + foot).max(photo_h);
                let sheet = (240, 226, 150);
                paper(canvas, nx, cy, nw, h, sheet);
                canvas.set_draw_color(Color::RGB(222, 202, 118));
                let _ = canvas.fill_rect(Rect::new(nx as i32, cy as i32, nw as u32, 8));
                let mut ly = cy + 16.0;
                for l in &shown {
                    font.text_mid(canvas, nx + side, ly + note_lh / 2.0, note_st, l);
                    ly += note_lh;
                }
                if many {
                    let (right, top) = (nx + nw - 8.0, cy + h - 6.0 - STEP_H);
                    let (prev, next) =
                        pin_stepper(font, canvas, right, top, panel.text_note_pos, sheet);
                    buttons.push((PanelButton::PanelTextPrev, prev));
                    buttons.push((PanelButton::PanelTextNext, next));
                }
            }
        }
    }

    // 4. O console, sempre no mesmo lugar: encostado no visor da sessão.
    let (t, ejecting) = panel.cartridge_motion.unwrap_or((1.0, false));
    buttons.extend(draw_console_face(
        canvas,
        font,
        images,
        console,
        if panel.has_cartridge { t } else { 0.0 },
        ejecting,
        panel.powered,
        panel.reset_pressed,
        tr!("EJECT", "EJETAR"),
    ));

    // 5. A faixa do pé. À esquerda, o visor da sessão: poço escuro com
    // "SESSION" em cima do tempo em lilás, na largura de "0:00:00" para não
    // mudar de tamanho quando passa de uma hora.
    let secs = session.as_secs();
    let stamp = if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    };
    let cap = Ui::new(9.0, (138, 133, 126)).semi().track(0.16);
    let cap_text = tr!("SESSION", "SESSÃO").to_uppercase();
    let digits = Ui::new(22.0, (182, 169, 238)).lcd();
    let sw = measure(digits, "0:00:00")
        .max(measure(digits, &stamp))
        .max(measure(cap, &cap_text))
        + 24.0;
    round_rect(canvas, xf, lcd_top + 1.0, sw, LCD_H, 8.0, (46, 43, 39, 255));
    round_rect(canvas, xf, lcd_top, sw, LCD_H, 8.0, (12, 11, 10, 255));
    for (k, a) in [(0.0, 200u8), (1.0, 120), (2.0, 60), (3.0, 25)] {
        canvas.set_draw_color(Color::RGBA(0, 0, 0, a));
        let _ = canvas.fill_rect(Rect::new(x + 6, (lcd_top + k) as i32, sw as u32 - 12, 1));
    }
    let dx = xf + 12.0;
    font.text_mid(canvas, dx, lcd_top + 12.0, cap, &cap_text);
    let mid = lcd_top + 29.0;
    // o brilho do fósforo (text-shadow 0 0 8px)
    for (ox, oy, a) in [
        (-1.5, 0.0, 60u8),
        (1.5, 0.0, 60),
        (0.0, -1.5, 60),
        (0.0, 1.5, 60),
    ] {
        font.text_mid(canvas, dx + ox, mid + oy, digits.alpha(a), &stamp);
    }
    font.text_mid(canvas, dx, mid, digits, &stamp);

    draw_cheats(canvas, font, panel, xf + sw + 14.0, xf + wf, lcd_top);

    buttons
}

/// Os cheats valendo agora, encostados à direita da faixa do pé: a luz
/// verde e quantos (sem os nomes, que não cabem quando são muitos);
/// apagada, a dica de como ligar ou "nenhum".
fn draw_cheats(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    panel: &PanelInfo,
    left: f32,
    right: f32,
    top: f32,
) {
    const LED_W: f32 = 18.0;
    let on = panel.cheats.iter().filter(|(_, on)| *on).count();
    let lit = on > 0;
    let quiet = Ui::new(12.0, (154, 148, 139));
    let room = (right - left - LED_W).max(1.0);
    let (first, second) = match on {
        0 => {
            let text = match &panel.cheat_hint {
                Some(hint) => hint.clone(),
                None => tr!("No cheats on", "Nenhum cheat ligado").to_string(),
            };
            let mut lines = wrap(quiet, &text, room).into_iter();
            let first = lines.next().unwrap_or_default();
            let rest = lines.collect::<Vec<_>>().join(" ");
            (first, rest)
        }
        1 => (
            tr!("1 cheat on", "1 cheat ligado").to_string(),
            String::new(),
        ),
        n => (
            tr!(format!("{n} cheats on"), format!("{n} cheats ligados")),
            String::new(),
        ),
    };
    let st = if lit {
        Ui::new(13.0, TEXT).semi()
    } else {
        quiet
    };
    let first = ellipsize(st, &first, room);
    let mid = top + if second.is_empty() { LCD_H / 2.0 } else { 14.0 };
    let tx = right - measure(st, &first);
    let led_x = tx - LED_W + 4.0;
    if lit {
        round_rect(
            canvas,
            led_x - 3.0,
            mid - 7.0,
            14.0,
            14.0,
            7.0,
            (61, 220, 90, 60),
        );
    }
    let led = if lit {
        (61, 220, 90, 255)
    } else {
        (62, 58, 53, 255)
    };
    round_rect(canvas, led_x, mid - 4.0, 8.0, 8.0, 4.0, led);
    font.text_mid(canvas, tx, mid, st, &first);
    if !second.is_empty() {
        let second = ellipsize(quiet, &second, right - left);
        let sx = right - measure(quiet, &second);
        font.text_mid(canvas, sx, top + 31.0, quiet, &second);
    }
}

/// A tecla do controle num rótulo (o "A" do Game Shelf, o "START" das
/// Configurações): pílula clara de 20 px com a letra escura. Devolve a
/// largura.
fn keycap(font: &mut Fonts, canvas: &mut WindowCanvas, x: f32, mid: f32, label: &str) -> f32 {
    let st = Ui::new(10.0, (27, 25, 22)).bold();
    let w = (measure(st, label) + 10.0).max(20.0);
    round_rect(canvas, x, mid - 10.0, w, 20.0, 10.0, (228, 223, 215, 255));
    font.text_in(
        canvas,
        Rect::new(
            x.round() as i32,
            (mid - 10.0).round() as i32,
            w.round() as u32,
            20,
        ),
        st,
        label,
    );
    w
}

/// O painel da tela inicial (board Home): a logo do console, o botão
/// roxo da estante, a lista com o manual e as configurações, o console
/// desligado e sem cartucho — no mesmo lugar do painel do jogo — e, no pé,
/// as versões do app e do snes9x.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_home_column(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    images: &ImageMap,
    rect: Rect,
    idle_core_prompt: Option<&str>,
    dev_mode: bool,
    core_status: Option<&str>,
    tv_on: bool,
    nameplate: &str,
) -> Vec<(PanelButton, Rect)> {
    let pad = PAD;
    let x = rect.x() + pad;
    let w = rect.width() as i32 - pad * 2;
    let (xf, wf) = (x as f32, w as f32);
    let mut buttons = Vec::new();
    let mut cy = (rect.y() + pad) as f32 + 8.0;

    // 1. A logo do console, 270 de largura.
    match images.get(&PANEL_CONSOLE_LOGO_IMG).map(|i| (i.w, i.h)) {
        Some((iw, ih)) => {
            let lw = 270.0f32.min(wf);
            let lh = lw * ih as f32 / iw.max(1) as f32;
            draw_image_absolute(
                canvas,
                images,
                PANEL_CONSOLE_LOGO_IMG,
                (xf + (wf - lw) / 2.0).round() as i32,
                cy.round() as i32,
                lw.round() as u32,
                lh.round() as u32,
            );
            cy += lh;
        }
        None => {
            cy = font.wrapped(canvas, xf, cy, wf, 0.0, Ui::new(20.0, INK).bold(), BRAND);
        }
    }
    cy += GAP + 4.0;

    // 2. O botão da estante, roxo, com a tecla A.
    let shelf = Rect::new(x, cy as i32, w as u32, 52);
    super::panel_shelf::accent_button(font, canvas, shelf, "");
    let st = Ui::new(15.0, (243, 239, 255)).semi().track(0.08);
    let label = tr!("GAME SHELF", "ESTANTE DE GAMES");
    let lw = measure(st, label);
    let cap_w = (measure(Ui::new(10.0, INK).bold(), "A") + 10.0).max(20.0);
    let total = lw + 10.0 + cap_w;
    let lx = xf + (wf - total) / 2.0;
    let mid = cy + 26.0;
    font.text_mid(canvas, lx, mid, st, label);
    keycap(font, canvas, lx + lw + 10.0, mid, "A");
    buttons.push((PanelButton::Insert, shelf));
    cy += 52.0;
    // A estante mora no tubo: com a TV desligada, o aviso logo abaixo.
    if !tv_on {
        let hint = tr!(
            "turn the TV on to open the shelf",
            "ligue a TV para abrir a estante"
        );
        let hs = Ui::new(12.0, (154, 148, 139));
        let hw = measure(hs, hint);
        font.text(canvas, xf + (wf - hw) / 2.0, cy + 8.0, hs, hint);
        cy += 8.0 + hs.line_h();
    }
    cy += GAP;

    // 3. A lista: manual do console e configurações.
    let rows: [(PanelButton, &str, Option<&str>); 2] = [
        (
            PanelButton::ConsoleManual,
            tr!("Console manual", "Manual do console"),
            None,
        ),
        (
            PanelButton::Settings,
            tr!("Settings", "Configurações"),
            Some("START"),
        ),
    ];
    let card_h = 2.0 + 44.0 * 2.0 + 1.0;
    round_rect_border(
        canvas,
        xf,
        cy,
        wf,
        card_h,
        10.0,
        1.0,
        (TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2, 255),
        (TILE_BG.0, TILE_BG.1, TILE_BG.2, 255),
    );
    let mut ry = cy + 1.0;
    for (i, (kind, label, cap)) in rows.into_iter().enumerate() {
        let mid = ry + 22.0;
        command_icon(canvas, kind, xf + 1.0 + 14.0 + 9.0, mid, 18.0, ICON_INK);
        let mut tx = xf + 1.0 + 14.0 + 18.0 + 12.0;
        if let Some(c) = cap {
            tx += keycap(font, canvas, tx, mid, c) + 12.0;
        }
        let st = Ui::new(14.0, TEXT);
        let l = ellipsize(st, label, wf - (tx - xf) - 14.0);
        font.text_mid(canvas, tx, mid, st, &l);
        buttons.push((kind, Rect::new(x, ry as i32, w as u32, 44)));
        ry += 44.0;
        if i == 0 {
            canvas.set_draw_color(Color::RGB(TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2));
            let _ = canvas.fill_rect(Rect::new(x + 1, ry as i32, w as u32 - 2, 1));
            ry += 1.0;
        }
    }
    cy += card_h + GAP;

    // 4. O console, desligado e com o slot vazio.
    let console = console_rect(rect);
    let _ = draw_console_face(
        canvas,
        font,
        images,
        console,
        0.0,
        false,
        false,
        false,
        tr!("EJECT", "EJETAR"),
    );

    // 5. O pé: a versão do app à esquerda, a do snes9x à direita.
    let foot = Ui::new(11.0, (111, 106, 99));
    let foot_top = (rect.bottom() - pad) as f32 - foot.line_h();
    let mut lines = nameplate.lines();
    let app = lines
        .next()
        .map(|l| l.replace(BRAND, "").trim().to_string())
        .unwrap_or_default();
    let core = lines.next().unwrap_or("").trim();
    font.text(canvas, xf, foot_top, foot, &app);
    let cw = measure(foot, core);
    font.text(canvas, xf + wf - cw, foot_top, foot, core);

    // Acima do corpo do console (148 de 280; sem cartucho, o resto do bloco
    // está vazio), de baixo para cima: o modo dev e o aviso do núcleo.
    let mut bottom = console.bottom() as f32 - wf * 148.0 / 280.0 - GAP;
    if dev_mode {
        let r = Rect::new(x, (bottom - 36.0) as i32, w as u32, 36);
        buttons.push((
            PanelButton::Dev,
            super::panel_shelf::soft_button(font, canvas, r, "Dev", true),
        ));
        bottom = r.y() as f32 - 8.0;
    }
    let warn_st = Ui::new(12.0, PANEL_WARN);
    if let Some(label) = idle_core_prompt {
        let r = Rect::new(x, (bottom - 36.0) as i32, w as u32, 36);
        let warn = tr!(
            "To play you need to download the snes9x core.",
            "Para jogar é necessário baixar o núcleo snes9x."
        );
        let lines = wrap(warn_st, warn, wf);
        let wy = r.y() as f32 - 6.0 - lines.len() as f32 * warn_st.line_h();
        if wy > cy {
            font.wrapped(canvas, xf, wy, wf, 0.0, warn_st, warn);
            buttons.push((
                PanelButton::CoreDownload,
                super::panel_shelf::soft_button(font, canvas, r, label, true),
            ));
        }
    } else if let Some(status) = core_status {
        let lines = wrap(warn_st, status, wf);
        let wy = bottom - lines.len() as f32 * warn_st.line_h();
        if wy > cy {
            font.wrapped(canvas, xf, wy, wf, 0.0, warn_st, status);
        }
    }
    buttons
}
