//! Arte do painel lateral: imagens absolutas e o slot do cartucho.

use super::*;

/// Like `Screen::image_fit`, but at absolute window coordinates instead of
/// offset into the 2D screen buffer — for cabinet furniture and panel art.
pub(super) fn draw_image_absolute(
    canvas: &mut WindowCanvas,
    images: &ImageMap,
    id: u64,
    x: i32,
    y: i32,
    bw: u32,
    bh: u32,
) {
    let Some(img) = images.get(&id) else {
        return;
    };
    let (iwf, ihf) = (img.w as f32, img.h as f32);
    let scale = (bw as f32 / iwf).min(bh as f32 / ihf);
    let dw = (iwf * scale).round() as i32;
    let dh = (ihf * scale).round() as i32;
    let dx = x + (bw as i32 - dw) / 2;
    let dy = y + (bh as i32 - dh) / 2;
    img.copy_to(
        canvas,
        None,
        Rect::new(dx, dy, dw.max(1) as u32, dh.max(1) as u32),
    );
}

/// The panel's cartridge slot, in panel-local pixels: the in-game panel's
/// cartridge block drawn as the console seen from the front — the loading
/// base as a solid slab across the block's bottom (`panel_slot_base`) with
/// the dark slot mouth across its top edge (`panel_slot_mouth`) — so the
/// game's cartridge art stands visibly *plugged into* the console at rest,
/// and `runner`'s insert/eject animation plays right there (plan revision:
/// the reference photo — a cartridge standing upright, seated in the
/// console's base). Pure geometry, so the motion math in
/// `panel_cartridge_rects` stays unit-testable without a canvas.
///
/// The cartridge enters the frame from above and sinks into the mouth,
/// which occludes everything past its top edge — the clip trick that keeps
/// the seated cartridge's base hidden inside the console.
#[cfg(test)]
pub(super) fn panel_slot_base(block: Rect) -> Rect {
    let bh = (block.height() as f32 * 0.40).round() as u32;
    Rect::new(
        block.x(),
        block.bottom() - bh.max(1) as i32,
        block.width(),
        bh.max(1),
    )
}

/// The slot opening: a dark band across the base's top edge, near the base's
/// full width — where the cartridge enters and below which it is never
/// drawn. Its top edge is the clip line the cartridge art is drawn against.
#[cfg(test)]
pub(super) fn panel_slot_mouth(block: Rect, base: Rect) -> Rect {
    Rect::new(
        block.x() + 4,
        base.y() + 2,
        block.width().saturating_sub(8).max(1),
        8.min(base.height().saturating_sub(2)).max(1),
    )
}

/// Where the cartridge sprite is at progress `t` (0.0..=1.0) of the insert
/// — or, with `ejecting`, the mirrored eject — inside the panel's cartridge
/// block. `iw, ih` is the art texture's own size and `content` its opaque
/// bounding box (`ImgTex::content`): the fit and the seating key off the
/// *content*, not the canvas, so the cart's actual body spans the base's
/// full width and its visible base sits right at the slot mouth — no float
/// gap from transparent margins (plan revision: the user's annotated
/// screenshot). Returns the full-texture destination rect plus the clip
/// rect the caller must draw it under (the block's area above the mouth's
/// top edge, so whatever has passed the lip is hidden). At `t = 1.0`
/// (insert done, or eject at 0.0) the cart is seated: content base just
/// past the mouth's lip, label standing proud of the console.
pub(super) fn panel_cartridge_rects(
    t: f32,
    ejecting: bool,
    block: Rect,
    mouth: Rect,
    iw: u32,
    ih: u32,
    content: (u32, u32, u32, u32),
) -> (Rect, Rect) {
    let t = t.clamp(0.0, 1.0);
    // Insert eases in with a smoothstep (gentle start, slides home, settles);
    // eject mirrors it as an out-quad pop — quick off the seat, slowing as it
    // rises clear.
    let e = if ejecting {
        1.0 - (1.0 - t) * (1.0 - t)
    } else {
        t * t * (3.0 - 2.0 * t)
    };
    // 0.0 = entirely above the block, 1.0 = seated in the slot.
    let p = if ejecting { 1.0 - e } else { e };
    let (cx, cy, cw, ch) = content;
    let (cw, ch) = (cw.max(1), ch.max(1));
    // Fit the cart's body to the annotated width — a shade inside the base's
    // full span — bounded by the standing space: seated, a whole
    // `SEAT_HIDDEN_FRAC` of the body stays below the lip (hidden inside the
    // console), so the content's top must keep a 2px margin inside the
    // block: ch*scale*(1-frac) ≤ top_room-2.
    let top_room = (mouth.y() - block.y()).max(1) as f32;
    let scale = (block.width() as f32 * CART_WIDTH_FRAC / cw as f32)
        .min((top_room - 2.0) / (ch as f32 * (1.0 - SEAT_HIDDEN_FRAC)));
    let scale = scale.max(0.01);
    let w = ((iw as f32) * scale).round().max(1.0) as u32;
    let h = ((ih as f32) * scale).round().max(1.0) as u32;
    // Centre the *content* on the block — the transparent margins may be
    // asymmetric, so the canvas rect itself can sit off-centre.
    let x = block.x() + block.width() as i32 / 2
        - ((cx as f32 + cw as f32 / 2.0) * scale).round() as i32;
    let content_bottom_in_dst = (cy as f32 + ch as f32) * scale;
    // Seated: the cart's base reaches `hidden` pixels past the lip — the
    // clip trims everything below the mouth's edge, so that much of the
    // body is visibly inside the console. Enter: the content fully above
    // the block, the slot empty.
    let hidden = SEAT_HIDDEN_FRAC * ch as f32 * scale;
    let seated_top = mouth.y() as f32 + hidden - content_bottom_in_dst;
    let enter_top = block.y() as f32 - content_bottom_in_dst;
    let top = enter_top + (seated_top - enter_top) * p;
    let dst = Rect::new(x, top.round() as i32, w, h);
    let clip = Rect::new(
        block.x(),
        block.y(),
        block.width(),
        (mouth.y() - block.y()).max(1) as u32,
    );
    (dst, clip)
}

/// Altura do console do painel para uma largura `w` — as proporções do
/// mockup (280 × 214: 66 de cartucho em pé acima do corpo, 148 de corpo).
pub(super) fn console_face_height(w: u32) -> u32 {
    (w as f32 * (214.0 + CART_LIFT) / 280.0).round() as u32
}

/// Folga acima do cartucho em pé além dos 66 do protótipo (em unidades do
/// console de 280): o cartucho agora ocupa a boca do slot inteira (~245 px,
/// perto do tamanho da 2.0) e encosta na logo sem ela.
const CART_LIFT: f32 = 20.0;

/// Uma placa com cantos arredondados, linha a linha (o mesmo truque de
/// `corner_inset` do resto da UI).
fn fill_round(canvas: &mut WindowCanvas, r: Rect, radius: i32, c: (u8, u8, u8)) {
    canvas.set_draw_color(Color::RGB(c.0, c.1, c.2));
    let h = r.height() as i32;
    for row in 0..h {
        let inset = super::controls::corner_inset(row, h, radius);
        let w = r.width() as i32 - 2 * inset;
        if w > 0 {
            let _ = canvas.fill_rect(Rect::new(r.x() + inset, r.y() + row, w as u32, 1));
        }
    }
}

/// O console visto de frente, como no mockup: face cinza de cantos retos,
/// a boca do slot com o cartucho inteiro afundando metade nela, o logo
/// impresso à esquerda e o LED à direita, a linha do painel com a faixa
/// central do EJECT, e POWER e RESET roxos em poços — POWER fica em cima
/// ligado, RESET mora embaixo e sobe enquanto apertado. `t`/`ejecting` são
/// os mesmos de `draw_panel_slot`. Devolve os botões para o hit-test.
#[allow(clippy::too_many_arguments)] // canvas/images + o estado do console
pub(super) fn draw_console_face(
    canvas: &mut WindowCanvas,
    font: &mut super::ui_font::Fonts,
    images: &ImageMap,
    block: Rect,
    t: f32,
    ejecting: bool,
    powered: bool,
    reset_pressed: bool,
    eject_label: &str,
) -> Vec<(PanelButton, Rect)> {
    const BODY: (u8, u8, u8) = (201, 200, 205);
    const BODY_HI: (u8, u8, u8) = (226, 225, 229);
    const BODY_LO: (u8, u8, u8) = (152, 151, 160);
    const LIP_BACK: (u8, u8, u8) = (163, 162, 170);
    const LIP_FRONT: (u8, u8, u8) = (181, 180, 187);
    const LINE: (u8, u8, u8) = (142, 141, 150);
    const STRIP: (u8, u8, u8) = (180, 179, 186);
    const WELL: (u8, u8, u8) = (163, 162, 170);
    const EJECT_KEY: (u8, u8, u8) = (163, 162, 170);
    const EJECT_INK: (u8, u8, u8) = (95, 94, 103);
    let s = block.width() as f32 / 280.0;
    let px = |v: f32| (v * s).round() as i32;
    // `full` inclui o espaço extra do cartucho em pé; `block` é o console
    // do protótipo (280 × 214) logo abaixo dele.
    let full = block;
    let block = Rect::new(
        full.x(),
        full.bottom() - px(214.0),
        full.width(),
        px(214.0).max(1) as u32,
    );
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(
            block.x() + px(x),
            block.y() + px(y),
            px(w).max(1) as u32,
            px(h).max(1) as u32,
        )
    };
    let fill = |canvas: &mut WindowCanvas, r: Rect, c: (u8, u8, u8)| {
        canvas.set_draw_color(Color::RGB(c.0, c.1, c.2));
        let _ = canvas.fill_rect(r);
    };

    // a sombra do corpo na mesa (0 14px 26px), em faixas que somem
    let body = at(0.0, 66.0, 280.0, 148.0);
    for i in 0..26 {
        let a = (140.0 * (1.0 - i as f32 / 26.0).powi(2)) as u8;
        canvas.set_draw_color(Color::RGBA(0, 0, 0, a / 3));
        let grow = i / 2;
        let _ = canvas.fill_rect(Rect::new(
            body.x() - grow,
            body.bottom() + i - 12,
            body.width() + 2 * grow as u32,
            1,
        ));
    }
    // corpo, com a luz no topo e o pé mais escuro
    fill(canvas, body, BODY);
    fill(canvas, at(0.0, 66.0, 280.0, 3.0), BODY_HI);
    fill(canvas, at(0.0, 208.0, 280.0, 6.0), BODY_LO);
    // boca do slot: moldura de trás e o fundo escuro
    fill(canvas, at(17.0, 71.0, 246.0, 26.0), LIP_BACK);
    fill(canvas, at(20.0, 74.0, 240.0, 20.0), SLOT_MOUTH);

    // o cartucho inteiro, cortado na borda da frente da boca
    let front = at(17.0, 84.0, 246.0, 13.0);
    if let Some(art) = images.get(&PANEL_CARTRIDGE_IMG) {
        let stand = Rect::new(
            block.x() + px(15.0),
            full.y(),
            px(250.0).max(1) as u32,
            (front.bottom() - full.y()).max(1) as u32,
        );
        let (dst, _) = panel_cartridge_rects(t, ejecting, stand, front, art.w, art.h, art.content);
        canvas.set_clip_rect(Some(Rect::new(
            full.x(),
            0,
            full.width(),
            front.y().max(1) as u32,
        )));
        // Ele desce inteiro por cima do que estiver acima do console; longe
        // do slot é invisível e aparece no começo da descida.
        let (_, cy, _, ch) = art.content;
        let k = dst.height() as f32 / art.h.max(1) as f32;
        let entered = dst.y() as f32 + (cy + ch) as f32 * k - full.y() as f32;
        let alpha = entered / (ch.max(1) as f32 * k * 0.3);
        if alpha > 0.0 {
            art.copy_faded(canvas, dst, alpha.min(1.0));
        }
        canvas.set_clip_rect(None);
    }
    // a borda da frente da boca, por cima do cartucho
    fill(canvas, front, LIP_FRONT);
    fill(
        canvas,
        Rect::new(front.x(), front.y(), front.width(), 1),
        BODY_HI,
    );
    fill(
        canvas,
        Rect::new(front.x(), front.bottom(), front.width(), 1),
        LINE,
    );

    // o logo impresso, à esquerda, e o LED à direita
    if let Some(tag) = images.get(&SLOT_TAG_IMG) {
        let (tcx, tcy, tcw, tch) = tag.content;
        let (tcw, tch) = (tcw.max(1), tch.max(1));
        let tw = px(70.0).max(1) as u32;
        let th = ((tw as f32) * tch as f32 / tcw as f32).round().max(1.0) as u32;
        let src = Rect::new(tcx as i32, tcy as i32, tcw.min(tag.w), tch.min(tag.h));
        let dst = Rect::new(block.x() + px(18.0), block.y() + px(112.0), tw, th);
        tag.copy_to(canvas, Some(src), dst);
        // opacity 0.8 no protótipo: a logo mora sobre o corpo liso, então
        // 20% da cor do corpo por cima dá o mesmo resultado
        canvas.set_draw_color(Color::RGBA(BODY.0, BODY.1, BODY.2, 51));
        let _ = canvas.fill_rect(dst);
    }
    let led = (block.x() + px(255.5), block.y() + px(115.5));
    let lr = px(3.5).max(2);
    let (led_c, glow) = if powered {
        ((255, 59, 48), Some((255, 59, 48)))
    } else {
        ((94, 43, 40), None)
    };
    if let Some(g) = glow {
        canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(g.0, g.1, g.2, 60));
        let gr = lr * 2 + 1;
        for dy in -gr..=gr {
            let half = ((gr * gr - dy * dy) as f32).sqrt() as i32;
            let _ = canvas.fill_rect(Rect::new(
                led.0 - half,
                led.1 + dy,
                (half * 2 + 1) as u32,
                1,
            ));
        }
        canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
    }
    canvas.set_draw_color(Color::RGB(led_c.0, led_c.1, led_c.2));
    for dy in -lr..=lr {
        let half = ((lr * lr - dy * dy) as f32).sqrt() as i32;
        let _ = canvas.fill_rect(Rect::new(
            led.0 - half,
            led.1 + dy,
            (half * 2 + 1) as u32,
            1,
        ));
    }

    // a linha do painel e a faixa central do EJECT (alarga para o rótulo)
    fill(canvas, at(0.0, 146.0, 280.0, 1.0), LINE);
    let eject_st =
        super::ui_font::Ui::new(8.0 * s, if powered { (138, 137, 146) } else { EJECT_INK })
            .bold()
            .track(0.12);
    let label_w = super::ui_font::measure(eject_st, eject_label);
    let eject_w = (px(42.0) as u32).max(label_w.ceil() as u32 + 8);
    let strip_w = (px(52.0) as u32).max(eject_w + px(10.0) as u32);
    let mid = block.x() + block.width() as i32 / 2;
    let strip = Rect::new(
        mid - strip_w as i32 / 2,
        block.y() + px(146.0),
        strip_w,
        px(62.0) as u32,
    );
    fill(canvas, strip, STRIP);
    fill(
        canvas,
        Rect::new(strip.x(), strip.y(), 1, strip.height()),
        LINE,
    );
    fill(
        canvas,
        Rect::new(strip.right() - 1, strip.y(), 1, strip.height()),
        LINE,
    );
    let eject = Rect::new(
        mid - eject_w as i32 / 2,
        block.y() + px(169.0),
        eject_w,
        px(18.0).max(12) as u32,
    );
    fill_round(canvas, eject, px(3.0), EJECT_KEY);
    // inset 0 1px 0 branco .45 e inset 0 -2px 0 preto .18
    canvas.set_draw_color(Color::RGBA(255, 255, 255, 115));
    let _ = canvas.fill_rect(Rect::new(eject.x() + 2, eject.y(), eject.width() - 4, 1));
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 46));
    let _ = canvas.fill_rect(Rect::new(
        eject.x() + 1,
        eject.bottom() - 2,
        eject.width() - 2,
        2,
    ));
    // o letter-spacing soma depois da última letra: centra sem ele
    let tw = label_w - eject_st.track * eject_st.px;
    font.text_mid(
        canvas,
        eject.x() as f32 + (eject.width() as f32 - tw) / 2.0,
        eject.y() as f32 + eject.height() as f32 / 2.0 - 1.0,
        eject_st,
        eject_label,
    );

    // POWER e RESET: chave roxa num poço; em cima = ligado / apertado
    let switch = |canvas: &mut WindowCanvas,
                  font: &mut super::ui_font::Fonts,
                  wx: f32,
                  label: &str,
                  up: bool,
                  lit: bool|
     -> Rect {
        let well = at(wx, 154.0, 94.0, 48.0);
        // 0 1px 0 branco .5 embaixo do poço
        super::ui_shapes::round_rect(
            canvas,
            well.x() as f32,
            well.y() as f32 + 1.0,
            well.width() as f32,
            well.height() as f32,
            9.0 * s,
            (255, 255, 255, 128),
        );
        super::ui_shapes::round_rect(
            canvas,
            well.x() as f32,
            well.y() as f32,
            well.width() as f32,
            well.height() as f32,
            9.0 * s,
            (WELL.0, WELL.1, WELL.2, 255),
        );
        // inset 0 2px 4px preto .35: a sombra de dentro, no topo
        for (k, a) in [(0, 90u8), (1, 60), (2, 35), (3, 15)] {
            canvas.set_draw_color(Color::RGBA(0, 0, 0, a));
            let _ = canvas.fill_rect(Rect::new(
                well.x() + px(6.0),
                well.y() + k,
                well.width() - px(12.0) as u32,
                1,
            ));
        }
        let key_y = if up { 157.0 } else { 171.0 };
        let key = at(wx + 4.0, key_y, 86.0, 28.0);
        let (kx, ky, kw, kh) = (
            key.x() as f32,
            key.y() as f32,
            key.width() as f32,
            key.height() as f32,
        );
        let r = 7.0 * s;
        let (top, bot, shadow, hi, ink) = if lit {
            (
                (114, 102, 201),
                (84, 70, 168),
                (54, 42, 122),
                (156, 146, 230),
                (216, 210, 255),
            )
        } else {
            (
                (104, 98, 150),
                (78, 72, 122),
                (48, 44, 84),
                (138, 132, 184),
                (172, 166, 206),
            )
        };
        super::ui_shapes::round_rect(
            canvas,
            kx,
            ky + 2.0,
            kw,
            kh,
            r,
            (shadow.0, shadow.1, shadow.2, 255),
        );
        super::ui_shapes::round_rect_vgradient(canvas, kx, ky, kw, kh, r, top, bot);
        canvas.set_draw_color(Color::RGB(hi.0, hi.1, hi.2));
        let _ = canvas.fill_rect(Rect::new(
            key.x() + px(5.0),
            key.y(),
            key.width() - px(10.0) as u32,
            1,
        ));
        canvas.set_draw_color(Color::RGBA(0, 0, 0, 51));
        let _ = canvas.fill_rect(Rect::new(
            key.x() + px(3.0),
            key.bottom() - 2,
            key.width() - px(6.0) as u32,
            2,
        ));
        let st = super::ui_font::Ui::new(11.0 * s, ink)
            .semi()
            .italic()
            .track(0.12);
        let tw = super::ui_font::measure(st, label) - st.track * st.px;
        font.text_mid(canvas, kx + (kw - tw) / 2.0, ky + kh / 2.0, st, label);
        well
    };
    let power = switch(canvas, font, 12.0, "POWER", powered, true);
    let reset = switch(canvas, font, 174.0, "RESET ▴", reset_pressed, powered);
    vec![
        (PanelButton::Power, power),
        (PanelButton::Eject, eject),
        (PanelButton::Reset, reset),
    ]
}
