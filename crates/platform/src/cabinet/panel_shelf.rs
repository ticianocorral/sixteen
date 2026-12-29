//! O painel lateral da estante, igual ao board "DeckShelf" do protótipo:
//! logo do jogo, abas num controle segmentado, a ficha chave/valor, os
//! blocos IGDB e HowLongToBeat lado a lado e, embaixo, Favoritar e
//! Configurações | Voltar. O roxo de destaque é do Jogar, sob a logo. Medidas em px do protótipo (painel de 320 com
//! 20 de respiro, coluna com 14 entre blocos).

use super::ui_font::{ellipsize, measure, Fonts, Ui};
use super::ui_shapes::{round_rect, round_rect_border, round_rect_vgradient, vgradient};
use super::*;

pub(super) const INK: (u8, u8, u8) = (241, 237, 230);
pub(super) const TEXT: (u8, u8, u8) = (235, 231, 224);
pub(super) const LABEL: (u8, u8, u8) = (154, 148, 139);
pub(super) const CAPTION: (u8, u8, u8) = (138, 133, 126);
pub(super) const RULE: (u8, u8, u8) = (42, 39, 35);
pub(super) const TILE_BG: (u8, u8, u8) = (31, 29, 26);
pub(super) const TILE_BORDER: (u8, u8, u8) = (44, 41, 37);
pub(super) const BTN_BORDER: (u8, u8, u8) = (52, 48, 43);

const GAP: f32 = 14.0;

/// O fundo do painel lateral: degradê de cima para baixo e os dois fios
/// da junção com a TV.
pub(super) fn draw_side_panel_bg(canvas: &mut WindowCanvas, rect: Rect) {
    canvas.set_blend_mode(BlendMode::Blend);
    vgradient(
        canvas,
        rect.x(),
        rect.y(),
        rect.width(),
        rect.height(),
        (26, 24, 22),
        (18, 17, 16),
    );
    canvas.set_draw_color(Color::RGB(46, 43, 39));
    let _ = canvas.fill_rect(Rect::new(rect.x(), rect.y(), 1, rect.height()));
    canvas.set_draw_color(Color::RGB(10, 9, 9));
    let _ = canvas.fill_rect(Rect::new(rect.x() + 1, rect.y(), 1, rect.height()));
}

/// O título de seção em versalete ("GENERAL INFORMATION").
pub(super) fn caption(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    x: f32,
    top: f32,
    s: &str,
) -> f32 {
    let st = Ui::new(11.0, CAPTION).semi().track(0.16);
    font.text(canvas, x, top, st, &s.to_uppercase());
    top + st.line_h()
}

/// Uma linha da ficha: rótulo à esquerda, valor à direita, fio embaixo
/// (menos na última). Devolve o y logo abaixo.
#[allow(clippy::too_many_arguments)]
pub(super) fn kv_row(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    x: f32,
    top: f32,
    w: f32,
    label: &str,
    value: &str,
    last: bool,
) -> f32 {
    let st = Ui::new(13.0, LABEL);
    let h = 7.0 + st.line_h() + 7.0;
    let mid = top + h / 2.0;
    let lw = font.text_mid(canvas, x + 2.0, mid, st, label);
    let vst = Ui::new(13.0, TEXT);
    let value = ellipsize(vst, value, w - 4.0 - lw - 12.0);
    font.text_right(canvas, x + w - 2.0, mid, vst, &value);
    let bottom = top + h;
    if !last {
        canvas.set_draw_color(Color::RGB(RULE.0, RULE.1, RULE.2));
        let _ = canvas.fill_rect(Rect::new(x as i32, bottom as i32, w as u32, 1));
        bottom + 1.0
    } else {
        bottom
    }
}

/// O botão neutro do protótipo: fundo #1f1d1a, borda #34302b, raio 10.
pub(super) fn soft_button(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    r: Rect,
    label: &str,
    enabled: bool,
) -> Rect {
    round_rect_border(
        canvas,
        r.x() as f32,
        r.y() as f32,
        r.width() as f32,
        r.height() as f32,
        10.0,
        1.0,
        (BTN_BORDER.0, BTN_BORDER.1, BTN_BORDER.2, 255),
        (TILE_BG.0, TILE_BG.1, TILE_BG.2, 255),
    );
    let st = Ui::new(13.0, if enabled { TEXT } else { (111, 106, 99) });
    let label = ellipsize(st, label, r.width() as f32 - 16.0);
    font.text_in(canvas, r, st, &label);
    r
}

/// O botão roxo de destaque (Jogar): degradê, sombra de 2 px e o fio
/// claro em cima.
pub(super) fn accent_button(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    r: Rect,
    label: &str,
) -> Rect {
    let (x, y, w, h) = (
        r.x() as f32,
        r.y() as f32,
        r.width() as f32,
        r.height() as f32,
    );
    round_rect(canvas, x, y + 2.0, w, h, 10.0, (59, 40, 115, 255));
    round_rect_vgradient(canvas, x, y, w, h, 10.0, (138, 111, 214), (91, 64, 166));
    // inset 0 1px 0 #a993ea: o fio de luz logo abaixo da borda de cima
    canvas.set_draw_color(Color::RGB(169, 147, 234));
    let _ = canvas.fill_rect(Rect::new(r.x() + 6, r.y() + 1, r.width() - 12, 1));
    let st = Ui::new(14.0, (243, 239, 255)).semi();
    font.text_in(canvas, r, st, label);
    r
}

pub(super) fn draw_shelf_panel(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    images: &ImageMap,
    panel: Option<&ShelfPanelInfo>,
    rect: Rect,
) -> Vec<(ShelfButton, Rect)> {
    if rect.width() == 0 {
        return Vec::new();
    }
    draw_side_panel_bg(canvas, rect);

    let pad = 20i32;
    let x = rect.x() + pad;
    let w = rect.width() as i32 - pad * 2;
    let xf = x as f32;
    let wf = w as f32;
    let mut buttons = Vec::new();

    // Embaixo: Favoritar (40) e, abaixo, Configurações | Voltar (36).
    let bottom = rect.bottom() - pad;
    let half = (w - 8) / 2;
    let settings_r = Rect::new(x, bottom - 36, half as u32, 36);
    let back_r = Rect::new(x + half + 8, bottom - 36, (w - half - 8) as u32, 36);
    buttons.push((
        ShelfButton::Settings,
        soft_button(
            font,
            canvas,
            settings_r,
            tr!("Settings", "Configurações"),
            true,
        ),
    ));
    buttons.push((
        ShelfButton::Back,
        soft_button(font, canvas, back_r, tr!("Back", "Voltar"), true),
    ));
    let mut top_of_actions = settings_r.y() - 8;
    if let Some(fav) = panel.and_then(|p| p.favorite) {
        let r = Rect::new(x, top_of_actions - 40, w as u32, 40);
        let label = if fav {
            tr!("★  Remove favorite", "★  Remover favorito")
        } else {
            tr!("★  Add favorite", "★  Favoritar")
        };
        buttons.push((
            ShelfButton::ToggleFavorite,
            soft_button(font, canvas, r, label, true),
        ));
        top_of_actions = r.y() - 8;
    }
    if let Some(working) = panel.and_then(|p| p.create_sixt) {
        let r = Rect::new(x, top_of_actions - 36, w as u32, 36);
        if working {
            soft_button(
                font,
                canvas,
                r,
                tr!("Creating .sixt…", "Criando .sixt…"),
                false,
            );
        } else {
            buttons.push((
                ShelfButton::CreateSixt,
                soft_button(font, canvas, r, tr!("Create .sixt", "Criar .sixt"), true),
            ));
        }
        top_of_actions = r.y() - 8;
    }
    let limit = (top_of_actions - 6) as f32;

    let Some(panel) = panel else {
        return buttons;
    };

    // A logo do jogo: 240 de largura, centrada, altura natural.
    let mut cy = rect.y() as f32 + pad as f32;
    match panel
        .logo_img
        .and_then(|id| images.get(&id).map(|i| (id, i.w, i.h)))
    {
        Some((id, iw, ih)) => {
            let lw = 240.0f32.min(wf);
            let lh = (lw * ih as f32 / iw.max(1) as f32).min(130.0);
            // Logo alta: a largura encolhe junto, para não achatar.
            let lw = lh * iw as f32 / ih.max(1) as f32;
            draw_image_absolute(
                canvas,
                images,
                id,
                x + ((wf - lw) / 2.0) as i32,
                cy as i32,
                lw as u32,
                lh as u32,
            );
            cy += lh;
        }
        None => {
            let st = Ui::new(20.0, INK).bold();
            cy = font.wrapped(canvas, xf, cy, wf, 0.0, st, &panel.title);
        }
    }
    cy += GAP;

    if panel.play {
        let r = Rect::new(x, cy as i32, w as u32, 40);
        buttons.push((
            ShelfButton::Play,
            accent_button(font, canvas, r, tr!("Play", "Jogar")),
        ));
        cy += 42.0 + GAP;
        // O histórico: só o jogo da linha e o botão, sem a ficha.
        if panel.favorite.is_none() {
            return buttons;
        }
    }

    // As abas: controle segmentado 2×2.
    let has = |s: PanelSection| match s {
        PanelSection::CapaTraseira => panel.backcover_img.is_some(),
        PanelSection::Cartucho => panel.cartridge_img.is_some(),
        PanelSection::Informacoes => {
            panel.release.is_some()
                || !panel.info.is_empty()
                || panel.hltb.is_some()
                || panel.igdb.is_some()
        }
        PanelSection::Manual => panel.manual_first_page.is_some(),
    };
    let tabs = [
        (PanelSection::Informacoes, tr!("information", "informações")),
        (
            PanelSection::CapaTraseira,
            tr!("back cover", "capa traseira"),
        ),
        (PanelSection::Manual, tr!("manual", "manual")),
        (PanelSection::Cartucho, tr!("cartridge", "cartucho")),
    ];
    let seg_h = 3.0 + 32.0 + 3.0 + 32.0 + 3.0;
    round_rect(canvas, xf, cy, wf, seg_h, 10.0, (12, 11, 10, 255));
    // inset 0 1px 3px: a sombra de cima do poço
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 120));
    let _ = canvas.fill_rect(Rect::new(x + 8, cy as i32, (w - 16) as u32, 1));
    let tab_w = (wf - 9.0) / 2.0;
    for (n, (sec, label)) in tabs.iter().enumerate() {
        let col = (n % 2) as f32;
        let row = (n / 2) as f32;
        let tx = xf + 3.0 + col * (tab_w + 3.0);
        let ty = cy + 3.0 + row * 35.0;
        let on = panel.section == *sec;
        if on {
            round_rect(canvas, tx, ty, tab_w, 32.0, 7.0, (58, 54, 49, 255));
            canvas.set_draw_color(Color::RGB(77, 72, 66));
            let _ = canvas.fill_rect(Rect::new(tx as i32 + 5, ty as i32, tab_w as u32 - 10, 1));
        }
        let st = if on {
            Ui::new(13.0, INK).semi()
        } else if has(*sec) {
            Ui::new(13.0, (163, 157, 148))
        } else {
            Ui::new(13.0, (92, 88, 82))
        };
        let r = Rect::new(tx as i32, ty as i32, tab_w as u32, 32);
        let label = ellipsize(st, label, tab_w - 8.0);
        font.text_in(canvas, r, st, &label);
        buttons.push((ShelfButton::PanelJump(*sec), r));
    }
    cy += seg_h + GAP;

    let body_top = cy;
    let image_tab = |id: Option<u64>, hit: ShelfButton| id.map(|id| (id, hit));
    let image = match panel.section {
        PanelSection::CapaTraseira => image_tab(panel.backcover_img, ShelfButton::Backcover),
        PanelSection::Cartucho => image_tab(panel.cartridge_img, ShelfButton::Cartridge),
        PanelSection::Manual => image_tab(panel.manual_first_page, ShelfButton::Manual),
        PanelSection::Informacoes => None,
    };
    let empty = match panel.section {
        PanelSection::CapaTraseira => tr!("no back cover", "sem capa traseira"),
        PanelSection::Cartucho => tr!("no cartridge", "sem cartucho"),
        PanelSection::Manual => tr!("no manual", "sem manual"),
        PanelSection::Informacoes => tr!("no information", "sem informações"),
    };

    if panel.section != PanelSection::Informacoes {
        match image {
            Some((id, hit)) => {
                let avail = (limit - body_top).max(1.0);
                let (iw, ih) = images.get(&id).map(|i| (i.w, i.h)).unwrap_or((1, 1));
                let scale = (wf / iw as f32).min(avail / ih as f32);
                let (dw, dh) = (iw as f32 * scale, ih as f32 * scale);
                let r = Rect::new(
                    x + ((wf - dw) / 2.0) as i32,
                    body_top as i32,
                    dw.max(1.0) as u32,
                    dh.max(1.0) as u32,
                );
                draw_image_absolute(canvas, images, id, r.x(), r.y(), r.width(), r.height());
                buttons.push((hit, r));
            }
            None => {
                font.text(canvas, xf, body_top, Ui::new(13.0, LABEL), empty);
            }
        }
        return buttons;
    }

    // Aba informações: a ficha e os blocos.
    let mut rows: Vec<(&str, &str)> = Vec::new();
    if let Some(release) = &panel.release {
        rows.push((tr!("released", "lançamento"), release));
    }
    for (l, v) in &panel.info {
        rows.push((l, v));
    }
    if rows.is_empty() && panel.igdb.is_none() && panel.hltb.is_none() {
        font.text(canvas, xf, body_top, Ui::new(13.0, LABEL), empty);
        return buttons;
    }
    let row_h = 7.0 + Ui::new(13.0, LABEL).line_h() + 7.0 + 1.0;
    let tiles_h = 70.0;
    let has_tiles = panel.igdb.is_some() || panel.hltb.is_some();
    let mut y = body_top;
    if !rows.is_empty() {
        y = caption(
            font,
            canvas,
            xf,
            y,
            tr!("General Information", "Informações Gerais"),
        ) + 6.0;
        // Quantas linhas cabem (os blocos ficam garantidos embaixo); o
        // `scroll` pula as primeiras.
        let room = limit - y - if has_tiles { GAP + tiles_h } else { 0.0 };
        let fit = ((room + 1.0) / row_h).floor().max(0.0) as usize;
        let start = if rows.len() > fit {
            panel.scroll.min(rows.len() - fit)
        } else {
            0
        };
        let shown: Vec<_> = rows.iter().skip(start).take(fit).collect();
        for (i, (l, v)) in shown.iter().enumerate() {
            y = kv_row(font, canvas, xf, y, wf, l, v, i + 1 == shown.len());
        }
        y += GAP;
    }
    if has_tiles && y + tiles_h <= limit + 1.0 {
        let tw = (wf - 10.0) / 2.0;
        let igdb = panel.igdb.as_ref().map(|i| {
            let (big, small) = match i.nota.split_once(" / ") {
                Some((a, b)) => (a.to_string(), format!(" / {b}")),
                None => (i.nota.clone(), String::new()),
            };
            (Some(i.icon), big, small)
        });
        let hltb = panel.hltb.as_ref().map(|h| {
            (
                Some(h.icon),
                h.rows.first().map(|r| r.text.clone()).unwrap_or_default(),
                String::new(),
            )
        });
        let tiles = [("IGDB", igdb), ("HowLongToBeat", hltb)];
        for (k, (name, data)) in tiles.iter().enumerate() {
            let tx = xf + k as f32 * (tw + 10.0);
            draw_stat_tile(font, canvas, images, tx, y, tw, name, data.as_ref());
        }
    }
    buttons
}

/// Um bloco de número: ícone de 20 + nome pequeno, e o número grande
/// embaixo ("79" + " / 100"); sem dado, um travessão apagado.
#[allow(clippy::too_many_arguments)]
fn draw_stat_tile(
    font: &mut Fonts,
    canvas: &mut WindowCanvas,
    images: &ImageMap,
    x: f32,
    y: f32,
    w: f32,
    name: &str,
    data: Option<&(Option<u64>, String, String)>,
) {
    round_rect_border(
        canvas,
        x,
        y,
        w,
        70.0,
        10.0,
        1.0,
        (TILE_BORDER.0, TILE_BORDER.1, TILE_BORDER.2, 255),
        (TILE_BG.0, TILE_BG.1, TILE_BG.2, 255),
    );
    let ix = x + 13.0;
    let iy = y + 11.0;
    let mut lx = ix;
    if let Some(icon) = data.and_then(|d| d.0) {
        draw_image_absolute(canvas, images, icon, ix as i32, iy as i32, 20, 20);
        lx += 26.0;
    }
    let st = Ui::new(11.0, LABEL);
    let name = ellipsize(st, name, x + w - 4.0 - lx);
    font.text_mid(canvas, lx, iy + 10.0, st, &name);
    let big_top = iy + 20.0 + 6.0;
    let big = Ui::new(22.0, INK).bold();
    match data {
        Some((_, value, small)) if !value.is_empty() => {
            // line-height: 1 → a linha tem 22 px; a base fica em ~0.86 em
            let baseline = big_top + 22.0 * 0.86;
            let room = w - 24.0;
            let small_st = Ui::new(12.0, CAPTION);
            let sw = measure(small_st, small);
            let mut bst = big;
            while measure(bst, value) + sw > room && bst.px > 12.0 {
                bst.px -= 1.0;
            }
            let vw = font.draw_baseline(canvas, x + 13.0, baseline, bst, value);
            if !small.is_empty() {
                font.draw_baseline(canvas, x + 13.0 + vw, baseline, small_st, small);
            }
        }
        _ => {
            let baseline = big_top + 22.0 * 0.86;
            font.draw_baseline(
                canvas,
                x + 13.0,
                baseline,
                Ui::new(22.0, (111, 106, 99)).bold(),
                "—",
            );
        }
    }
}
