//! O contêiner `.sixt` (2.0): um arquivo por jogo com a ROM, a arte, o
//! manual e o preset do emulador. O app só lê — os saves ficam fora, em
//! `saves/<jogo>/`.
//!
//! ```text
//! cabeçalho  SXTN | versão | flags | tamanho do índice | crc32 do índice   (16 bytes)
//! índice     nº de blocos, e por bloco: tipo, compressão, nome, offset,
//!            tamanho guardado, tamanho real, crc32 do conteúdo real
//! blocos     manifest.json | rom (.sfc sem cabeçalho de copiadora, zstd)
//!            | cover (arte do cartucho, PNG) | assets/... | config
//! ```
//!
//! Inteiros em little-endian. Abrir lê só o cabeçalho e o índice; cada bloco
//! é lido sob demanda e conferido pelo CRC32 do conteúdo descomprimido.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Extensão do arquivo.
pub const EXT: &str = "sixt";

const MAGIC: [u8; 4] = *b"SXTN";
const VERSION: u16 = 1;
const HEADER_LEN: usize = 16;
/// Tetos para um arquivo malformado ou hostil não pedir memória à toa.
const MAX_INDEX: usize = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 10_000;
const MAX_ROM: u64 = 32 * 1024 * 1024;
const MAX_BLOCK: u64 = 512 * 1024 * 1024;
/// Teto do conteúdo descomprimido por tipo de bloco. Um bloco zstd de poucos
/// KB pode declarar centenas de MB; sem isto um `.sixt` hostil derrubaria o
/// app por falta de memória (as capas são lidas em threads da estante).
const MAX_SMALL_BLOCK: u64 = 1024 * 1024; // manifest, config
const MAX_ART_BLOCK: u64 = 32 * 1024 * 1024; // cartucho
const MAX_ASSET_BLOCK: u64 = 128 * 1024 * 1024; // manual.pdf, fotos, trilha
/// Soma de todos os blocos descomprimidos de um arquivo.
const MAX_TOTAL_RAW: u64 = 1024 * 1024 * 1024;
/// Reserva inicial do buffer de saída; cresce conforme o zstd entrega.
const INITIAL_RESERVE: u64 = 1024 * 1024;

/// O maior conteúdo descomprimido aceito para um bloco do tipo `kind`.
fn max_raw(kind: Kind) -> u64 {
    match kind {
        Kind::Manifest | Kind::Config => MAX_SMALL_BLOCK,
        Kind::Rom => MAX_ROM,
        Kind::Cover => MAX_ART_BLOCK,
        Kind::Asset => MAX_ASSET_BLOCK,
    }
}
/// Nível do zstd: o arquivo é montado uma vez e lido sempre.
const ZSTD_LEVEL: i32 = 19;

#[derive(Debug, thiserror::Error)]
pub enum SixtError {
    #[error("não é um arquivo .sixt")]
    NotSixt,
    #[error(".sixt versão {0}, mais nova que este SixteeN entende")]
    NewerVersion(u16),
    #[error(".sixt malformado: {0}")]
    Malformed(&'static str),
    #[error("bloco {0} corrompido (crc32 não confere)")]
    Corrupt(String),
    #[error("o .sixt não tem {0}")]
    Missing(&'static str),
    #[error("manifest.json inválido: {0}")]
    Manifest(#[from] serde_json::Error),
    #[error("{0}")]
    Rom(#[from] crate::rom::RomError),
    #[error("lendo .sixt: {0}")]
    Io(#[from] std::io::Error),
}

/// O que um bloco guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Manifest,
    Rom,
    /// A arte do cartucho (a que entra no slot do console), em PNG.
    Cover,
    /// Arquivo nomeado: `box.png`, `logo.png`, `backcover.png`,
    /// `manual.pdf`, `manual/001.jpg`, screenshots, trilha, patches, cheats.
    Asset,
    /// Preset do emulador (vídeo, filtro, controles), JSON.
    Config,
}

impl Kind {
    fn code(self) -> u8 {
        match self {
            Kind::Manifest => 1,
            Kind::Rom => 2,
            Kind::Cover => 3,
            Kind::Asset => 4,
            Kind::Config => 5,
        }
    }

    fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            1 => Kind::Manifest,
            2 => Kind::Rom,
            3 => Kind::Cover,
            4 => Kind::Asset,
            5 => Kind::Config,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Zstd,
}

/// Uma entrada do índice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    /// Nome do asset (`manual/001.jpg`); vazio nos outros tipos.
    pub name: String,
    pub compression: Compression,
    offset: u64,
    stored_len: u64,
    /// Tamanho do conteúdo descomprimido.
    pub raw_len: u64,
    crc32: u32,
}

/// O `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Manifest {
    /// Nome do jogo para exibir (`Aladdin (USA)`).
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
    /// Nome do arquivo de onde a ROM veio (`Aladdin (USA).sfc`).
    #[serde(default)]
    pub rom_name: String,
    /// sha1 e crc32 (hex minúsculo) da ROM guardada, sem cabeçalho de
    /// copiadora — os mesmos dos DATs No-Intro e do `RomId`.
    pub rom_sha1: String,
    pub rom_crc32: String,
    pub rom_size: u64,
}

/// Um `.sixt` aberto: só o índice em memória.
#[derive(Debug, Clone)]
pub struct Sixt {
    path: PathBuf,
    entries: Vec<Entry>,
}

fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes(b.try_into().unwrap())
}
fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes(b.try_into().unwrap())
}
fn le64(b: &[u8]) -> u64 {
    u64::from_le_bytes(b.try_into().unwrap())
}

/// Nome de asset seguro: relativo, sem `..`, sem barra invertida — a
/// ferramenta de extração grava por ele.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 1024
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && name
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

fn parse_index(idx: &[u8], file_len: u64) -> Result<Vec<Entry>, SixtError> {
    let bad = SixtError::Malformed;
    let count = le32(idx.get(..4).ok_or(bad("índice curto"))?) as usize;
    if count > MAX_ENTRIES {
        return Err(bad("blocos demais"));
    }
    let mut out = Vec::with_capacity(count);
    let mut i = 4;
    let mut total_raw: u64 = 0;
    for _ in 0..count {
        let head = idx.get(i..i + 4).ok_or(bad("índice curto"))?;
        let kind = Kind::from_code(head[0]).ok_or(bad("tipo de bloco desconhecido"))?;
        let compression = match head[1] {
            0 => Compression::None,
            1 => Compression::Zstd,
            _ => return Err(bad("compressão desconhecida")),
        };
        let name_len = le16(&head[2..4]) as usize;
        i += 4;
        let name = std::str::from_utf8(idx.get(i..i + name_len).ok_or(bad("índice curto"))?)
            .map_err(|_| bad("nome não é UTF-8"))?
            .to_string();
        i += name_len;
        let nums = idx.get(i..i + 28).ok_or(bad("índice curto"))?;
        let (offset, stored_len, raw_len) =
            (le64(&nums[..8]), le64(&nums[8..16]), le64(&nums[16..24]));
        let crc32 = le32(&nums[24..28]);
        i += 28;
        if kind == Kind::Asset && !valid_name(&name) {
            return Err(bad("nome de asset inválido"));
        }
        let end = offset
            .checked_add(stored_len)
            .ok_or(bad("bloco fora do arquivo"))?;
        if end > file_len || stored_len > MAX_BLOCK || raw_len > MAX_BLOCK {
            return Err(bad("bloco fora do arquivo"));
        }
        total_raw = total_raw.saturating_add(raw_len);
        if total_raw > MAX_TOTAL_RAW {
            return Err(bad("conteúdo descomprimido grande demais"));
        }
        out.push(Entry {
            kind,
            name,
            compression,
            offset,
            stored_len,
            raw_len,
            crc32,
        });
    }
    Ok(out)
}

impl Sixt {
    /// Abre `path` lendo só o cabeçalho e o índice.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SixtError> {
        let path = path.as_ref();
        let mut f = File::open(path)?;
        let file_len = f.metadata()?.len();
        let mut head = [0u8; HEADER_LEN];
        f.read_exact(&mut head).map_err(|_| SixtError::NotSixt)?;
        if head[..4] != MAGIC {
            return Err(SixtError::NotSixt);
        }
        let version = le16(&head[4..6]);
        if version > VERSION {
            return Err(SixtError::NewerVersion(version));
        }
        let index_len = le32(&head[8..12]) as usize;
        let index_crc = le32(&head[12..16]);
        if index_len > MAX_INDEX || (HEADER_LEN + index_len) as u64 > file_len {
            return Err(SixtError::Malformed("índice fora do arquivo"));
        }
        let mut idx = vec![0u8; index_len];
        f.read_exact(&mut idx)?;
        if crc32fast::hash(&idx) != index_crc {
            return Err(SixtError::Corrupt("índice".into()));
        }
        Ok(Sixt {
            path: path.to_path_buf(),
            entries: parse_index(&idx, file_len)?,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// O primeiro bloco do tipo `kind` (para os tipos sem nome).
    pub fn find(&self, kind: Kind) -> Option<&Entry> {
        self.entries.iter().find(|e| e.kind == kind)
    }

    /// O asset `name` (`manual.pdf`, `manual/001.jpg`).
    pub fn asset(&self, name: &str) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| e.kind == Kind::Asset && e.name == name)
    }

    /// Os assets cujo nome começa com `prefix` (`manual/`), em ordem de nome.
    pub fn assets_under(&self, prefix: &str) -> Vec<&Entry> {
        let mut v: Vec<_> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Asset && e.name.starts_with(prefix))
            .collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }

    /// O conteúdo de `entry`, descomprimido e conferido pelo CRC32.
    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>, SixtError> {
        if entry.raw_len > max_raw(entry.kind) {
            return Err(SixtError::Malformed("bloco grande demais para o tipo"));
        }
        let mut f = File::open(&self.path)?;
        f.seek(SeekFrom::Start(entry.offset))?;
        let mut stored = vec![0u8; entry.stored_len as usize];
        f.read_exact(&mut stored)?;
        let raw = match entry.compression {
            Compression::None => stored,
            Compression::Zstd => {
                let mut out = Vec::with_capacity(entry.raw_len.min(INITIAL_RESERVE) as usize);
                zstd::stream::read::Decoder::new(&stored[..])?
                    .take(entry.raw_len + 1)
                    .read_to_end(&mut out)
                    .map_err(|_| SixtError::Corrupt(block_label(entry)))?;
                out
            }
        };
        if raw.len() as u64 != entry.raw_len || crc32fast::hash(&raw) != entry.crc32 {
            return Err(SixtError::Corrupt(block_label(entry)));
        }
        Ok(raw)
    }

    pub fn manifest(&self) -> Result<Manifest, SixtError> {
        let e = self
            .find(Kind::Manifest)
            .ok_or(SixtError::Missing("manifest.json"))?;
        Ok(serde_json::from_slice(&self.read(e)?)?)
    }

    /// A ROM, pronta para o core (sem cabeçalho de copiadora).
    pub fn rom(&self) -> Result<Vec<u8>, SixtError> {
        let e = self.find(Kind::Rom).ok_or(SixtError::Missing("rom"))?;
        if e.raw_len > MAX_ROM {
            return Err(SixtError::Malformed("rom passa de 32 MB"));
        }
        self.read(e)
    }
}

fn block_label(e: &Entry) -> String {
    match e.kind {
        Kind::Asset => e.name.clone(),
        Kind::Manifest => "manifest.json".into(),
        Kind::Rom => "rom".into(),
        Kind::Cover => "cover".into(),
        Kind::Config => "config".into(),
    }
}

/// Um bloco pronto para gravar: tipo, nome, compressão, bytes guardados e o
/// conteúdo real (para o tamanho e o CRC32 do índice).
type Stored<'a> = (Kind, &'a str, Compression, Vec<u8>, &'a [u8]);

/// Monta um `.sixt`.
pub struct Builder {
    manifest: Manifest,
    rom: Vec<u8>,
    cover: Option<Vec<u8>>,
    assets: Vec<(String, Vec<u8>)>,
    config: Option<Vec<u8>>,
}

impl Builder {
    /// A partir dos bytes da ROM como vieram do arquivo (`rom_name` é o nome
    /// dele): tira o cabeçalho de copiadora de 512 bytes, se houver, e
    /// preenche sha1/crc32/tamanho no manifest. O título começa como o nome
    /// do arquivo sem extensão.
    pub fn new(rom: &[u8], rom_name: &str) -> Result<Self, SixtError> {
        let id = crate::rom::RomId::from_bytes(rom)?;
        let rom = rom[id.header_len..].to_vec();
        if rom.len() as u64 > MAX_ROM {
            return Err(SixtError::Malformed("rom passa de 32 MB"));
        }
        let title = Path::new(rom_name)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(Builder {
            manifest: Manifest {
                title,
                region: None,
                year: None,
                rom_name: rom_name.to_string(),
                rom_sha1: id.sha1,
                rom_crc32: id.crc32,
                rom_size: rom.len() as u64,
            },
            rom,
            cover: None,
            assets: Vec::new(),
            config: None,
        })
    }

    /// Tudo de um `.sixt` já existente, para acrescentar ou trocar blocos e
    /// gravar de novo. Lê e confere cada bloco.
    pub fn from_sixt(s: &Sixt) -> Result<Self, SixtError> {
        let mut b = Builder {
            manifest: s.manifest()?,
            rom: s.rom()?,
            cover: None,
            assets: Vec::new(),
            config: None,
        };
        for e in s.entries() {
            match e.kind {
                Kind::Cover => b.cover = Some(s.read(e)?),
                Kind::Config => b.config = Some(s.read(e)?),
                Kind::Asset => b.assets.push((e.name.clone(), s.read(e)?)),
                Kind::Manifest | Kind::Rom => {}
            }
        }
        Ok(b)
    }

    /// Tira o asset `name`; `false` se não havia.
    pub fn remove_asset(&mut self, name: &str) -> bool {
        let before = self.assets.len();
        self.assets.retain(|(n, _)| n != name);
        self.assets.len() != before
    }

    pub fn manifest_mut(&mut self) -> &mut Manifest {
        &mut self.manifest
    }

    /// A arte do cartucho, em PNG.
    pub fn cover(&mut self, png: Vec<u8>) -> &mut Self {
        self.cover = Some(png);
        self
    }

    pub fn config(&mut self, json: Vec<u8>) -> &mut Self {
        self.config = Some(json);
        self
    }

    /// Acrescenta (ou troca) o asset `name`.
    pub fn asset(&mut self, name: &str, bytes: Vec<u8>) -> Result<&mut Self, SixtError> {
        if !valid_name(name) {
            return Err(SixtError::Malformed("nome de asset inválido"));
        }
        if bytes.len() as u64 > MAX_ASSET_BLOCK {
            return Err(SixtError::Malformed("asset passa de 128 MB"));
        }
        self.assets.retain(|(n, _)| n != name);
        self.assets.push((name.to_string(), bytes));
        Ok(self)
    }

    /// O arquivo inteiro.
    pub fn build(&self) -> Result<Vec<u8>, SixtError> {
        let manifest = serde_json::to_vec_pretty(&self.manifest)?;
        let mut blocks: Vec<(Kind, &str, &[u8], bool)> = vec![
            (Kind::Manifest, "", &manifest, true),
            (Kind::Rom, "", &self.rom, true),
        ];
        if let Some(c) = &self.cover {
            blocks.push((Kind::Cover, "", c, false));
        }
        if let Some(c) = &self.config {
            blocks.push((Kind::Config, "", c, true));
        }
        let mut assets: Vec<_> = self.assets.iter().collect();
        assets.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, bytes) in assets {
            blocks.push((Kind::Asset, name, bytes, true));
        }

        // Comprime o que vale a pena: PNG/JPEG/PDF quase não encolhem, então
        // o zstd só fica quando economiza pelo menos 5%.
        let mut stored: Vec<Stored> = Vec::new();
        for (kind, name, raw, try_zstd) in blocks {
            let mut pick = (Compression::None, raw.to_vec());
            if try_zstd {
                let z = zstd::bulk::compress(raw, ZSTD_LEVEL)?;
                if (z.len() as f64) < raw.len() as f64 * 0.95 {
                    pick = (Compression::Zstd, z);
                }
            }
            stored.push((kind, name, pick.0, pick.1, raw));
        }

        let index_len = 4 + stored
            .iter()
            .map(|(_, n, ..)| 4 + n.len() + 28)
            .sum::<usize>();
        let mut offset = (HEADER_LEN + index_len) as u64;
        let mut idx = Vec::with_capacity(index_len);
        idx.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        for (kind, name, comp, data, raw) in &stored {
            idx.push(kind.code());
            idx.push(match comp {
                Compression::None => 0,
                Compression::Zstd => 1,
            });
            idx.extend_from_slice(&(name.len() as u16).to_le_bytes());
            idx.extend_from_slice(name.as_bytes());
            idx.extend_from_slice(&offset.to_le_bytes());
            idx.extend_from_slice(&(data.len() as u64).to_le_bytes());
            idx.extend_from_slice(&(raw.len() as u64).to_le_bytes());
            idx.extend_from_slice(&crc32fast::hash(raw).to_le_bytes());
            offset += data.len() as u64;
        }
        debug_assert_eq!(idx.len(), index_len);

        let mut out = Vec::with_capacity(offset as usize);
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(index_len as u32).to_le_bytes());
        out.extend_from_slice(&crc32fast::hash(&idx).to_le_bytes());
        out.extend_from_slice(&idx);
        for (_, _, _, data, _) in &stored {
            out.extend_from_slice(data);
        }
        Ok(out)
    }

    /// Grava em `path` de forma atômica (temporário + rename).
    pub fn write(&self, path: &Path) -> Result<(), SixtError> {
        crate::fsutil::write_atomic(path, self.build()?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rom() -> Vec<u8> {
        (0..0x10000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 24) as u8 ^ (i as u8 & 3))
            .collect()
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sixt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample() -> Builder {
        let mut b = Builder::new(&rom(), "Game (USA).sfc").unwrap();
        b.cover(b"\x89PNG fake cart".to_vec())
            .config(br#"{"look":"rf"}"#.to_vec());
        b.asset("box.png", b"caixa".to_vec()).unwrap();
        b.asset("manual/002.jpg", b"pg2".to_vec()).unwrap();
        b.asset("manual/001.jpg", b"pg1".to_vec()).unwrap();
        b.asset("cheats.txt", "texto ".repeat(200).into_bytes())
            .unwrap();
        b
    }

    #[test]
    fn build_open_and_read_every_block() {
        let dir = tmp("roundtrip");
        let path = dir.join("Game (USA).sixt");
        sample().write(&path).unwrap();

        let s = Sixt::open(&path).unwrap();
        let m = s.manifest().unwrap();
        assert_eq!(m.title, "Game (USA)");
        assert_eq!(m.rom_name, "Game (USA).sfc");
        let id = crate::rom::RomId::from_bytes(&rom()).unwrap();
        assert_eq!(
            (m.rom_sha1.as_str(), m.rom_size),
            (id.sha1.as_str(), 0x10000)
        );
        assert_eq!(s.rom().unwrap(), rom());
        assert_eq!(
            s.read(s.find(Kind::Cover).unwrap()).unwrap(),
            b"\x89PNG fake cart"
        );
        assert_eq!(
            s.read(s.find(Kind::Config).unwrap()).unwrap(),
            br#"{"look":"rf"}"#
        );
        assert_eq!(s.read(s.asset("box.png").unwrap()).unwrap(), b"caixa");
        let pages: Vec<_> = s
            .assets_under("manual/")
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(pages, ["manual/001.jpg", "manual/002.jpg"]);
        // Texto repetido comprime; a "imagem" curta fica como está.
        assert_eq!(
            s.asset("cheats.txt").unwrap().compression,
            Compression::Zstd
        );
        assert_eq!(s.asset("box.png").unwrap().compression, Compression::None);
        assert!(s.asset("nada").is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn copier_header_is_stripped_and_hashes_match_the_bare_rom() {
        let mut headered = vec![0u8; 512];
        headered.extend(rom());
        let b = Builder::new(&headered, "Game.smc").unwrap();
        let dir = tmp("header");
        let path = dir.join("g.sixt");
        b.write(&path).unwrap();
        let s = Sixt::open(&path).unwrap();
        assert_eq!(s.rom().unwrap(), rom());
        assert_eq!(
            s.manifest().unwrap().rom_sha1,
            crate::rom::RomId::from_bytes(&rom()).unwrap().sha1
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn corruption_is_caught_where_it_happens() {
        let dir = tmp("corrupt");
        let bytes = sample().build().unwrap();
        let path = dir.join("g.sixt");

        // Um byte trocado dentro de um bloco: abre, mas aquele bloco falha.
        let s = {
            std::fs::write(&path, &bytes).unwrap();
            Sixt::open(&path).unwrap()
        };
        let box_png = s.asset("box.png").unwrap().clone();
        let mut bad = bytes.clone();
        bad[box_png.offset as usize] ^= 0xFF;
        std::fs::write(&path, &bad).unwrap();
        let s = Sixt::open(&path).unwrap();
        assert!(matches!(
            s.read(s.asset("box.png").unwrap()),
            Err(SixtError::Corrupt(_))
        ));
        assert_eq!(s.rom().unwrap(), rom(), "os outros blocos seguem bons");

        // Índice mexido: nem abre.
        let mut bad = bytes.clone();
        bad[HEADER_LEN + 6] ^= 0xFF;
        std::fs::write(&path, &bad).unwrap();
        assert!(matches!(Sixt::open(&path), Err(SixtError::Corrupt(_))));

        // Não é .sixt / versão do futuro / truncado.
        std::fs::write(&path, b"PK\x03\x04 um zip").unwrap();
        assert!(matches!(Sixt::open(&path), Err(SixtError::NotSixt)));
        let mut future = bytes.clone();
        future[4] = 9;
        std::fs::write(&path, &future).unwrap();
        assert!(matches!(Sixt::open(&path), Err(SixtError::NewerVersion(9))));
        std::fs::write(&path, &bytes[..bytes.len() - 10]).unwrap();
        assert!(matches!(Sixt::open(&path), Err(SixtError::Malformed(_))));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rebuild_from_an_existing_file_keeps_everything() {
        let dir = tmp("rebuild");
        let path = dir.join("g.sixt");
        sample().write(&path).unwrap();
        let mut b = Builder::from_sixt(&Sixt::open(&path).unwrap()).unwrap();
        b.asset("manual.pdf", b"%PDF".to_vec()).unwrap();
        assert!(b.remove_asset("box.png"));
        b.write(&path).unwrap();
        let s = Sixt::open(&path).unwrap();
        assert_eq!(s.rom().unwrap(), rom());
        assert_eq!(
            s.read(s.find(Kind::Cover).unwrap()).unwrap(),
            b"\x89PNG fake cart"
        );
        assert_eq!(s.read(s.asset("manual.pdf").unwrap()).unwrap(), b"%PDF");
        assert!(s.asset("box.png").is_none());
        assert_eq!(s.assets_under("manual/").len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn asset_names_cannot_escape() {
        let mut b = Builder::new(&rom(), "g.sfc").unwrap();
        for bad in ["", "/etc/x", "../x", "a/../../x", "a\\b", "a//b", "./a"] {
            assert!(b.asset(bad, vec![]).is_err(), "{bad:?}");
        }
        assert!(b.asset("manual/001.jpg", vec![]).is_ok());
        // Trocar um asset não duplica.
        b.asset("manual/001.jpg", vec![1]).unwrap();
        assert_eq!(b.assets.len(), 1);
    }

    #[test]
    fn oversized_block_is_refused_before_inflating() {
        // 2 MB de zeros viram poucos bytes em zstd, mas passam do teto de
        // 1 MB do bloco de config: a leitura recusa sem descomprimir.
        let dir = tmp("bomb");
        let path = dir.join("bomb.sixt");
        let mut b = Builder::new(&rom(), "g.sfc").unwrap();
        b.config(vec![0u8; 2 * 1024 * 1024]);
        b.write(&path).unwrap();
        let s = Sixt::open(&path).unwrap();
        assert!(matches!(
            s.read(s.find(Kind::Config).unwrap()),
            Err(SixtError::Malformed(_))
        ));
        // O resto do arquivo continua legível.
        assert_eq!(s.rom().unwrap(), rom());
    }
}
