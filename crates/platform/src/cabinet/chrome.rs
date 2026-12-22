//! Mobília da TV: fechar/minimizar, logo da marca e as camadas de canal.

use super::*;

/// Fora da tela, para quando o par não é desenhado (nenhum clique cai nele).
fn no_button() -> Rect {
    Rect::new(-100, -100, 1, 1)
}

/// Janela com moldura já tem os botões do sistema (os semáforos no Mac):
/// como no protótipo, o X e o – desenhados só aparecem em tela cheia, onde
/// não há outro jeito de fechar ou minimizar com o mouse.
fn needs_drawn_chrome(canvas: &WindowCanvas) -> bool {
    !matches!(
        canvas.window().fullscreen_state(),
        sdl3::video::FullscreenType::Off
    )
}

/// The top-left "fechar app" button (plan revision: "criar botao de fechar
/// app no canto superior esquerdo") — a small square with an "X", same
/// visual language as `draw_button`. Fixed distance from the cabinet's own
/// top-left corner (canvas-local coordinates, the same space
/// `window_to_output` maps clicks into), so it sits in the same spot
/// regardless of window size or ultrawide letterboxing. Callers draw the
/// pair last, on top of whatever else the screen drew, on EVERY screen now
/// (plan revision: "mostrar o fechar e minimizar em todas as telas").
/// Returns the rect drawn, for `Cabinet::close_button`/`hit_close_button`.
pub(super) fn draw_close_button(canvas: &mut WindowCanvas, font: &mut Fonts) -> Rect {
    if !needs_drawn_chrome(canvas) {
        return no_button();
    }
    const MARGIN: i32 = 14;
    const SIZE: u32 = 32;
    draw_button(
        canvas,
        font,
        Rect::new(MARGIN, MARGIN, SIZE, SIZE),
        "X",
        true,
    )
}

/// The minimize button, sitting right next to `draw_close_button` (plan
/// revision: "colocar botão de minimizar ao lado de fechar") — same square
/// look, a dash for the iconify glyph. Returns the rect drawn, for
/// `Cabinet::minimize_button`/`hit_minimize_button`.
pub(super) fn draw_minimize_button(canvas: &mut WindowCanvas, font: &mut Fonts) -> Rect {
    if !needs_drawn_chrome(canvas) {
        return no_button();
    }
    const MARGIN: i32 = 14;
    const SIZE: u32 = 32;
    const GAP: i32 = 8;
    draw_button(
        canvas,
        font,
        Rect::new(MARGIN + SIZE as i32 + GAP, MARGIN, SIZE, SIZE),
        "-",
        true,
    )
}

/// The set's nameplate, printed into the chin left of the tube — part of the
/// cabinet itself, so unlike the panel it's drawn in every context (shelf,
/// game, idle-off) and never disappears. A no-op if the chin is too short to
/// hold it. `label` is `Cabinet::nameplate` (plan revision — `BRAND` plus the
/// app/core version once the app calls `set_nameplate`).
/// The channel banner's green — vivid OSD green, like the phosphor filter a
/// TV applies to its own on-screen display (plan revision, "CH 3").
pub(super) const OSD_GREEN: (u8, u8, u8) = (60, 230, 70);

/// The "CH 3" channel banner (plan revision: "quando a tv tiver fora do ar
/// ... mostrar CH 3 na tv como era na tv antiga quando nao tinha sinal") —
/// green, top-right of the tube. Drawn flat on the glass, deliberately NOT
/// warped with the picture: an OSD is the TV's own overlay, not part of the
/// A marca "SixteeN" no queixo — a arte prateada embutida
/// (`BRAND_LOGO_*`), desenhada do mapa de imagens onde `brand_logo_rect`
/// manda; sem ela registrada, nada a fazer.
pub(super) fn draw_brand_logo(
    canvas: &mut WindowCanvas,
    images: &ImageMap,
    screen: Rect,
    out_h: u32,
) {
    // O logo vermelho do app (o mesmo da tela inicial) quando registrado;
    // a arte prateada embutida só como reserva (um emu-run direto).
    let (id, ratio, height) = match images.get(&PANEL_CONSOLE_LOGO_IMG) {
        Some(img) => (PANEL_CONSOLE_LOGO_IMG, img.w as f32 / img.h as f32, 0.5),
        None if images.contains_key(&BRAND_LOGO_ID) => (
            BRAND_LOGO_ID,
            BRAND_LOGO_W as f32 / BRAND_LOGO_H as f32,
            0.25,
        ),
        None => return,
    };
    if let Some(r) = super::controls::brand_logo_rect(screen, out_h, ratio, height) {
        draw_image_absolute(canvas, images, id, r.x(), r.y(), r.width(), r.height());
    }
}

/// signal (same reasoning as `draw_brand`'s chin text).
pub(super) fn draw_ch_osd(canvas: &mut WindowCanvas, font: &mut Fonts, screen: Rect, label: &str) {
    // Board Home: VT323 de 54 px em verde fósforo, com brilho, a 640 × 40
    // do tubo de 828 de largura (alinhado à direita se o rótulo crescer).
    let k = screen.width() as f32 / 828.0;
    let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
    let label = label.as_str();
    let st = super::ui_font::Ui::new(54.0 * k, (70, 224, 106)).lcd();
    let w = super::ui_font::measure(st, label);
    let x = (screen.x() as f32 + 640.0 * k).min(screen.right() as f32 - 24.0 * k - w);
    let y = screen.y() as f32 + 40.0 * k;
    // text-shadow 0 0 8px: o brilho em cópias espalhadas e fracas
    let glow = st.alpha(28);
    for (dx, dy) in [
        (-3.0, 0.0),
        (3.0, 0.0),
        (0.0, -3.0),
        (0.0, 3.0),
        (-2.0, -2.0),
        (2.0, 2.0),
        (-2.0, 2.0),
        (2.0, -2.0),
    ] {
        font.text(canvas, x + dx * k, y + dy * k, glow, label);
    }
    font.text(canvas, x, y, st, label);
}

/// O anel do foco do controle em volta de um botão: contorno lavanda de 3 px
/// (a cor fósforo da estante) com um filete escuro por fora, para ler sobre
/// qualquer plástico ou painel.
pub(super) fn draw_focus_ring(canvas: &mut WindowCanvas, r: Rect) {
    canvas.set_blend_mode(BlendMode::Blend);
    // Contorno de `t` px cuja borda externa fica `grow` px fora de `r`.
    let ring = |canvas: &mut WindowCanvas, grow: i32, t: i32, c: Color| {
        canvas.set_draw_color(c);
        let (x, y) = (r.x() - grow, r.y() - grow);
        let (w, h) = (r.width() as i32 + grow * 2, r.height() as i32 + grow * 2);
        for edge in [
            Rect::new(x, y, w as u32, t as u32),
            Rect::new(x, y + h - t, w as u32, t as u32),
            Rect::new(x, y, t as u32, h as u32),
            Rect::new(x + w - t, y, t as u32, h as u32),
        ] {
            let _ = canvas.fill_rect(edge);
        }
    };
    ring(canvas, 5, 2, Color::RGBA(10, 10, 14, 220));
    ring(
        canvas,
        3,
        3,
        Color::RGBA(FOSFORO.0, FOSFORO.1, FOSFORO.2, 255),
    );
}
