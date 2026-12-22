//! A seção "controles" das configurações: o controle de Super Nintendo
//! desenhado na TV, a lista dos 12 botões para o aparelho escolhido
//! (teclado, controle 1 ou controle 2 — cada um com o seu mapa), o
//! "configurar tudo" em sequência, o teste de botões ao vivo e o restaurar
//! padrão.
//!
//! Trocar um botão que já era de outra ação **troca** as duas (ninguém fica
//! sem botão) e avisa embaixo do desenho.

use std::time::{Duration, Instant};

#[allow(unused_imports)]
use sixteen_platform::tr;
use std::cell::Cell;

use sixteen_platform::{
    ui_ellipsize, ui_measure, GamepadBtn, GamepadInfo, KeyMap, MenuInput, PadButton, PadFamily,
    PadMap, Platform, Screen, Ui, MAX_PORTS,
};

use crate::config::Config;
const ACCENT: (u8, u8, u8) = (255, 214, 90);
const WARN: (u8, u8, u8) = (240, 150, 110);

/// A ordem em que os botões aparecem (a de quem olha o controle, não a do
/// libretro).
const ORDER: [PadButton; 12] = [
    PadButton::Up,
    PadButton::Down,
    PadButton::Left,
    PadButton::Right,
    PadButton::A,
    PadButton::B,
    PadButton::X,
    PadButton::Y,
    PadButton::L,
    PadButton::R,
    PadButton::Start,
    PadButton::Select,
];

const ROW_DEVICE: usize = 0;
const ROW_FIRST_BUTTON: usize = 1;
const ROW_WIZARD: usize = ROW_FIRST_BUTTON + ORDER.len();
const ROW_TEST: usize = ROW_WIZARD + 1;
const ROW_RESET: usize = ROW_TEST + 1;
pub(crate) const ROWS: usize = ROW_RESET + 1;

/// Quanto tempo o aviso embaixo do controle fica na tela.
const NOTICE_FOR: Duration = Duration::from_secs(4);

/// Segurar B (East) por este tempo cancela a captura — quem só tem controle
/// não tem Esc.
const HOLD_CANCEL: Duration = Duration::from_millis(1000);
/// Sem nenhum botão em tanto tempo, a captura se cancela sozinha.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(5);

/// O que o B do controle fez durante a captura (lógica pura, testada): como
/// B também é um botão do SNES que se pode querer gravar, ele só vale ao
/// SOLTAR — rápido grava; segurado até `HOLD_CANCEL` cancela.
#[derive(Debug, Default)]
struct BHold {
    since: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BHoldAct {
    /// Nada a fazer (B não está sendo segurado).
    None,
    /// Segurando, ainda sem chegar ao fim.
    Holding,
    /// Soltou cedo: grava o B.
    Tap,
    /// Segurou o bastante: cancela a captura.
    Cancel,
}

impl BHold {
    /// `pressed`: B desceu neste quadro; `held`: B está para baixo agora.
    fn step(&mut self, pressed: bool, held: bool, now: Instant) -> BHoldAct {
        match self.since {
            None => {
                if pressed {
                    self.since = Some(now);
                    BHoldAct::Holding
                } else {
                    BHoldAct::None
                }
            }
            Some(t) => {
                if !held {
                    self.since = None;
                    BHoldAct::Tap
                } else if now.duration_since(t) >= HOLD_CANCEL {
                    self.since = None;
                    BHoldAct::Cancel
                } else {
                    BHoldAct::Holding
                }
            }
        }
    }

    /// 0.0..=1.0 do tempo segurado, para a barrinha.
    fn progress(&self, now: Instant) -> Option<f32> {
        self.since
            .map(|t| (now.duration_since(t).as_secs_f32() / HOLD_CANCEL.as_secs_f32()).min(1.0))
    }
}

/// O aparelho sendo mapeado: 0 = teclado, 1.. = controle `n`.
const DEVICES: usize = 1 + MAX_PORTS;

pub(crate) struct ControlsScreen {
    pub sel: usize,
    device: usize,
    /// Esperando o botão para esta ação.
    awaiting: Option<PadButton>,
    /// O "configurar tudo": ao gravar um botão, segue para o próximo.
    wizard: bool,
    /// Testando: todo botão só acende no desenho; nada navega.
    testing: bool,
    notice: Option<(String, Instant)>,
    /// O primeiro toque em "restaurar padrão" só arma; o segundo restaura.
    reset_armed: Option<Instant>,
    /// B segurado para cancelar a captura (controle).
    b_hold: BHold,
    /// Desde quando a captura espera um botão (o timeout de 5 s).
    awaiting_since: Option<Instant>,
    /// O layout do último desenho — o clique acha a tecla nele.
    last: Cell<Option<Layout>>,
}

impl ControlsScreen {
    pub fn new() -> Self {
        Self {
            sel: 0,
            device: 0,
            awaiting: None,
            wizard: false,
            testing: false,
            notice: None,
            reset_armed: None,
            b_hold: BHold::default(),
            awaiting_since: None,
            last: Cell::new(None),
        }
    }

    /// Capturando (um botão a gravar ou o teste): a tela pede ao `poll_menu`
    /// as teclas cruas e ignora a navegação.
    pub fn capturing(&self) -> bool {
        self.awaiting.is_some() || self.testing
    }

    /// Larga qualquer captura (ao sair da seção).
    pub fn cancel(&mut self) {
        self.awaiting = None;
        self.awaiting_since = None;
        self.b_hold = BHold::default();
        self.wizard = false;
        self.testing = false;
    }

    fn say(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), Instant::now()));
    }

    /// Esquerda/direita: só a linha do aparelho tem o que ajustar.
    pub fn adjust(&mut self, right: bool) {
        if self.sel == ROW_DEVICE {
            self.device = if right {
                (self.device + 1) % DEVICES
            } else {
                (self.device + DEVICES - 1) % DEVICES
            };
            self.reset_armed = None;
        }
    }

    /// Confirmar (ou clicar) na linha `sel`.
    pub fn activate(&mut self, plat: &mut Platform, cfg: &mut Config) {
        let slots = plat.gamepad_slots();
        match self.sel {
            ROW_DEVICE => self.adjust(true),
            ROW_TEST => {
                self.testing = true;
            }
            ROW_RESET => {
                if self
                    .reset_armed
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(3))
                {
                    self.reset_armed = None;
                    match self.device {
                        0 => cfg.keymap = KeyMap::defaults(),
                        n => {
                            *pad_map_mut(cfg, n) = PadMap::defaults();
                            plat.set_pad_map(n - 1, pad_map(cfg, n).clone());
                        }
                    }
                    self.say(tr!("defaults restored", "padrão restaurado"));
                } else {
                    self.reset_armed = Some(Instant::now());
                    self.say(tr!(
                        "press again to restore the defaults",
                        "aperte de novo para restaurar o padrão"
                    ));
                }
            }
            row => {
                if self.device > 0 && slots.len() < self.device {
                    self.say(tr!(
                        format!("plug in controller {} first", self.device),
                        format!("conecte o controle {} antes", self.device)
                    ));
                    return;
                }
                if row == ROW_WIZARD {
                    self.wizard = true;
                    self.sel = ROW_FIRST_BUTTON;
                    self.awaiting = Some(ORDER[0]);
                } else {
                    self.awaiting = Some(ORDER[row - ROW_FIRST_BUTTON]);
                }
                self.awaiting_since = Some(Instant::now());
                self.b_hold = BHold::default();
            }
        }
    }

    /// Um quadro capturando: grava o que chegou para o aparelho escolhido,
    /// ou sai do teste.
    pub fn on_capture(&mut self, plat: &mut Platform, cfg: &mut Config, m: &MenuInput) {
        if m.capture_cancelled || m.click.is_some() {
            self.cancel();
            return;
        }
        if self.testing {
            // Start + Select juntos no aparelho em teste também saem — quem
            // está só no controle não tem Esc.
            let live = plat.live_buttons(&cfg.keymap)[self.device];
            if live[PadButton::Start as usize] && live[PadButton::Select as usize] {
                self.testing = false;
            }
            return;
        }
        let Some(b) = self.awaiting else { return };
        // Sem botão nenhum por 5 s a captura desiste (ninguém fica preso).
        if self
            .awaiting_since
            .is_some_and(|t| t.elapsed() >= CAPTURE_TIMEOUT)
        {
            self.cancel();
            self.say(tr!(
                "no button pressed -- capture cancelled",
                "nenhum botão apertado -- captura cancelada"
            ));
            return;
        }
        // B do controle: soltar rápido grava, segurar ~1 s cancela.
        let mut cap_pad = m.captured_pad;
        let mut cap_port = m.captured_pad_port;
        if self.device > 0 {
            let port = self.device - 1;
            let east_down = plat.gamepad_button_held(port, GamepadBtn::East);
            let pressed =
                m.captured_pad == Some(GamepadBtn::East) && m.captured_pad_port == Some(port);
            match self.b_hold.step(pressed, east_down, Instant::now()) {
                BHoldAct::Holding => return,
                BHoldAct::Cancel => {
                    self.cancel();
                    self.say(tr!("capture cancelled", "captura cancelada"));
                    return;
                }
                BHoldAct::Tap => {
                    cap_pad = Some(GamepadBtn::East);
                    cap_port = Some(port);
                }
                BHoldAct::None => {}
            }
        }
        let (moved, input) = match self.device {
            0 => {
                let Some(name) = &m.captured_key else { return };
                match cfg.keymap.bind_pad(name, b) {
                    Ok(moved) => (moved, key_label(name)),
                    Err(e) => {
                        log::warn!("rebind {} -> {name}: {e}", b.token());
                        return;
                    }
                }
            }
            n => {
                let (Some(btn), Some(port)) = (cap_pad, cap_port) else {
                    return;
                };
                // Guide/Steam fica do sistema (no Deck abre o menu do Steam):
                // nunca vira botão do jogo.
                if btn == GamepadBtn::Guide {
                    self.say(tr!(
                        "the Guide/Steam button can't be bound",
                        "o botão Guide/Steam não pode ser mapeado"
                    ));
                    return;
                }
                if port != n - 1 {
                    self.say(tr!(
                        format!(
                            "that was controller {} -- press it on controller {n}",
                            port + 1
                        ),
                        format!("esse foi o controle {} -- aperte no controle {n}", port + 1)
                    ));
                    return;
                }
                let family = family_of(&plat.gamepad_slots(), n);
                match pad_map_mut(cfg, n).bind(&btn.string(), b) {
                    Ok(moved) => {
                        plat.set_pad_map(n - 1, pad_map(cfg, n).clone());
                        (moved, pad_label(btn, family))
                    }
                    Err(e) => {
                        log::warn!("rebind {} -> {}: {e}", b.token(), btn.string());
                        return;
                    }
                }
            }
        };
        if let Some(other) = moved {
            let now = self.binding_label(plat, cfg, other);
            self.say(tr!(
                format!(
                    "{input} was {} -- {} moved to {now}",
                    action_name(other),
                    action_name(other)
                ),
                format!(
                    "{input} era do {} -- o {} foi para {now}",
                    action_name(other),
                    action_name(other)
                )
            ));
        }
        let i = ORDER.iter().position(|&o| o == b).unwrap_or(0);
        if self.wizard && i + 1 < ORDER.len() {
            self.sel = ROW_FIRST_BUTTON + i + 1;
            self.awaiting = Some(ORDER[i + 1]);
            self.awaiting_since = Some(Instant::now());
        } else {
            if self.wizard {
                self.say(tr!("all set!", "pronto, tudo configurado!"));
            }
            self.awaiting = None;
            self.awaiting_since = None;
            self.wizard = false;
        }
    }

    fn binding_label(&self, plat: &Platform, cfg: &Config, b: PadButton) -> String {
        match self.device {
            0 => cfg
                .keymap
                .key_for(b)
                .map(|k| key_label(&k.name()))
                .unwrap_or_else(|| "-".to_string()),
            n => {
                let family = family_of(&plat.gamepad_slots(), n);
                pad_map(cfg, n)
                    .button_for(b)
                    .map(|btn| pad_label(btn, family))
                    .unwrap_or_else(|| "-".to_string())
            }
        }
    }

    pub fn draw(&self, d: &mut Screen, plat: &Platform, cfg: &Config) {
        let slots = plat.gamepad_slots();
        let live = plat.live_buttons(&cfg.keymap)[self.device];
        let w = d.size().0 as i32;
        let capture_txt = if self.device == 0 {
            tr!("press a key…", "aperte uma tecla…")
        } else {
            tr!("press a button…", "aperte um botão…")
        };
        let caps: [String; 12] = ORDER.map(|b| {
            if self.awaiting == Some(b) {
                capture_txt.to_string()
            } else {
                self.binding_cap(plat, cfg, b)
            }
        });
        let devices: [String; DEVICES] = std::array::from_fn(device_name);
        let extras = self.extra_labels();
        let lay = layout(w, &caps, &devices, &extras);
        self.last.set(Some(lay));
        let ox = lay.ox;

        // O seletor do aparelho, à direita do título.
        let (bx, by, bw, bh) = lay.device_box;
        if self.sel == ROW_DEVICE {
            d.round_rect(
                bx as f32 - 2.0,
                by as f32 - 2.0,
                bw as f32 + 4.0,
                bh as f32 + 4.0,
                11.0,
                rgba(LILAC),
            );
        }
        d.round_rect(
            bx as f32,
            by as f32,
            bw as f32,
            bh as f32,
            9.0,
            rgba(SEG_BORDER),
        );
        d.round_rect(
            bx as f32 + 1.0,
            by as f32 + 1.0,
            bw as f32 - 2.0,
            bh as f32 - 2.0,
            8.0,
            rgba(SEG_BG),
        );
        for (n, name) in devices.iter().enumerate() {
            let (sx, sy, sw, sh) = lay.devices[n];
            let st = if n == self.device {
                d.round_rect(
                    sx as f32,
                    sy as f32,
                    sw as f32,
                    sh as f32,
                    6.0,
                    rgba(SEG_ON),
                );
                Ui::new(13.0, INK).semi()
            } else if n == 0 || slots.get(n - 1).is_some() {
                Ui::new(13.0, SEG_TEXT)
            } else {
                Ui::new(13.0, SEG_OFF)
            };
            d.ui_in((sx, sy, sw as u32, sh as u32), st, name);
        }

        // O controle.
        let highlight = self.awaiting.or_else(|| {
            (ROW_FIRST_BUTTON..ROW_WIZARD)
                .contains(&self.sel)
                .then(|| ORDER[self.sel - ROW_FIRST_BUTTON])
        });
        draw_snes_pad(d, ox, highlight, &live);

        // Cada tecla, com o nome do botão e a linha até ele.
        let label = Ui::new(12.0, NAME).bold().track(1.0 / 12.0);
        let sy = |y: f32| SVG_TOP + y;
        let is_on = |b: PadButton| {
            let i = ORDER.iter().position(|&o| o == b).unwrap_or(0);
            self.sel == ROW_FIRST_BUTTON + i || self.awaiting == Some(b)
        };
        const DPAD: [PadButton; 4] = [
            PadButton::Up,
            PadButton::Down,
            PadButton::Left,
            PadButton::Right,
        ];
        for (i, &b) in ORDER.iter().enumerate() {
            let on = self.sel == ROW_FIRST_BUTTON + i || self.awaiting == Some(b);
            let (kx, ky, kw, kh) = lay.chips[i];
            let (kx, ky, kw) = (kx as f32, ky as f32, kw as f32);
            let path = lead_path(b, kx - ox, kw);
            if path.len() >= 2 {
                let lit = if b == PadButton::Right {
                    DPAD.iter().any(|&a| is_on(a))
                } else {
                    on
                };
                let lead = if lit { LILAC } else { LEAD };
                let pts: Vec<(f32, f32)> = path.iter().map(|&(x, y)| (ox + x, sy(y))).collect();
                let end = pts[pts.len() - 1];
                d.stroke(&[pts], 1.2, lead);
                d.disc(end.0, end.1, 3.0, rgba(lead));
            }
            // a moldura da tecla
            let (border, fill, ink) = if on {
                (LILAC, KEY_ON_BG, KEY_ON_INK)
            } else {
                (KEY_BORDER, KEY_BG, KEY_INK)
            };
            d.round_rect(kx, ky, kw, kh as f32, 6.0, rgba(border));
            d.round_rect(
                kx + 1.2,
                ky + 1.2,
                kw - 2.4,
                kh as f32 - 2.4,
                4.8,
                rgba(fill),
            );
            let ink = if live[b as usize] { ACCENT } else { ink };
            let st = Ui::new(12.0, ink).semi();
            let text = ui_ellipsize(st, &caps[i], kw - 10.0);
            let tw = ui_measure(st, &text);
            d.ui_baseline(kx + (kw - tw) / 2.0, ky + 16.5, st, &text);
        }
        // Os nomes: L e D-PAD à esquerda, R/X/A/B à direita, os de baixo
        // centrados embaixo das teclas.
        let base = |y: f32| SVG_TOP + y;
        d.ui_baseline(ox + 10.0, base(74.5), label, "L");
        d.ui_baseline(ox + 10.0, base(170.5), label, tr!("D-PAD", "DIRECIONAL"));
        for (name, y) in [("R", 74.5), ("X", 136.5), ("A", 186.5), ("B", 236.5)] {
            let tw = ui_measure(label, name);
            d.ui_baseline(ox + 706.0 - tw, base(y), label, name);
        }
        for (name, cx) in [("SELECT", 250.0), ("START", 362.0), ("Y", 446.0)] {
            let tw = ui_measure(label, name);
            d.ui_baseline(ox + cx - tw / 2.0, base(346.5), label, name);
        }

        // As ações, embaixo.
        for (k, text) in extras.iter().enumerate() {
            let (x, y, bw, bh) = lay.extras[k];
            let sel = self.sel == ROW_WIZARD + k;
            let (border, fill) = if sel {
                (LILAC, KEY_ON_BG)
            } else {
                (KEY_BORDER, SEG_BG)
            };
            d.round_rect(x as f32, y as f32, bw as f32, bh as f32, 8.0, rgba(border));
            d.round_rect(
                x as f32 + 1.0,
                y as f32 + 1.0,
                bw as f32 - 2.0,
                bh as f32 - 2.0,
                7.0,
                rgba(fill),
            );
            let ink = if k == 2 && !sel { DIM_BTN } else { BTN_INK };
            d.ui_in((x, y, bw as u32, bh as u32), Ui::new(13.0, ink), text);
        }

        // O que está acontecendo, embaixo das ações.
        let ty = (lay.extras[0].1 + lay.extras[0].3) as f32 + 16.0;
        if let Some((s, c)) = self.status_line() {
            d.ui_wrapped(ox, ty, 716.0, 18.0, Ui::new(13.0, c), &s);
        }
    }

    /// Os rótulos das três ações, como estão agora.
    fn extra_labels(&self) -> [&'static str; 3] {
        [
            tr!("Set up all, one by one", "Configurar tudo, um a um"),
            if self.testing {
                tr!("Testing…", "Testando…")
            } else {
                tr!("Test buttons", "Testar botões")
            },
            tr!("Restore defaults", "Restaurar padrão"),
        ]
    }

    /// A tecla de cada botão como cabe numa plaquinha: setas viram ↑↓←→ e
    /// o resto é o nome curto.
    fn binding_cap(&self, plat: &Platform, cfg: &Config, b: PadButton) -> String {
        match self.device {
            0 => cfg
                .keymap
                .key_for(b)
                .map(|k| key_cap(&k.name()))
                .unwrap_or_else(|| "–".to_string()),
            n => {
                let family = family_of(&plat.gamepad_slots(), n);
                pad_map(cfg, n)
                    .button_for(b)
                    .map(|btn| match btn {
                        GamepadBtn::DPadUp => "↑".to_string(),
                        GamepadBtn::DPadDown => "↓".to_string(),
                        GamepadBtn::DPadLeft => "←".to_string(),
                        GamepadBtn::DPadRight => "→".to_string(),
                        other => pad_label(other, family),
                    })
                    .unwrap_or_else(|| "–".to_string())
            }
        }
    }

    /// A linha de estado: o teste, a captura (com como cancelar) ou o
    /// último aviso.
    fn status_line(&self) -> Option<(String, (u8, u8, u8))> {
        if self.testing {
            return Some((
                tr!(
                    "press any button -- esc, a click or start+select leave",
                    "aperte qualquer botão -- esc, um clique ou start+select saem"
                )
                .to_string(),
                LILAC,
            ));
        }
        if let Some(b) = self.awaiting {
            let on = match self.device {
                0 => tr!("on the keyboard", "no teclado").to_string(),
                n => tr!(format!("on controller {n}"), format!("no controle {n}")),
            };
            let left = self
                .awaiting_since
                .map(|t| CAPTURE_TIMEOUT.saturating_sub(t.elapsed()).as_secs() + 1)
                .unwrap_or(0);
            let cancel_hint = match (self.device, self.b_hold.progress(Instant::now())) {
                (0, _) => tr!(
                    format!("esc cancels, or wait {left}s"),
                    format!("esc cancela, ou espere {left}s")
                ),
                (_, Some(p)) => tr!(
                    format!("keep holding B to cancel... {}%", (p * 100.0) as u32),
                    format!("segure o B para cancelar... {}%", (p * 100.0) as u32)
                ),
                (_, None) => tr!(
                    format!("hold B for 1s to cancel, or wait {left}s"),
                    format!("segure o B por 1 s para cancelar, ou espere {left}s")
                ),
            };
            return Some((
                tr!(
                    format!(
                        "press the button for {} {on} ({cancel_hint})",
                        action_name(b)
                    ),
                    format!("aperte o botão do {} {on} ({cancel_hint})", action_name(b))
                ),
                LILAC,
            ));
        }
        self.notice
            .as_ref()
            .filter(|(_, at)| at.elapsed() < NOTICE_FOR)
            .map(|(s, _)| (s.clone(), WARN))
    }

    /// A linha sob um clique (x, y locais da tela), pelo layout do último
    /// desenho.
    pub fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        self.last.get().and_then(|lay| lay.row_at(x, y))
    }
}

/// "teclado", "controle 1"...
fn device_name(n: usize) -> String {
    match n {
        0 => tr!("keyboard", "teclado").to_string(),
        n => tr!(format!("controller {n}"), format!("controle {n}")),
    }
}

/// O nome curto de uma tecla do SDL, para a plaquinha.
fn key_cap(sdl: &str) -> String {
    match sdl {
        "Up" => "↑".to_string(),
        "Down" => "↓".to_string(),
        "Left" => "←".to_string(),
        "Right" => "→".to_string(),
        "Return" => "Enter".to_string(),
        "Space" => tr!("Space", "Espaço").to_string(),
        "Left Shift" | "Right Shift" | "Left Ctrl" | "Right Ctrl" | "Left Alt" | "Right Alt"
        | "Left GUI" | "Right GUI" => key_label(sdl),
        other => other.to_string(),
    }
}

/// As cores do protótipo (board Controls).
const LILAC: (u8, u8, u8) = (182, 169, 238);
const LEAD: (u8, u8, u8) = (111, 106, 99);
const NAME: (u8, u8, u8) = (138, 133, 126);
const INK: (u8, u8, u8) = (241, 237, 230);
const SEG_BG: (u8, u8, u8) = (31, 29, 26);
const SEG_BORDER: (u8, u8, u8) = (44, 41, 37);
const SEG_ON: (u8, u8, u8) = (58, 54, 49);
const SEG_TEXT: (u8, u8, u8) = (168, 162, 154);
const SEG_OFF: (u8, u8, u8) = (107, 102, 95);
const KEY_BG: (u8, u8, u8) = (36, 33, 30);
const KEY_BORDER: (u8, u8, u8) = (61, 57, 52);
const KEY_INK: (u8, u8, u8) = (235, 230, 222);
const KEY_ON_BG: (u8, u8, u8) = (43, 37, 64);
const KEY_ON_INK: (u8, u8, u8) = (231, 225, 255);
const BTN_INK: (u8, u8, u8) = (232, 227, 219);
const DIM_BTN: (u8, u8, u8) = (201, 195, 185);

fn rgba(c: (u8, u8, u8)) -> (u8, u8, u8, u8) {
    (c.0, c.1, c.2, 255)
}

/// O topo do desenho (o SVG do protótipo), do seletor e das ações, em
/// coordenadas do tubo.
const SVG_TOP: f32 = 100.0;
const SVG_W: f32 = 716.0;
const SELECT_TOP: f32 = 52.0;
const EXTRAS_TOP: f32 = 464.0;

/// Onde cada coisa da tela mora, em coordenadas locais do tubo: cada
/// aparelho do seletor, uma plaquinha por botão (na ordem de `ORDER`) e as
/// três ações. O desenho guarda o último; o clique lê dele.
#[derive(Clone, Copy, Debug)]
struct Layout {
    ox: f32,
    device_box: (i32, i32, i32, i32),
    devices: [(i32, i32, i32, i32); DEVICES],
    chips: [(i32, i32, i32, i32); 12],
    extras: [(i32, i32, i32, i32); 3],
}

impl Layout {
    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        let inside = |(rx, ry, rw, rh): (i32, i32, i32, i32)| {
            x >= rx && x < rx + rw && y >= ry && y < ry + rh
        };
        if inside(self.device_box) {
            return Some(ROW_DEVICE);
        }
        if let Some(i) = self.chips.iter().position(|&r| inside(r)) {
            return Some(ROW_FIRST_BUTTON + i);
        }
        self.extras
            .iter()
            .position(|&r| inside(r))
            .map(|k| ROW_WIZARD + k)
    }
}

fn key_w(text: &str) -> f32 {
    (ui_measure(Ui::new(12.0, KEY_INK).semi(), text) + 22.0)
        .round()
        .max(21.0)
}

/// As posições do protótipo: L e as setas à esquerda, R/X/A/B encostados
/// à direita, Select, Start e Y embaixo do controle.
fn layout(w: i32, caps: &[String; 12], devices: &[String; DEVICES], extras: &[&str; 3]) -> Layout {
    let ox = ((w as f32 - SVG_W) / 2.0).round();
    let r = |x: f32, y: f32, w: f32, h: f32| {
        (
            x.round() as i32,
            y.round() as i32,
            w.round() as i32,
            h as i32,
        )
    };
    let mut chips = [(0, 0, 0, 0); 12];
    let mut dpad_x = ox + 10.0;
    for (i, &b) in ORDER.iter().enumerate() {
        let kw = key_w(&caps[i]);
        let right = ox + 690.0 - kw;
        chips[i] = match b {
            PadButton::L => r(ox + 30.0, SVG_TOP + 58.0, kw, 24.0),
            PadButton::Up | PadButton::Down | PadButton::Left | PadButton::Right => {
                let c = r(dpad_x, SVG_TOP + 184.0, kw, 24.0);
                dpad_x += kw + 4.0;
                c
            }
            PadButton::R => r(right, SVG_TOP + 58.0, kw, 24.0),
            PadButton::X => r(right, SVG_TOP + 120.0, kw, 24.0),
            PadButton::A => r(right, SVG_TOP + 170.0, kw, 24.0),
            PadButton::B => r(right, SVG_TOP + 220.0, kw, 24.0),
            PadButton::Select => r(ox + 250.0 - kw / 2.0, SVG_TOP + 302.0, kw, 24.0),
            PadButton::Start => r(ox + 362.0 - kw / 2.0, SVG_TOP + 302.0, kw, 24.0),
            PadButton::Y => r(ox + 446.0 - kw / 2.0, SVG_TOP + 302.0, kw, 24.0),
        };
    }
    // O seletor: caixa com 1 px de borda e 3 de folga, segmentos de 28.
    let seg: Vec<f32> = devices
        .iter()
        .map(|s| (ui_measure(Ui::new(13.0, INK).semi(), s) + 28.0).round())
        .collect();
    let inner: f32 = seg.iter().sum::<f32>() + 4.0 * (seg.len() as f32 - 1.0);
    let bw = inner + 8.0;
    let bx = ox + SVG_W - bw;
    let mut devs = [(0, 0, 0, 0); DEVICES];
    let mut x = bx + 4.0;
    for (n, sw) in seg.iter().enumerate() {
        devs[n] = r(x, SELECT_TOP + 4.0, *sw, 28.0);
        x += sw + 4.0;
    }
    let bw_of = |s: &str| (ui_measure(Ui::new(13.0, BTN_INK), s) + 30.0).round();
    let e0 = bw_of(extras[0]);
    let e1 = bw_of(extras[1]);
    let e2 = bw_of(extras[2]);
    Layout {
        ox,
        device_box: r(bx, SELECT_TOP, bw, 36.0),
        devices: devs,
        chips,
        extras: [
            r(ox, EXTRAS_TOP, e0, 36.0),
            r(ox + e0 + 10.0, EXTRAS_TOP, e1, 36.0),
            r(ox + SVG_W - e2, EXTRAS_TOP, e2, 36.0),
        ],
    }
}

/// O caminho da linha de uma tecla até o seu botão, em coordenadas do SVG
/// (`kx` é a esquerda da tecla relativa ao SVG, `kw` a largura); o último
/// ponto é onde fica a bolinha.
fn lead_path(b: PadButton, kx: f32, kw: f32) -> Vec<(f32, f32)> {
    match b {
        PadButton::L => vec![(kx + kw + 9.0, 70.0), (203.0, 70.0), (203.0, 88.0)],
        PadButton::R => vec![(kx - 13.0, 70.0), (513.0, 70.0), (513.0, 88.0)],
        PadButton::X => vec![(kx - 8.0, 132.0), (504.0, 128.0)],
        PadButton::A => vec![(kx - 8.0, 182.0), (546.0, 170.0)],
        PadButton::B => vec![(kx - 8.0, 232.0), (504.0, 212.0)],
        PadButton::Select => vec![(250.0, 290.0), (333.0, 223.0)],
        PadButton::Start => vec![(362.0, 290.0), (384.0, 223.0)],
        PadButton::Y => vec![(446.0, 290.0), (444.0, 188.0)],
        // as quatro setas dividem uma linha só, que sai da última
        PadButton::Right => vec![(kx + kw + 11.0, 196.0), (187.0, 170.0)],
        PadButton::Up | PadButton::Down | PadButton::Left => Vec::new(),
    }
}

/// O controle de Super Nintendo do protótipo (o `<g>` do SVG, escala
/// 0,8): `highlight` ganha o aro lilás (ou acende, nos que não são
/// redondos) e o que está em `pressed` clareia.
fn draw_snes_pad(d: &mut Screen, ox: f32, highlight: Option<PadButton>, pressed: &[bool; 12]) {
    const K: f32 = 0.8;
    let p = |x: f32, y: f32| (ox + 134.0 + K * x, SVG_TOP + 58.0 + K * y);
    let lit = |b: PadButton| highlight == Some(b);
    let down = |b: PadButton| pressed[b as usize];

    // Os ombros, atrás da carcaça.
    for (b, x, name) in [(PadButton::L, 48.0, "L"), (PadButton::R, 336.0, "R")] {
        let (sx, sy) = p(x, 24.0);
        let fill = if lit(b) {
            (196, 186, 240)
        } else if down(b) {
            (190, 189, 196)
        } else {
            (158, 157, 164)
        };
        d.round_rect(sx, sy, 176.0 * K, 52.0 * K, 24.0 * K, rgba(fill));
        let st = Ui::new(13.0 * K, (93, 92, 99)).bold();
        let (tx, ty) = p(x + 88.0, 44.0);
        d.ui_baseline(tx - ui_measure(st, name) / 2.0, ty, st, name);
    }

    // A carcaça: dois círculos e o retângulo entre eles, com sombra.
    let (c1x, cy) = p(130.0, 140.0);
    let (c2x, _) = p(430.0, 140.0);
    let rad = 110.0 * K;
    let (_, r_top) = p(0.0, 50.0);
    let (_, r_bot) = p(0.0, 222.0);
    let spans = |py: f32, grow: f32| -> Vec<(f32, f32)> {
        let r = rad + grow;
        let dy = py - cy;
        if dy.abs() >= r {
            return Vec::new();
        }
        let dx = (r * r - dy * dy).sqrt();
        if py >= r_top - grow && py <= r_bot + grow {
            vec![(c1x - dx, c2x + dx)]
        } else {
            vec![(c1x - dx, c1x + dx), (c2x - dx, c2x + dx)]
        }
    };
    let y0 = (cy - rad - 16.0) as i32;
    let y1 = (cy + rad + 26.0) as i32;
    for grow in [12.0, 9.0, 6.0, 3.0, 0.0] {
        for py in y0..y1 {
            for (l, r) in spans(py as f32 + 0.5 - 8.0, grow) {
                d.hspan(py, l, r, (0, 0, 0, 22));
            }
        }
    }
    let (top_c, bot_c) = ((220.0, 219.0, 224.0), (185.0, 184.0, 190.0));
    let (_, g0) = p(0.0, 30.0);
    let (_, g1) = p(0.0, 250.0);
    for py in y0..y1 {
        let t = ((py as f32 + 0.5 - g0) / (g1 - g0)).clamp(0.0, 1.0);
        let c = (
            (top_c.0 + (bot_c.0 - top_c.0) * t) as u8,
            (top_c.1 + (bot_c.1 - top_c.1) * t) as u8,
            (top_c.2 + (bot_c.2 - top_c.2) * t) as u8,
            255,
        );
        for (l, r) in spans(py as f32 + 0.5, 0.0) {
            d.hspan(py, l, r, c);
        }
    }

    // A bacia do direcional, com o degradê do centro para a borda.
    let dish = 64.0 * K;
    d.disc(c1x, cy, dish + 0.8, (163, 162, 168, 255));
    let (fx, fy) = (c1x, cy - dish * 0.2);
    let steps = 10;
    for s in 0..steps {
        let t = s as f32 / steps as f32;
        let rr = (dish - 0.8) * (1.0 - t * 0.85);
        let (cx, cyy) = (c1x + (fx - c1x) * t, cy + (fy - cy) * t);
        let c = (
            (169.0 + 20.0 * t) as u8,
            (168.0 + 20.0 * t) as u8,
            (174.0 + 20.0 * t) as u8,
            255,
        );
        d.disc(cx, cyy, rr, c);
    }

    // O direcional.
    let dark = (43, 42, 46, 255);
    let (vx, vy) = p(112.0, 84.0);
    d.round_rect(vx, vy, 36.0 * K, 112.0 * K, 5.0 * K, dark);
    let (hx, hy) = p(74.0, 122.0);
    d.round_rect(hx, hy, 112.0 * K, 36.0 * K, 5.0 * K, dark);
    for (b, x, y, w, h) in [
        (PadButton::Up, 112.0, 84.0, 36.0, 38.0),
        (PadButton::Down, 112.0, 158.0, 36.0, 38.0),
        (PadButton::Left, 74.0, 122.0, 38.0, 36.0),
        (PadButton::Right, 148.0, 122.0, 38.0, 36.0),
    ] {
        let tint = if lit(b) {
            Some((182, 169, 238, 230))
        } else if down(b) {
            Some((255, 255, 255, 70))
        } else {
            None
        };
        if let Some(c) = tint {
            let (ax, ay) = p(x, y);
            d.round_rect(ax, ay, w * K, h * K, 5.0 * K, c);
        }
    }
    d.disc(c1x, cy, 9.0 * K, (31, 30, 34, 255));

    // Select e Start: pílulas inclinadas.
    let ang = (-28.0f32).to_radians();
    for (b, cx, name) in [
        (PadButton::Select, 249.0, "SELECT"),
        (PadButton::Start, 313.0, "START"),
    ] {
        let (hx, hy) = (16.0 * ang.cos(), 16.0 * ang.sin());
        let a = p(cx - hx, 165.0 - hy);
        let z = p(cx + hx, 165.0 + hy);
        let c = if lit(b) {
            LILAC
        } else if down(b) {
            (160, 159, 166)
        } else {
            (119, 118, 125)
        };
        d.stroke(&[vec![a, z]], 14.0 * K, c);
        let st = Ui::new(11.0 * K, (123, 122, 129)).semi().track(1.0 / 11.0);
        let (tx, ty) = p(cx, 200.0);
        d.ui_baseline(tx - ui_measure(st, name) / 2.0, ty, st, name);
    }
    let st = Ui::new(12.0 * K, (143, 142, 149)).bold().track(0.25);
    let (tx, ty) = p(281.0, 104.0);
    d.ui_baseline(tx - ui_measure(st, "SIXTEEN") / 2.0, ty, st, "SIXTEEN");

    // As canaletas dos botões de ação, a 45 graus.
    for (cx, cy) in [(414.0, 114.0), (466.0, 166.0)] {
        let h = 35.0 * std::f32::consts::FRAC_1_SQRT_2;
        let a = p(cx - h, cy + h);
        let z = p(cx + h, cy - h);
        d.stroke(&[vec![a, z]], 52.0 * K, (138, 131, 164));
        d.stroke(&[vec![a, z]], 48.0 * K, (156, 149, 182));
    }

    // X, A, B, Y.
    for (b, x, y, color, ink) in [
        (PadButton::X, 440.0, 88.0, (61, 91, 209), (255, 255, 255)),
        (PadButton::A, 492.0, 140.0, (201, 58, 50), (255, 255, 255)),
        (PadButton::B, 440.0, 192.0, (226, 182, 49), (58, 46, 5)),
        (PadButton::Y, 388.0, 140.0, (46, 148, 80), (255, 255, 255)),
    ] {
        let (cx, cy) = p(x, y);
        if lit(b) {
            d.stroke(&[circle(cx, cy, 27.0 * K)], 4.0 * K, LILAC);
        }
        d.disc(cx, cy, 21.0 * K, rgba(color));
        d.disc(cx, cy - 4.0 * K, 15.0 * K, (255, 255, 255, 31));
        if down(b) {
            d.disc(cx, cy, 21.0 * K, (255, 255, 255, 80));
        }
        let name = action_name(b);
        let st = Ui::new(15.0 * K, ink).bold();
        d.ui_baseline(cx - ui_measure(st, name) / 2.0, cy + 5.0 * K, st, name);
    }
}

/// Os pontos de um círculo, para o traço do aro.
fn circle(cx: f32, cy: f32, r: f32) -> Vec<(f32, f32)> {
    (0..=48)
        .map(|i| {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn pad_map(cfg: &Config, device: usize) -> &PadMap {
    if device == 2 {
        &cfg.padmap2
    } else {
        &cfg.padmap
    }
}

fn pad_map_mut(cfg: &mut Config, device: usize) -> &mut PadMap {
    if device == 2 {
        &mut cfg.padmap2
    } else {
        &mut cfg.padmap
    }
}

fn family_of(slots: &[GamepadInfo], device: usize) -> PadFamily {
    slots
        .get(device.wrapping_sub(1))
        .map(|i| i.family)
        .unwrap_or(PadFamily::Generic)
}

/// O nome da ação na lista.
fn action_name(b: PadButton) -> &'static str {
    match b {
        PadButton::Up => tr!("Up", "Cima"),
        PadButton::Down => tr!("Down", "Baixo"),
        PadButton::Left => tr!("Left", "Esquerda"),
        PadButton::Right => tr!("Right", "Direita"),
        PadButton::A => "A",
        PadButton::B => "B",
        PadButton::X => "X",
        PadButton::Y => "Y",
        PadButton::L => "L",
        PadButton::R => "R",
        PadButton::Start => "Start",
        PadButton::Select => "Select",
    }
}

/// A dica da linha dos cheats com o Cheat Genius na tela: o A e o START que a
/// ROM pede são os do SNES, então aqui vão com o nome que têm no controle
/// (`pad`) ou no teclado de quem joga — no Xbox, por exemplo, o A do SNES é o
/// botão B.
pub(crate) fn genius_hint(plat: &Platform, cfg: &Config, pad: bool) -> String {
    let name = |b: PadButton| -> String {
        if let Some(info) = plat.gamepad_slots().first().filter(|_| pad) {
            return cfg
                .padmap
                .button_for(b)
                .map(|p| pad_label(p, info.family))
                .unwrap_or_default();
        }
        cfg.keymap
            .key_for(b)
            .map(|k| key_label(&k.name()))
            .unwrap_or_default()
    };
    let (a, start) = (name(PadButton::A), name(PadButton::Start));
    tr!(
        format!("{a} turns a cheat on · {start} plays"),
        format!("{a} liga o cheat · {start} joga")
    )
}

/// O nome de uma tecla do SDL como as pessoas falam.
fn key_label(sdl: &str) -> String {
    let s = match sdl {
        "Up" => tr!("Up arrow", "Seta cima"),
        "Down" => tr!("Down arrow", "Seta baixo"),
        "Left" => tr!("Left arrow", "Seta esquerda"),
        "Right" => tr!("Right arrow", "Seta direita"),
        "Return" => "Enter",
        "Space" => tr!("Space", "Espaço"),
        "Left Shift" => tr!("Left Shift", "Shift esquerdo"),
        "Right Shift" => tr!("Right Shift", "Shift direito"),
        "Left Ctrl" => tr!("Left Ctrl", "Ctrl esquerdo"),
        "Right Ctrl" => tr!("Right Ctrl", "Ctrl direito"),
        "Left Alt" => tr!("Left Option", "Option esquerdo"),
        "Right Alt" => tr!("Right Option", "Option direito"),
        "Left GUI" => tr!("Left Cmd", "Cmd esquerdo"),
        "Right GUI" => tr!("Right Cmd", "Cmd direito"),
        other => return format!("{} {other}", tr!("Key", "Tecla")),
    };
    s.to_string()
}

/// O botão do controle com o nome impresso nele, pelo fabricante.
fn pad_label(btn: GamepadBtn, family: PadFamily) -> String {
    use PadFamily::*;
    let face = |xbox: &'static str, ps: &'static str, nin: &'static str| match family {
        PlayStation => ps,
        Nintendo => nin,
        Xbox | Generic => xbox,
    };
    let s: &str = match btn {
        GamepadBtn::South => face("A", tr!("Cross", "Xis"), "B"),
        GamepadBtn::East => face("B", tr!("Circle", "Bola"), "A"),
        GamepadBtn::West => face("X", tr!("Square", "Quadrado"), "Y"),
        GamepadBtn::North => face("Y", tr!("Triangle", "Triângulo"), "X"),
        GamepadBtn::LeftShoulder => face("LB", "L1", "L"),
        GamepadBtn::RightShoulder => face("RB", "R1", "R"),
        GamepadBtn::Back => face("View", "Share", "-"),
        GamepadBtn::Start => face("Menu", "Options", "+"),
        GamepadBtn::Guide => face("Xbox", "PS", "Home"),
        GamepadBtn::LeftStick => face("L3", "L3", tr!("Left stick", "Analógico esq.")),
        GamepadBtn::RightStick => face("R3", "R3", tr!("Right stick", "Analógico dir.")),
        GamepadBtn::DPadUp => tr!("D-pad up", "Direcional cima"),
        GamepadBtn::DPadDown => tr!("D-pad down", "Direcional baixo"),
        GamepadBtn::DPadLeft => tr!("D-pad left", "Direcional esquerda"),
        GamepadBtn::DPadRight => tr!("D-pad right", "Direcional direita"),
        other => return other.string(),
    };
    s.to_string()
}

#[cfg(test)]
mod hold_tests {
    use super::*;

    #[test]
    fn row_at_follows_the_drawn_layout() {
        let w = 826;
        let caps: [String; 12] =
            std::array::from_fn(|i| ["Q", "↑", "Right Shift", "Enter"][i % 4].to_string());
        let devices: [String; DEVICES] = std::array::from_fn(device_name);
        let lay = layout(
            w,
            &caps,
            &devices,
            &["Set up all", "Test buttons", "Restore defaults"],
        );
        let center = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
        let (dx, dy) = center(lay.device_box);
        assert_eq!(lay.row_at(dx, dy), Some(ROW_DEVICE));
        for (i, &r) in lay.chips.iter().enumerate() {
            let (x, y) = center(r);
            assert_eq!(lay.row_at(x, y), Some(ROW_FIRST_BUTTON + i));
        }
        for (k, &r) in lay.extras.iter().enumerate() {
            let (x, y) = center(r);
            assert_eq!(lay.row_at(x, y), Some(ROW_WIZARD + k));
        }
        // o meio do controle não é linha nenhuma
        let mid = (lay.ox as i32 + 134 + 224, SVG_TOP as i32 + 58 + 112);
        assert_eq!(lay.row_at(mid.0, mid.1), None);
        // nada se sobrepõe
        let mut all: Vec<_> = vec![lay.device_box];
        all.extend(lay.chips);
        all.extend(lay.extras);
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                let apart =
                    a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1;
                assert!(apart, "{a:?} e {b:?} se sobrepõem");
            }
        }
    }

    #[test]
    fn a_quick_tap_of_b_binds_it_on_release() {
        let t0 = Instant::now();
        let mut h = BHold::default();
        assert_eq!(h.step(false, false, t0), BHoldAct::None);
        assert_eq!(h.step(true, true, t0), BHoldAct::Holding);
        assert_eq!(
            h.step(false, true, t0 + Duration::from_millis(300)),
            BHoldAct::Holding
        );
        assert_eq!(
            h.step(false, false, t0 + Duration::from_millis(400)),
            BHoldAct::Tap
        );
        assert_eq!(h.progress(t0), None);
    }

    #[test]
    fn holding_b_for_a_second_cancels() {
        let t0 = Instant::now();
        let mut h = BHold::default();
        h.step(true, true, t0);
        let p = h.progress(t0 + Duration::from_millis(500)).unwrap();
        assert!((p - 0.5).abs() < 0.01);
        assert_eq!(
            h.step(false, true, t0 + Duration::from_millis(999)),
            BHoldAct::Holding
        );
        assert_eq!(
            h.step(false, true, t0 + Duration::from_millis(1000)),
            BHoldAct::Cancel
        );
        // Depois de cancelar, o B segurado não vira outro "tap" ao soltar.
        assert_eq!(
            h.step(false, false, t0 + Duration::from_millis(1100)),
            BHoldAct::None
        );
    }
}
