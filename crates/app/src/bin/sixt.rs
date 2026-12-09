//! `sixt` — monta, lista, confere, extrai e edita arquivos `.sixt`.
//!
//! ```text
//! sixt pack <rom> [-o saída.sixt] [opções de conteúdo] [--title T] [--region R] [--year A]
//! sixt add <arquivo.sixt> [opções de conteúdo] [--rm nome]...
//! sixt list <arquivo.sixt>
//! sixt verify <arquivo.sixt>...
//! sixt extract <arquivo.sixt> [pasta]
//! sixt infos <arquivo.sixt>...
//!
//! opções de conteúdo:
//!   --cover arte          arte do cartucho (JPEG vira PNG)
//!   --add nome=arquivo    um asset (box.png=capa.png, manual.pdf=m.pdf)
//!   --add-dir pref=pasta  todos os arquivos da pasta, como pref/<arquivo>
//!   --config preset.json  preset do emulador
//! ```
//!
//! A `<rom>` pode ser `.sfc`, `.smc` ou `.zip`. `infos` preenche região e ano
//! no manifest e grava `infos.json` (editora, notas, HowLongToBeat) a partir
//! da tabela embutida do app, procurada pelo crc32 da ROM.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use sixteen_domain::sixt::{Builder, Compression, Kind, Sixt};

const USO: &str = "\
uso:
  sixt pack <rom> [-o saída.sixt] [--cover arte] [--add nome=arquivo]... [--add-dir pref=pasta]...
            [--config preset.json] [--title T] [--region R] [--year A]
  sixt add <arquivo.sixt> [--cover arte] [--add nome=arquivo]... [--add-dir pref=pasta]...
           [--config preset.json] [--rm nome]...
  sixt list <arquivo.sixt>
  sixt verify <arquivo.sixt>...
  sixt extract <arquivo.sixt> [pasta]
  sixt infos <arquivo.sixt>...";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => print!("{out}"),
        Err(e) => {
            eprintln!("sixt: {e:#}");
            std::process::exit(1);
        }
    }
}

/// Os argumentos já separados: posicionais e `--opção valor` (repetíveis).
struct Args {
    pos: Vec<String>,
    opts: Vec<(String, String)>,
}

impl Args {
    fn parse(args: &[String]) -> Result<Self> {
        let mut pos = Vec::new();
        let mut opts = Vec::new();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a.starts_with('-') && a.len() > 1 {
                let Some(v) = it.next() else {
                    bail!("{a} precisa de um valor\n{USO}");
                };
                opts.push((a.clone(), v.clone()));
            } else {
                pos.push(a.clone());
            }
        }
        Ok(Args { pos, opts })
    }

    fn one(&self, key: &str) -> Option<&str> {
        self.opts
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.opts
            .iter()
            .filter(move |(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn only(&self, allowed: &[&str]) -> Result<()> {
        if let Some((k, _)) = self
            .opts
            .iter()
            .find(|(k, _)| !allowed.contains(&k.as_str()))
        {
            bail!("opção desconhecida {k}\n{USO}");
        }
        Ok(())
    }
}

fn run(args: &[String]) -> Result<String> {
    let Some((cmd, rest)) = args.split_first() else {
        bail!("{USO}");
    };
    let a = Args::parse(rest)?;
    match cmd.as_str() {
        "pack" => pack(&a),
        "add" => add(&a),
        "list" => list(&a),
        "verify" => verify(&a),
        "extract" => extract(&a),
        "infos" => infos(&a),
        "-h" | "--help" | "help" => Ok(format!("{USO}\n")),
        other => bail!("comando desconhecido {other}\n{USO}"),
    }
}

const CONTEUDO: [&str; 4] = ["--cover", "--add", "--add-dir", "--config"];

/// A arte do cartucho como PNG (outro formato é convertido).
fn cover_png(path: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(path).with_context(|| format!("lendo {}", path.display()))?;
    if bytes.starts_with(b"\x89PNG") {
        return Ok(bytes);
    }
    let img = image::load_from_memory(&bytes)
        .with_context(|| format!("{} não é uma imagem que o sixt entenda", path.display()))?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

fn split_pair<'a>(v: &'a str, opt: &str) -> Result<(&'a str, &'a str)> {
    v.split_once('=')
        .filter(|(n, f)| !n.is_empty() && !f.is_empty())
        .with_context(|| format!("{opt} espera nome=caminho, veio {v:?}"))
}

/// Aplica `--cover`, `--add`, `--add-dir` e `--config`.
fn apply_content(b: &mut Builder, a: &Args) -> Result<Vec<String>> {
    let mut feito = Vec::new();
    if let Some(c) = a.one("--cover") {
        b.cover(cover_png(Path::new(c))?);
        feito.push("cover".to_string());
    }
    if let Some(c) = a.one("--config") {
        let bytes = fs::read(c).with_context(|| format!("lendo {c}"))?;
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .with_context(|| format!("{c} não é JSON válido"))?;
        b.config(bytes);
        feito.push("config".to_string());
    }
    for v in a.all("--add") {
        let (nome, arq) = split_pair(v, "--add")?;
        let bytes = fs::read(arq).with_context(|| format!("lendo {arq}"))?;
        b.asset(nome, bytes)?;
        feito.push(nome.to_string());
    }
    for v in a.all("--add-dir") {
        let (pref, dir) = split_pair(v, "--add-dir")?;
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .with_context(|| format!("lendo {dir}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && !p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with('.'))
            })
            .collect();
        files.sort();
        if files.is_empty() {
            bail!("{dir} não tem arquivos");
        }
        for f in &files {
            let nome = format!(
                "{}/{}",
                pref.trim_end_matches('/'),
                f.file_name().unwrap_or_default().to_string_lossy()
            );
            b.asset(&nome, fs::read(f)?)?;
        }
        feito.push(format!("{pref}/ ({} arquivos)", files.len()));
    }
    Ok(feito)
}

fn pack(a: &Args) -> Result<String> {
    a.only(&[&CONTEUDO[..], &["-o", "--title", "--region", "--year"]].concat())?;
    let [rom] = a.pos.as_slice() else {
        bail!("pack espera uma rom\n{USO}");
    };
    let rom_path = Path::new(rom);
    let bytes =
        sixteen_domain::library::load_rom(rom_path).with_context(|| format!("lendo {rom}"))?;
    let stem = rom_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Um zip guarda o nome do jogo, não o da rom de dentro.
    let rom_name = if rom_path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
    {
        format!("{stem}.sfc")
    } else {
        rom_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let mut b = Builder::new(&bytes, &rom_name)?;
    if let Some(t) = a.one("--title") {
        b.manifest_mut().title = t.to_string();
    }
    if let Some(r) = a.one("--region") {
        b.manifest_mut().region = Some(r.to_string());
    }
    if let Some(y) = a.one("--year") {
        b.manifest_mut().year = Some(y.parse().with_context(|| format!("--year {y}"))?);
    }
    apply_content(&mut b, a)?;
    let out = a.one("-o").map(PathBuf::from).unwrap_or_else(|| {
        rom_path.with_file_name(format!("{stem}.{}", sixteen_domain::sixt::EXT))
    });
    b.write(&out)?;
    Ok(format!(
        "{} ({} KB)\n",
        out.display(),
        fs::metadata(&out)?.len() / 1024
    ))
}

fn add(a: &Args) -> Result<String> {
    a.only(&[&CONTEUDO[..], &["--rm"]].concat())?;
    let [file] = a.pos.as_slice() else {
        bail!("add espera um .sixt\n{USO}");
    };
    let s = Sixt::open(file)?;
    let mut b = Builder::from_sixt(&s)?;
    let mut feito = apply_content(&mut b, a)?;
    for nome in a.all("--rm") {
        if !b.remove_asset(nome) {
            bail!("{file} não tem o asset {nome}");
        }
        feito.push(format!("-{nome}"));
    }
    if feito.is_empty() {
        bail!("nada para mudar\n{USO}");
    }
    b.write(Path::new(file))?;
    Ok(format!("{file}: {}\n", feito.join(", ")))
}

fn kind_name(e: &sixteen_domain::sixt::Entry) -> String {
    match e.kind {
        Kind::Manifest => "manifest.json".into(),
        Kind::Rom => "rom".into(),
        Kind::Cover => "cover".into(),
        Kind::Config => "config".into(),
        Kind::Asset => e.name.clone(),
    }
}

fn list(a: &Args) -> Result<String> {
    a.only(&[])?;
    let [file] = a.pos.as_slice() else {
        bail!("list espera um .sixt\n{USO}");
    };
    let s = Sixt::open(file)?;
    let m = s.manifest()?;
    let mut out = format!(
        "{}\n  rom {} ({} KB)  sha1 {}  crc32 {}\n",
        m.title,
        m.rom_name,
        m.rom_size / 1024,
        m.rom_sha1,
        m.rom_crc32
    );
    if let Some(r) = &m.region {
        out += &format!("  região {r}\n");
    }
    if let Some(y) = m.year {
        out += &format!("  ano {y}\n");
    }
    for e in s.entries() {
        out += &format!(
            "  {:<28} {:>8} KB{}\n",
            kind_name(e),
            e.raw_len.div_ceil(1024),
            if e.compression == Compression::Zstd {
                "  zstd"
            } else {
                ""
            }
        );
    }
    Ok(out)
}

fn verify(a: &Args) -> Result<String> {
    a.only(&[])?;
    if a.pos.is_empty() {
        bail!("verify espera um ou mais .sixt\n{USO}");
    }
    let mut out = String::new();
    let mut ruins = 0;
    for file in &a.pos {
        let problemas = match Sixt::open(file) {
            Err(e) => vec![e.to_string()],
            Ok(s) => s
                .entries()
                .iter()
                .filter_map(|e| s.read(e).err().map(|err| err.to_string()))
                .chain(s.manifest().err().map(|e| e.to_string()))
                .collect(),
        };
        if problemas.is_empty() {
            out += &format!("ok    {file}\n");
        } else {
            ruins += 1;
            out += &format!("ERRO  {file}: {}\n", problemas.join("; "));
        }
    }
    if ruins > 0 {
        bail!("{out}{ruins} de {} com problema", a.pos.len());
    }
    Ok(out)
}

fn extract(a: &Args) -> Result<String> {
    a.only(&[])?;
    let (file, dest) = match a.pos.as_slice() {
        [f] => (f, None),
        [f, d] => (f, Some(PathBuf::from(d))),
        _ => bail!("extract espera um .sixt e, opcional, a pasta\n{USO}"),
    };
    let s = Sixt::open(file)?;
    let m = s.manifest()?;
    let dest = dest.unwrap_or_else(|| Path::new(file).with_extension(""));
    fs::create_dir_all(&dest)?;
    // O nome da rom vem de dentro do arquivo: só o nome, nunca um caminho.
    let rom_name = Path::new(&m.rom_name)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty() && n != "manifest.json")
        .unwrap_or_else(|| "rom.sfc".into());
    let mut n = 0;
    for e in s.entries() {
        let name = match e.kind {
            Kind::Manifest => "manifest.json".to_string(),
            Kind::Rom => rom_name.clone(),
            Kind::Cover => "cover.png".to_string(),
            Kind::Config => "config.json".to_string(),
            Kind::Asset => format!("assets/{}", e.name),
        };
        let path = dest.join(&name);
        if let Some(p) = path.parent() {
            fs::create_dir_all(p)?;
        }
        fs::write(&path, s.read(e)?).with_context(|| format!("gravando {}", path.display()))?;
        n += 1;
    }
    Ok(format!("{n} arquivos em {}\n", dest.display()))
}

/// O `infos.json` de um jogo a partir da tabela embutida.
fn infos_json(i: &sixteen_domain::InfosData) -> serde_json::Value {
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

fn infos(a: &Args) -> Result<String> {
    a.only(&[])?;
    if a.pos.is_empty() {
        bail!("infos espera um ou mais .sixt\n{USO}");
    }
    let mut out = String::new();
    let (mut ok, mut sem) = (0, 0);
    for file in &a.pos {
        let s = Sixt::open(file).with_context(|| file.clone())?;
        let mut b = Builder::from_sixt(&s).with_context(|| file.clone())?;
        let crc = b.manifest_mut().rom_crc32.clone();
        let Some(i) = sixteen_domain::infos::lookup(&crc) else {
            sem += 1;
            out += &format!("sem infos  {file} (crc32 {crc})\n");
            continue;
        };
        let m = b.manifest_mut();
        m.region = i.region.clone();
        m.year = i
            .year
            .as_deref()
            .and_then(|y| y.get(..4))
            .and_then(|y| y.parse().ok());
        b.asset("infos.json", serde_json::to_vec_pretty(&infos_json(&i))?)?;
        b.write(Path::new(file))?;
        ok += 1;
    }
    out += &format!("{ok} com infos, {sem} sem infos na tabela\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_s(args: &[&str]) -> Result<String> {
        run(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn pack_list_add_verify_extract() {
        let d = std::env::temp_dir().join(format!("sixt-cli-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("manual")).unwrap();
        let rom: Vec<u8> = (0..0x8000u32).map(|i| (i % 241) as u8).collect();
        fs::write(d.join("Game (USA).sfc"), &rom).unwrap();
        let jpg = {
            let mut c = std::io::Cursor::new(Vec::new());
            image::RgbImage::new(2, 2)
                .write_to(&mut c, image::ImageFormat::Jpeg)
                .unwrap();
            c.into_inner()
        };
        fs::write(d.join("cart.jpg"), &jpg).unwrap();
        fs::write(d.join("manual/001.jpg"), b"p1").unwrap();
        fs::write(d.join("manual/002.jpg"), b"p2").unwrap();
        fs::write(d.join("box.png"), b"caixa").unwrap();
        let p = |n: &str| d.join(n).to_string_lossy().into_owned();
        let sixt = p("Game (USA).sixt");

        run_s(&[
            "pack",
            &p("Game (USA).sfc"),
            "--cover",
            &p("cart.jpg"),
            "--add-dir",
            &format!("manual={}", p("manual")),
            "--year",
            "1993",
        ])
        .unwrap();
        let s = Sixt::open(&sixt).unwrap();
        assert_eq!(s.rom().unwrap(), rom);
        // JPEG virou PNG.
        assert!(s
            .read(s.find(Kind::Cover).unwrap())
            .unwrap()
            .starts_with(b"\x89PNG"));
        assert_eq!(s.manifest().unwrap().year, Some(1993));

        run_s(&[
            "add",
            &sixt,
            "--add",
            &format!("box.png={}", p("box.png")),
            "--rm",
            "manual/002.jpg",
        ])
        .unwrap();
        let listed = run_s(&["list", &sixt]).unwrap();
        assert!(listed.contains("box.png") && listed.contains("manual/001.jpg"));
        assert!(!listed.contains("manual/002.jpg"));
        assert!(run_s(&["verify", &sixt]).unwrap().starts_with("ok"));

        run_s(&["extract", &sixt, &p("out")]).unwrap();
        assert_eq!(fs::read(d.join("out/Game (USA).sfc")).unwrap(), rom);
        assert_eq!(fs::read(d.join("out/assets/box.png")).unwrap(), b"caixa");
        assert!(d.join("out/cover.png").is_file() && d.join("out/manifest.json").is_file());

        // Jogo fora da tabela embutida: não muda nada.
        assert!(run_s(&["infos", &sixt]).unwrap().contains("0 com infos"));
        assert!(Sixt::open(&sixt).unwrap().asset("infos.json").is_none());

        // Erros claros.
        assert!(run_s(&["add", &sixt]).is_err());
        assert!(run_s(&["add", &sixt, "--rm", "nada"]).is_err());
        assert!(run_s(&["pack", &p("Game (USA).sfc"), "--xyz", "1"]).is_err());
        fs::write(p("ruim.sixt"), b"lixo").unwrap();
        assert!(run_s(&["verify", &sixt, &p("ruim.sixt")]).is_err());
        let _ = fs::remove_dir_all(&d);
    }
}
