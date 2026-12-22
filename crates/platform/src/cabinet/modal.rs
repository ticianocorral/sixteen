//! O diálogo de escolha (salvar/carregar estado, slot do print, Menu do
//! jogo) e o campo de nome do print: um cartão escuro dentro do vidro da
//! TV, sobre o jogo parado — o mesmo cartão do board "Pick".

use super::pause::pause_area;
use super::ui_font::{ellipsize, measure, Ui};
use super::ui_shapes::{round_rect, round_rect_border, round_rect_vgradient};
use super::*;

const TITLE: (u8, u8, u8) = (182, 169, 238);
const TEXT: (u8, u8, u8) = (235, 231, 224);
const NOTE: (u8, u8, u8) = (154, 148, 139);
const OFF: (u8, u8, u8) = (111, 106, 99);

const PAD: f32 = 24.0;
const ROW: f32 = 38.0;
const ROW_GAP: f32 = 6.0;
const COL_GAP: f32 = 10.0;
const BTN: f32 = 38.0;
/// Linha do título + o respiro até as linhas; idem até o pé.
const HEAD: f32 = 16.0 + 18.0;
const FOOT: f32 = 18.0 - ROW_GAP + BTN;
/// O máximo de altura do cartão no vidro de 650: longe da curva do tubo.
const MAX_H: f32 = 570.0;

/// Mais de oito linhas vão em duas colunas (a navegação do controle usa a
/// mesma conta).
pub(super) fn modal_cols(n: usize) -> usize {
    if n > 8 {
        2
    } else {
        1
    }
}

/// "Slot 3 (vazio)" → ("Slot 3", "vazio"): a observação vai à direita.
fn split_note(label: &str) -> (&str, &str) {
    match label.strip_suffix(')').and_then(|l| l.rsplit_once(" (")) {
        Some((main, note)) => (main, note),
        None => (label, ""),
    }
}

/// Quantas linhas aparecem e a partir de qual.
fn page(modal: &ModalInfo, per_col: usize) -> (usize, usize) {
    let room = MAX_H - PAD * 2.0 - HEAD - FOOT;
    let visible = per_col.min((room / (ROW + ROW_GAP)) as usize);
    let mut first = modal.scroll.min(per_col - visible);
    if modal.cursor_on {
        // O destaque do controle manda: rola até ele aparecer.
        let line = modal.cursor % per_col;
        first = first.clamp((line + 1).saturating_sub(visible), line);
    }
    (visible, first)
}

fn card(canvas: &mut WindowCanvas, area: Rect, s: f32, w: f32, h: f32) -> (f32, f32) {
    let x = area.x() as f32 + (area.width() as f32 - w * s) / 2.0;
    let y = area.y() as f32 + (area.height() as f32 - h * s) / 2.0;
    // 0 24px 50px rgba(0,0,0,.7)
    for k in 0..10 {
        let e = (10 - k) as f32 * 2.4 * s;
        round_rect(
            canvas,
            x - e,
            y + 14.0 * s - e,
            w * s + 2.0 * e,
            h * s + 2.0 * e,
            14.0 * s + e,
            (0, 0, 0, 20),
        );
    }
    round_rect_border(
        canvas,
        x,
        y,
        w * s,
        h * s,
        14.0 * s,
        s.max(1.0),
        (58, 54, 49, 255),
        (28, 26, 23, 255),
    );
    (x + PAD * s, y + PAD * s)
}

/// Um botão do pé, encostado à direita em `right`: a tecla do controle e o
/// rótulo. Devolve o retângulo.
#[allow(clippy::too_many_arguments)]
fn button(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    right: f32,
    y: f32,
    s: f32,
    key: &str,
    label: &str,
    accent: bool,
) -> Rect {
    let ink = if accent { (243, 239, 255) } else { TEXT };
    let mut st = Ui::new(14.0 * s, ink);
    if accent {
        st = st.semi();
    }
    let cap = if key.is_empty() { 0.0 } else { 28.0 * s };
    let w = 32.0 * s + cap + measure(st, label);
    let (x, h, r) = (right - w, BTN * s, 10.0 * s);
    if accent {
        round_rect(canvas, x, y + 2.0 * s, w, h, r, (59, 40, 115, 255));
        round_rect_vgradient(canvas, x, y, w, h, r, (138, 111, 214), (91, 64, 166));
    } else {
        round_rect_border(
            canvas,
            x,
            y,
            w,
            h,
            r,
            s.max(1.0),
            (52, 48, 43, 255),
            (31, 29, 26, 255),
        );
    }
    let mid = y + h / 2.0;
    if !key.is_empty() {
        keycap(canvas, font, x + 16.0 * s, mid, s, key);
    }
    font.text_mid(canvas, x + 16.0 * s + cap, mid, st, label);
    Rect::new(x as i32, y as i32, w as u32, h as u32)
}

fn keycap(canvas: &mut WindowCanvas, font: &mut Fonts, x: f32, mid: f32, s: f32, key: &str) {
    let d = 20.0 * s;
    round_rect(
        canvas,
        x,
        mid - d / 2.0,
        d,
        d,
        d / 2.0,
        (228, 223, 215, 255),
    );
    let r = Rect::new(x as i32, (mid - d / 2.0) as i32, d as u32, d as u32);
    font.text_in(canvas, r, Ui::new(10.0 * s, (27, 25, 22)).bold(), key);
}

/// O cartão do diálogo dentro de `glass` (o vidro da TV). Sem diálogo, não
/// desenha nada. Devolve os botões para o hit-test.
pub(super) fn draw_modal(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    modal: Option<&ModalInfo>,
    glass: Rect,
) -> Vec<(PanelButton, Rect)> {
    let Some(modal) = modal else {
        return Vec::new();
    };
    canvas.set_blend_mode(BlendMode::Blend);
    let area = pause_area(glass);
    let s = area.width() as f32 / 828.0;
    if modal.draft.is_some() {
        return draw_name_step(canvas, font, modal, area, s);
    }

    let mut buttons = Vec::new();
    let cols = modal_cols(modal.rows.len());
    let per_col = modal.rows.len().div_ceil(cols).max(1);
    let (visible, first) = page(modal, per_col);
    let card_w = if cols == 2 { 580.0 } else { 400.0 };
    let card_h = PAD * 2.0 + HEAD + visible as f32 * (ROW + ROW_GAP) + FOOT;
    let (x, top) = card(canvas, area, s, card_w, card_h);
    let inner = (card_w - PAD * 2.0) * s;

    let title = Ui::new(12.0 * s, TITLE).semi().track(0.16);
    let text = ellipsize(title, &modal.title.to_uppercase(), inner);
    font.text(canvas, x, top, title, &text);

    let rows_top = top + HEAD * s;
    let col_w = (inner - COL_GAP * s * (cols - 1) as f32) / cols as f32;
    for (i, row) in modal.rows.iter().enumerate() {
        let line = i % per_col;
        if line < first || line >= first + visible {
            continue; // fora da página
        }
        let rx = x + (i / per_col) as f32 * (col_w + COL_GAP * s);
        let ry = rows_top + (line - first) as f32 * (ROW + ROW_GAP) * s;
        let on = modal.cursor_on && i == modal.cursor;
        let (border, fill) = if on {
            ((138, 111, 214, 255), (52, 43, 68, 255))
        } else {
            ((44, 41, 37, 255), (35, 32, 29, 255))
        };
        round_rect_border(
            canvas,
            rx,
            ry,
            col_w,
            ROW * s,
            10.0 * s,
            s.max(1.0),
            border,
            fill,
        );
        let mid = ry + ROW * s / 2.0;
        let (main, note) = split_note(&row.label);
        let ink = if row.enabled { TEXT } else { OFF };
        let note_ink = if row.enabled { NOTE } else { OFF };
        let right = rx + col_w - 14.0 * s;
        let mut room = col_w - 28.0 * s;
        if !note.is_empty() {
            room -= font.text_right(canvas, right, mid, Ui::new(12.0 * s, note_ink), note);
            room -= 10.0 * s;
        }
        let st = Ui::new(14.0 * s, ink);
        let main = ellipsize(st, main, room);
        font.text_mid(canvas, rx + 14.0 * s, mid, st, &main);
        buttons.push((
            PanelButton::ModalSlot(i as u16),
            Rect::new(rx as i32, ry as i32, col_w as u32, (ROW * s) as u32),
        ));
    }

    let fy = top + (card_h - PAD * 2.0 - BTN) * s;
    let cancel = tr!("Cancel", "Cancelar");
    let r = button(canvas, font, x + inner, fy, s, "B", cancel, false);
    buttons.push((PanelButton::ModalCancel, r));
    if visible < per_col {
        // Lista maior que o cartão: as setas de rolagem no pé, à esquerda.
        let w = measure(Ui::new(14.0 * s, TEXT), "▲") + 32.0 * s;
        let up = button(canvas, font, x + w, fy, s, "", "▲", false);
        let down = button(canvas, font, x + w * 2.0 + 8.0 * s, fy, s, "", "▼", false);
        buttons.push((PanelButton::ModalScrollUp, up));
        buttons.push((PanelButton::ModalScrollDown, down));
    } else if modal.cursor_on {
        let mid = fy + BTN * s / 2.0;
        keycap(canvas, font, x, mid, s, "A");
        let st = Ui::new(12.0 * s, NOTE);
        font.text_mid(canvas, x + 28.0 * s, mid, st, tr!("choose", "escolher"));
    }
    buttons
}

/// O segundo passo do print: o campo de nome, com Salvar e Cancelar.
fn draw_name_step(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    modal: &ModalInfo,
    area: Rect,
    s: f32,
) -> Vec<(PanelButton, Rect)> {
    const FIELD: f32 = 46.0;
    let draft = modal.draft.as_deref().unwrap_or("");
    let card_w = 480.0;
    let card_h = PAD * 2.0 + HEAD + FIELD + 18.0 + BTN;
    let (x, top) = card(canvas, area, s, card_w, card_h);
    let inner = (card_w - PAD * 2.0) * s;
    let title = Ui::new(12.0 * s, TITLE).semi().track(0.16);
    let text = ellipsize(title, &modal.draft_heading.to_uppercase(), inner);
    font.text(canvas, x, top, title, &text);

    let y = top + HEAD * s;
    round_rect_border(
        canvas,
        x,
        y,
        inner,
        FIELD * s,
        10.0 * s,
        1.5 * s,
        (138, 111, 214, 255),
        (12, 11, 10, 255),
    );
    let mid = y + FIELD * s / 2.0;
    let count = format!("{}/{}", draft.chars().count(), modal.draft_limit);
    let cst = Ui::new(12.0 * s, NOTE);
    let cw = font.text_right(canvas, x + inner - 14.0 * s, mid, cst, &count);
    // Nome comprido: o fim, onde se digita, fica sempre à vista.
    let st = Ui::new(16.0 * s, TEXT);
    let room = inner - 28.0 * s - cw - 14.0 * s;
    let mut shown = draft;
    while measure(st, shown) > room {
        let mut cs = shown.chars();
        cs.next();
        shown = cs.as_str();
    }
    let tw = font.text_mid(canvas, x + 14.0 * s, mid, st, shown);
    round_rect(
        canvas,
        x + 14.0 * s + tw + 2.0 * s,
        mid - 10.0 * s,
        2.0 * s,
        20.0 * s,
        0.0,
        (182, 169, 238, 255),
    );

    let fy = y + (FIELD + 18.0) * s;
    let right = x + inner;
    let save = tr!("Save", "Salvar");
    let confirm = button(canvas, font, right, fy, s, "", save, true);
    let label = tr!("Cancel", "Cancelar");
    let right = confirm.x() as f32 - 10.0 * s;
    let cancel = button(canvas, font, right, fy, s, "", label, false);
    vec![
        (PanelButton::ModalConfirm, confirm),
        (PanelButton::ModalCancel, cancel),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(n: usize, cursor: Option<usize>) -> ModalInfo {
        ModalInfo {
            title: String::new(),
            rows: (0..n)
                .map(|i| ModalRow {
                    label: i.to_string(),
                    enabled: true,
                })
                .collect(),
            scroll: 0,
            cursor: cursor.unwrap_or(0),
            cursor_on: cursor.is_some(),
            draft: None,
            draft_limit: 0,
            draft_heading: String::new(),
        }
    }

    #[test]
    fn save_and_print_slots_fit_without_scrolling() {
        for n in [9usize, 10, 15] {
            let per_col = n.div_ceil(modal_cols(n));
            assert_eq!(page(&info(n, None), per_col), (per_col, 0));
        }
    }

    #[test]
    fn a_long_list_scrolls_to_the_highlight() {
        let per_col = 40usize.div_ceil(modal_cols(40));
        let (visible, _) = page(&info(40, None), per_col);
        assert!(visible < per_col);
        let (_, first) = page(&info(40, Some(19)), per_col);
        assert_eq!(first + visible, per_col);
    }

    #[test]
    fn the_note_is_split_from_the_label() {
        assert_eq!(split_note("Slot 3 (vazio)"), ("Slot 3", "vazio"));
        assert_eq!(split_note("Slot 3"), ("Slot 3", ""));
    }
}
