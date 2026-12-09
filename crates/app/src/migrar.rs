//! Migração para a 2.0: cada `roms/<jogo>.{sfc,smc,zip}` com as artes de
//! `assets/<tipo>/<jogo>.png` e o manual de `assets/manual/` vira um
//! `roms/<jogo>.sixt`.
//!
//! O nome do arquivo não muda, então saves (`saves/<jogo>/`) e notas
//! continuam onde estão. Nada é apagado: a ROM solta vai para
//! `backup-2.0/roms/` (se ficasse em `roms/` seria um segundo jogo igual) e
//! as artes e os manuais continuam em `assets/`. A ROM só sai depois que o
//! `.sixt` foi gravado e relido com a ROM idêntica. Rodar de novo não refaz
//! um jogo que já tem `.sixt`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use sixteen_domain::library::{self, ARCHIVE_EXTS};
use sixteen_domain::sixt::{Builder, Sixt, EXT};
use sixteen_domain::ROM_EXTS;

/// As pastas envolvidas — `dirs::*` no app, temporárias nos testes.
pub struct Pastas {
    pub roms: PathBuf,
    pub assets: PathBuf,
    pub backup: PathBuf,
}

impl Pastas {
    pub fn do_app() -> Self {
        Pastas {
            roms: crate::dirs::roms_dir(),
            assets: crate::dirs::assets_dir(),
            backup: crate::dirs::app_root().join("backup-2.0"),
        }
    }
}

/// O que a migração faz com um jogo.
#[derive(Debug)]
pub struct Jogo {
    pub nome: String,
    pub rom: PathBuf,
    /// Arte do cartucho em `assets/cartridge/`.
    pub cartucho: Option<PathBuf>,
    /// `(origem, nome do asset)`: `box`, `logo`, `backcover`.
    pub artes: Vec<(PathBuf, String)>,
    /// PDF, pasta de páginas ou imagem única.
    pub manual: Option<PathBuf>,
}

impl Jogo {
    pub fn resumo(&self) -> String {
        let mut partes = Vec::new();
        if self.cartucho.is_some() {
            partes.push("cartucho".to_string());
        }
        partes.extend(self.artes.iter().map(|(_, n)| n.clone()));
        if self.manual.is_some() {
            partes.push("manual".into());
        }
        if partes.is_empty() {
            partes.push("só a rom".into());
        }
        format!("{} ← {}", self.nome, partes.join(", "))
    }
}

fn eh_rom_solta(p: &Path) -> bool {
    let oculto = p
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.'));
    !oculto
        && p.is_file()
        && p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .is_some_and(|e| ROM_EXTS.contains(&e.as_str()) || ARCHIVE_EXTS.contains(&e.as_str()))
}

fn ext_minuscula(p: &Path) -> Option<String> {
    Some(p.extension()?.to_str()?.to_ascii_lowercase())
}

/// Os jogos a migrar: as ROMs soltas no primeiro nível de `roms/` que ainda
/// não têm `<nome>.sixt` ao lado. Só lê, não muda nada.
pub fn planejar(p: &Pastas) -> Result<Vec<Jogo>> {
    let mut roms: Vec<PathBuf> = fs::read_dir(&p.roms)
        .with_context(|| format!("lendo {}", p.roms.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|path| eh_rom_solta(path))
        .collect();
    roms.sort();
    Ok(roms
        .into_iter()
        .filter_map(|rom| planejar_rom(p, rom))
        .collect())
}

/// O plano de um jogo só (o botão "Criar .sixt" da estante): `None` se já
/// existe `<nome>.sixt` ao lado. Só lê, não muda nada.
pub fn planejar_rom(p: &Pastas, rom: PathBuf) -> Option<Jogo> {
    let nome = library::game_name(&rom);
    if p.roms.join(format!("{nome}.{EXT}")).exists() {
        return None;
    }
    let rom_str = rom.to_string_lossy();
    let arte = |tipo: &str| crate::shelf::find_local_art(&p.assets.join(tipo), &rom_str);
    let artes = [
        ("cover", "box"),
        ("logo", "logo"),
        ("backcover", "backcover"),
    ]
    .iter()
    .filter_map(|(tipo, asset)| {
        let origem = arte(tipo)?;
        let ext = ext_minuscula(&origem)?;
        Some((origem, format!("{asset}.{ext}")))
    })
    .collect();
    Some(Jogo {
        cartucho: arte("cartridge"),
        artes,
        manual: crate::shelf::find_local_manual(&p.assets.join("manual"), &rom_str),
        nome,
        rom,
    })
}

/// O `infos.json` de um jogo a partir da tabela embutida (ano, publisher,
/// região, notas e tempos do HowLongToBeat).
pub fn infos_json(i: &sixteen_domain::InfosData) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    m.insert("name".into(), i.name.clone().into());
    let campos = [
        ("year", &i.year),
        ("publisher", &i.publisher),
        ("region", &i.region),
        ("igdb_rating", &i.nota),
        ("critic_rating", &i.nota_critica),
    ];
    for (k, v) in campos {
        if let Some(v) = v {
            m.insert(k.into(), v.clone().into());
        }
    }
    if let Some(v) = i.hltb_main {
        m.insert("hltb_main_minutes".into(), v.into());
    }
    if let Some(v) = i.hltb_extra {
        m.insert("hltb_extra_minutes".into(), v.into());
    }
    serde_json::Value::Object(m)
}

/// Região e ano no manifest e o `infos.json`, se a tabela embutida conhece
/// a ROM (pelo CRC32). `false` = não conhece; nada muda.
pub fn aplicar_infos(b: &mut Builder) -> Result<bool> {
    let crc = b.manifest_mut().rom_crc32.clone();
    let Some(i) = sixteen_domain::infos::lookup(&crc) else {
        return Ok(false);
    };
    let m = b.manifest_mut();
    m.region = i.region.clone();
    m.year = i
        .year
        .as_deref()
        .and_then(|y| y.get(..4))
        .and_then(|y| y.parse().ok());
    b.asset("infos.json", serde_json::to_vec_pretty(&infos_json(&i))?)?;
    Ok(true)
}

/// A arte do cartucho como PNG (outro formato é convertido).
fn png(path: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(path).with_context(|| format!("lendo {}", path.display()))?;
    if bytes.starts_with(b"\x89PNG") {
        return Ok(bytes);
    }
    let img = image::load_from_memory(&bytes)
        .with_context(|| format!("decodificando {}", path.display()))?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// Monta o `.sixt` de um jogo e tira a ROM solta de `roms/`.
pub fn migrar_jogo(p: &Pastas, j: &Jogo) -> Result<PathBuf> {
    let rom = library::load_rom(&j.rom).with_context(|| format!("lendo {}", j.rom.display()))?;
    // Para um zip, o nome que vai no manifest é o do jogo com `.sfc`.
    let nome_rom = if ext_minuscula(&j.rom).as_deref() == Some("zip") {
        format!("{}.sfc", j.nome)
    } else {
        j.rom
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let mut b = Builder::new(&rom, &nome_rom)?;
    if let Some(c) = &j.cartucho {
        b.cover(png(c)?);
    }
    for (origem, nome) in &j.artes {
        b.asset(
            nome,
            fs::read(origem).with_context(|| format!("lendo {}", origem.display()))?,
        )?;
    }
    if let Some(m) = &j.manual {
        if m.is_dir() {
            for pg in crate::manual::image_pages(m).unwrap_or_default() {
                let nome = pg.file_name().unwrap_or_default().to_string_lossy();
                b.asset(&format!("manual/{nome}"), fs::read(&pg)?)?;
            }
        } else {
            let ext = ext_minuscula(m).unwrap_or_else(|| "pdf".into());
            b.asset(&format!("manual.{ext}"), fs::read(m)?)?;
        }
    }
    aplicar_infos(&mut b)?;
    let destino = p.roms.join(format!("{}.{EXT}", j.nome));
    b.write(&destino)?;
    // Confere antes de tirar a ROM do lugar: a do `.sixt` tem que ser a mesma
    // (sem o cabeçalho de copiadora, se havia).
    let id = sixteen_domain::RomId::from_bytes(&rom)?;
    if Sixt::open(&destino)?.rom()? != rom[id.header_len..] {
        let _ = fs::remove_file(&destino);
        bail!("{}: o .sixt gravado não devolveu a mesma rom", j.nome);
    }
    let backup = p.backup.join("roms");
    fs::create_dir_all(&backup)?;
    let para = backup.join(j.rom.file_name().unwrap_or_default());
    if fs::rename(&j.rom, &para).is_err() {
        fs::copy(&j.rom, &para)?;
        fs::remove_file(&j.rom)?;
    }
    Ok(destino)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migra_sem_perder_nada_e_nao_repete() {
        let root = std::env::temp_dir().join(format!("sixteen-migrar-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let p = Pastas {
            roms: root.join("roms"),
            assets: root.join("assets"),
            backup: root.join("backup-2.0"),
        };
        for d in ["cover", "logo", "cartridge", "manual/Game (USA)"] {
            fs::create_dir_all(p.assets.join(d)).unwrap();
        }
        fs::create_dir_all(&p.roms).unwrap();
        let rom: Vec<u8> = (0..0x8000u32).map(|i| (i % 249) as u8).collect();
        fs::write(p.roms.join("Game (USA).sfc"), &rom).unwrap();
        let outra: Vec<u8> = rom.iter().map(|b| b ^ 0x5A).collect();
        fs::write(p.roms.join("Sem Arte.sfc"), &outra).unwrap();
        let cart_png = {
            let mut c = std::io::Cursor::new(Vec::new());
            image::RgbaImage::new(3, 2)
                .write_to(&mut c, image::ImageFormat::Png)
                .unwrap();
            c.into_inner()
        };
        fs::write(p.assets.join("cartridge/Game (USA).png"), &cart_png).unwrap();
        fs::write(p.assets.join("cover/Game (USA).png"), b"capa").unwrap();
        fs::write(p.assets.join("manual/Game (USA)/001.jpg"), b"p1").unwrap();
        fs::write(p.assets.join("manual/Game (USA)/._001.jpg"), b"lixo").unwrap();

        let plano = planejar(&p).unwrap();
        assert_eq!(plano.len(), 2);
        for j in &plano {
            migrar_jogo(&p, j).unwrap();
        }

        let s = Sixt::open(p.roms.join("Game (USA).sixt")).unwrap();
        assert_eq!(s.rom().unwrap(), rom);
        assert_eq!(
            s.read(s.find(sixteen_domain::sixt::Kind::Cover).unwrap())
                .unwrap(),
            cart_png
        );
        assert_eq!(s.read(s.asset("box.png").unwrap()).unwrap(), b"capa");
        let pages: Vec<_> = s
            .assets_under("manual/")
            .iter()
            .map(|e| e.name.clone())
            .collect();
        assert_eq!(pages, ["manual/001.jpg"]);
        let sem = Sixt::open(p.roms.join("Sem Arte.sixt")).unwrap();
        assert!(sem.find(sixteen_domain::sixt::Kind::Cover).is_none());
        assert_eq!(sem.rom().unwrap(), outra);
        // Nada apagado: as roms no backup, a arte ainda em assets/.
        assert!(p.backup.join("roms/Game (USA).sfc").is_file());
        assert!(p.assets.join("cover/Game (USA).png").is_file());
        // A varredura vê só os dois .sixt, e rodar de novo não refaz nada.
        let scanned = library::scan(&p.roms).unwrap();
        assert_eq!(scanned.len(), 2);
        assert!(scanned.iter().all(|r| library::is_sixt(&r.path)));
        assert!(planejar(&p).unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
