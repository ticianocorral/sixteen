//! O painel lateral: jogo, configurações e estante.

use super::*;

/// Where the side panel sits: a column on the right, `PANEL_FRAC` of the
/// window, clamped so it neither collapses nor swallows a small window.
/// Acima de 800 px de altura (tela cheia) ela cresce, e o console com ela,
/// mas só com a sobra lateral da TV: a imagem 4:3 do jogo não encolhe.
pub(super) fn panel_rect(out_w: u32, out_h: u32) -> Rect {
    let base = ((out_w as f32) * PANEL_FRAC).clamp(PANEL_MIN as f32, PANEL_MAX as f32);
    let h = out_h as f32;
    // 360 em 800 px de altura, 500 em 1080: a sobra vai para o painel, não
    // para as laterais das caixas de som
    let grown = (PANEL_MAX as f32 + (h - 800.0) * 140.0 / 280.0).min(PANEL_GROWN_MAX as f32);
    let tube_h = h * (1.0 - BEZEL_TOP - BEZEL_CHIN);
    let tv_w = tube_h * 4.0 / 3.0 / (1.0 - 2.0 * BEZEL_SIDE);
    let w = grown.min(out_w as f32 - tv_w).max(base).round() as u32;
    let w = w.min(out_w.saturating_sub(64));
    Rect::new((out_w - w) as i32, 0, w, out_h)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_panel(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    images: &ImageMap,
    panel: Option<&PanelInfo>,
    rect: Rect,
    session: Duration,
    idle_core_prompt: Option<&str>,
    dev_mode: bool,
    core_status: Option<&str>,
    tv_on: bool,
    nameplate: &str,
) -> Vec<(PanelButton, Rect)> {
    if rect.width() == 0 {
        return Vec::new();
    }
    super::panel_shelf::draw_side_panel_bg(canvas, rect);

    let Some(panel) = panel else {
        // A tela inicial == a tela de cartucho ejetado (board Home).
        return super::panel_game::draw_home_column(
            canvas,
            font,
            images,
            rect,
            idle_core_prompt,
            dev_mode,
            core_status,
            tv_on,
            nameplate,
        );
    };

    super::panel_game::draw_game_column(canvas, font, images, panel, rect, session)
}

/// Draw the shelf's own flat side panel (plan revision — moved out of the
/// warped screen buffer so its text and art render undistorted, the same
/// treatment the in-game panel already gets): logo/title, cartridge art,
/// play count, then whatever extra info the No-Intro DAT carried beyond the
/// bare title, and finally the shelf's own Voltar/Configuracoes buttons.
/// `None` (nothing selected yet — an empty catalogue) still draws the two
/// buttons. Returns the clickable buttons drawn this frame, in `rect`'s
/// (output/canvas) coordinate space — the caller stores them for
/// `Cabinet::hit_shelf_button`.
/// The settings screen's flat panel (plan revision: "coloque o painel ... se
/// for interessante faça secoes na configuração"): title, one button per
/// section (the current one lit), and "Voltar" pinned at the bottom — the
/// same bottom-button stack the shelf panel uses.
pub(super) fn draw_settings_panel(
    canvas: &mut WindowCanvas,
    font: &mut Fonts,
    panel: Option<&SettingsPanelInfo>,
    rect: Rect,
) -> Vec<(SettingsButton, Rect)> {
    if rect.width() == 0 {
        return Vec::new();
    }
    use super::ui_font::{ellipsize, Ui};
    use super::ui_shapes::{round_rect, round_rect_border};
    super::panel_shelf::draw_side_panel_bg(canvas, rect);

    // Board "Settings": título de 26 a 30 do topo, a lista agrupada de
    // seções (linhas de 44, a atual acesa com o "‹" que aponta para a TV)
    // e o Voltar de 40 no pé.
    let pad = 20.0;
    let x = rect.x() as f32 + pad;
    let w = rect.width() as f32 - 2.0 * pad;
    let Some(panel) = panel else {
        return Vec::new();
    };
    let top = rect.y() as f32 + pad + 30.0;
    let title = Ui::new(26.0, (241, 237, 230)).bold();
    font.text(canvas, x, top, title, &ellipsize(title, &panel.title, w));
    let list_top = top + title.line_h() + 16.0;

    let back = Rect::new(x as i32, rect.bottom() - pad as i32 - 40, w as u32, 40);
    round_rect_border(
        canvas,
        back.x() as f32,
        back.y() as f32,
        w,
        40.0,
        10.0,
        1.0,
        (52, 48, 43, 255),
        (31, 29, 26, 255),
    );
    font.text_in(
        canvas,
        back,
        Ui::new(14.0, (235, 231, 224)),
        tr!("Back", "Voltar"),
    );
    let mut buttons = vec![(SettingsButton::Back, back)];

    const ROW: f32 = 44.0;
    let fit = (((back.y() as f32 - 12.0 - list_top - 2.0) / ROW).max(0.0)) as usize;
    let n = panel.sections.len().min(fit);
    if n == 0 {
        return buttons;
    }
    let card_h = ROW * n as f32 + 2.0;
    round_rect_border(
        canvas,
        x,
        list_top,
        w,
        card_h,
        10.0,
        1.0,
        (44, 41, 37, 255),
        (31, 29, 26, 255),
    );
    for (i, name) in panel.sections.iter().take(n).enumerate() {
        let ry = list_top + 1.0 + i as f32 * ROW;
        let lit = i == panel.selected;
        if lit {
            // as pontas da lista seguem o arredondado do cartão
            let (r_top, r_bot) = (
                if i == 0 { 9.0 } else { 0.0 },
                if i + 1 == n { 9.0 } else { 0.0 },
            );
            if r_top == 0.0 && r_bot == 0.0 {
                round_rect(
                    canvas,
                    x + 1.0,
                    ry,
                    w - 2.0,
                    ROW - 1.0,
                    0.0,
                    (58, 54, 49, 255),
                );
            } else {
                round_rect(
                    canvas,
                    x + 1.0,
                    ry,
                    w - 2.0,
                    ROW - 1.0,
                    9.0,
                    (58, 54, 49, 255),
                );
                let cover_y = if r_top > 0.0 { ry + 10.0 } else { ry };
                if n > 1 {
                    round_rect(
                        canvas,
                        x + 1.0,
                        cover_y,
                        w - 2.0,
                        ROW - 11.0,
                        0.0,
                        (58, 54, 49, 255),
                    );
                }
            }
        }
        if i + 1 < n {
            canvas.set_draw_color(Color::RGB(44, 41, 37));
            let _ = canvas.fill_rect(Rect::new(
                x as i32 + 1,
                (ry + ROW - 1.0) as i32,
                w as u32 - 2,
                1,
            ));
        }
        let mid = ry + (ROW - 1.0) / 2.0;
        let mut tx = x + 14.0;
        let st = if lit {
            tx += font.text_mid(canvas, tx, mid, Ui::new(14.0, (143, 137, 127)), "‹") + 8.0;
            Ui::new(14.0, (241, 237, 230)).semi()
        } else {
            Ui::new(14.0, (201, 195, 185))
        };
        let label = ellipsize(st, name, x + w - 14.0 - tx);
        font.text_mid(canvas, tx, mid, st, &label);
        buttons.push((
            SettingsButton::Section(i),
            Rect::new(x as i32, ry as i32, w as u32, ROW as u32),
        ));
    }
    buttons
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_grows_in_fullscreen_without_shrinking_the_game() {
        assert_eq!(panel_rect(1280, 800).width(), 360);
        assert_eq!(panel_rect(1920, 1080).width(), 500);
        // a imagem 4:3 é limitada pela altura: o painel maior não a encolhe
        for (w, h) in [(1920, 1080), (1703, 958), (2560, 1440), (3840, 2160)] {
            let tube = screen_area(w - panel_rect(w, h).width(), h);
            let glass = fit_aspect_in(tube, 4.0 / 3.0);
            assert!(tube.height().abs_diff(glass.height()) <= 1, "{w}x{h}");
        }
    }
}
