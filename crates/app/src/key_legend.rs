//! A legenda de teclas no pé das telas do tubo, como no protótipo: cada
//! item é a tecla do controle (círculo claro de 20 px, ou pílula para os
//! nomes compridos) seguida do que ela faz, 18 px entre os itens, a
//! fileira centrada.

use sixteen_platform::{ui_measure, Screen, Ui};

const CAP: (u8, u8, u8, u8) = (228, 223, 215, 255);
const CAP_INK: (u8, u8, u8) = (27, 25, 22);
const LABEL: (u8, u8, u8) = (184, 177, 166);

/// O formato das teclas de nome comprido: a estante usa cantos de 5 px,
/// as configurações uma pílula inteira (raio 10).
#[derive(Clone, Copy)]
pub enum Caps {
    Square,
    Pill,
}

fn cap_w(k: &str, caps: Caps) -> f32 {
    if k.chars().count() == 1 {
        20.0
    } else {
        let pad = match caps {
            Caps::Square => 6.0,
            Caps::Pill => 5.0,
        };
        (ui_measure(Ui::new(10.0, CAP_INK).bold(), k) + pad * 2.0).max(20.0)
    }
}

/// Desenha a fileira centrada na largura `w`, com o meio vertical em `mid`.
pub fn draw(d: &mut Screen, items: &[(&str, &str)], w: u32, mid: f32, caps: Caps) {
    let label = Ui::new(12.0, LABEL);
    let total: f32 = items
        .iter()
        .map(|(k, l)| cap_w(k, caps) + 6.0 + ui_measure(label, l))
        .sum::<f32>()
        + 18.0 * items.len().saturating_sub(1) as f32;
    let mut x = (w as f32 - total) / 2.0;
    for (k, l) in items {
        let kw = cap_w(k, caps);
        if k.chars().count() == 1 {
            d.disc(x + 10.0, mid, 10.0, CAP);
            glyph(d, x + 10.0, mid, k);
        } else {
            let r = match caps {
                Caps::Square => 5.0,
                Caps::Pill => 10.0,
            };
            d.round_rect(x, mid - 10.0, kw, 20.0, r, CAP);
            d.ui_in(
                (x as i32, (mid - 10.0) as i32, kw.round() as u32, 20),
                Ui::new(10.0, CAP_INK).bold(),
                k,
            );
        }
        x += kw + 6.0;
        x += d.ui_mid(x, mid, label, l) + 18.0;
    }
}

/// O símbolo dentro da tecla redonda: letra/seta em negrito, ou os
/// desenhos que a fonte não tem (⧉ dois quadrados, ☰ três barras, ✥ a
/// cruz do direcional).
fn glyph(d: &mut Screen, cx: f32, cy: f32, k: &str) {
    let ink = (CAP_INK.0, CAP_INK.1, CAP_INK.2, 255);
    let (x, y) = (cx as i32, cy as i32);
    match k {
        "⧉" => {
            d.outline(x - 5, y - 5, 7, 7, 1, ink);
            d.outline(x - 2, y - 2, 7, 7, 1, ink);
        }
        "☰" => {
            for dy in [-3, 0, 3] {
                d.fill(x - 4, y + dy, 8, 1, ink);
            }
        }
        "✥" => {
            d.fill(x - 1, y - 5, 3, 11, ink);
            d.fill(x - 5, y - 1, 11, 3, ink);
        }
        _ => {
            d.ui_in((x - 10, y - 10, 20, 20), Ui::new(11.0, CAP_INK).bold(), k);
        }
    }
}
