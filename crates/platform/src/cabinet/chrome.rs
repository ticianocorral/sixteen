//! Mobília da TV: fechar/minimizar, logo da marca e as camadas de canal.

use super::*;

/// Onde os três botões da janela foram desenhados no último quadro.
#[derive(Clone, Copy)]
pub(super) struct WindowButtons {
    pub close: Rect,
    pub minimize: Rect,
    pub maximize: Rect,
}

impl WindowButtons {
    /// Antes do primeiro quadro: fora da tela, nenhum clique cai neles.
    pub fn none() -> Self {
        let r = Rect::new(-100, -100, 1, 1);
        WindowButtons {
            close: r,
            minimize: r,
            maximize: r,
        }
    }
}

/// Diâmetro dos botões da janela e a folga até o canto do gabinete: os três
/// cabem no canto escuro da moldura, fora do vidro curvo.
const CHROME_D: f32 = 24.0;
const CHROME_MARGIN: f32 = 11.0;
const CHROME_GAP: f32 = 8.0;

/// Um botão redondo da moldura (o `slot`-ésimo a partir da esquerda), com o
/// acabamento dos controles do queixo da TV e o ícone em traço. Devolve a
/// área de clique, um pouco maior que o desenho.
fn draw_chrome_button(canvas: &mut WindowCanvas, slot: u8, icon: &[Vec<(f32, f32)>]) -> Rect {
    use super::ui_shapes::{round_rect, round_rect_vgradient, stroke};
    let d = CHROME_D;
    let x = CHROME_MARGIN + slot as f32 * (d + CHROME_GAP);
    let y = CHROME_MARGIN;
    round_rect(canvas, x, y + 2.0, d, d, d / 2.0, (6, 6, 6, 255));
    round_rect(canvas, x, y, d, d, d / 2.0, (88, 83, 78, 255));
    round_rect_vgradient(
        canvas,
        x + 1.0,
        y + 1.0,
        d - 2.0,
        d - 2.0,
        d / 2.0 - 1.0,
        (61, 57, 54),
        (36, 33, 31),
    );
    let (cx, cy) = (x + d / 2.0, y + d / 2.0);
    let lines: Vec<Vec<(f32, f32)>> = icon
        .iter()
        .map(|l| l.iter().map(|&(px, py)| (cx + px, cy + py)).collect())
        .collect();
    stroke(canvas, &lines, 1.8, (228, 223, 215));
    let pad = CHROME_GAP / 2.0;
    Rect::new(
        (x - pad) as i32,
        (y - pad) as i32,
        (d + pad * 2.0) as u32,
        (d + pad * 2.0) as u32,
    )
}

/// Fechar, minimizar e maximizar, no canto superior esquerdo do gabinete: por
/// cima de tudo, em todas as telas, em janela e em tela cheia. O terceiro
/// mostra o que faz agora: um quadro (ir para a tela cheia) ou dois
/// sobrepostos (voltar à janela).
pub(super) fn draw_window_buttons(canvas: &mut WindowCanvas, fullscreen: bool) -> WindowButtons {
    let k = 3.8;
    let square =
        |l: f32, t: f32, d: f32| vec![(l, t), (l + d, t), (l + d, t + d), (l, t + d), (l, t)];
    let maximize = if fullscreen {
        vec![
            square(-4.5, -1.5, 6.0),
            vec![(-1.5, -4.5), (4.5, -4.5), (4.5, 1.5)],
        ]
    } else {
        vec![square(-4.0, -4.0, 8.0)]
    };
    WindowButtons {
        close: draw_chrome_button(canvas, 0, &[vec![(-k, -k), (k, k)], vec![(k, -k), (-k, k)]]),
        minimize: draw_chrome_button(canvas, 1, &[vec![(-4.5, 0.0), (4.5, 0.0)]]),
        maximize: draw_chrome_button(canvas, 2, &maximize),
    }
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
