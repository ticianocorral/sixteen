//! Arte e manual de dentro de um `.sixt` como caminhos: `Aladdin (USA).sixt/box.png`
//! é o asset `box.png` do contêiner. Assim o resto do app (a estante, o
//! painel, o álbum, o leitor de manual) continua passando `PathBuf` de um
//! lado para o outro, e só quem lê bytes pergunta aqui.
//!
//! O nome virtual [`CART`] é o bloco `cover` (a arte do cartucho); os demais
//! são assets pelo nome.

use std::path::{Path, PathBuf};

use sixteen_domain::library::is_sixt;
use sixteen_domain::sixt::{Kind, Sixt};

/// Nome virtual do bloco `cover` (arte do cartucho).
pub const CART: &str = "cart.png";

/// `(arquivo .sixt, nome dentro dele)` se `path` aponta para dentro de um
/// `.sixt` que existe.
pub fn split(path: &Path) -> Option<(PathBuf, String)> {
    let mut cur = path.parent();
    while let Some(dir) = cur {
        if is_sixt(dir) && dir.is_file() {
            let inner = path.strip_prefix(dir).ok()?;
            let name = inner
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            return Some((dir.to_path_buf(), name));
        }
        cur = dir.parent();
    }
    None
}

/// O caminho virtual de `name` dentro de `sixt`.
pub fn join(sixt: &Path, name: &str) -> PathBuf {
    name.split('/')
        .fold(sixt.to_path_buf(), |p, part| p.join(part))
}

fn entry<'a>(s: &'a Sixt, name: &str) -> Option<&'a sixteen_domain::sixt::Entry> {
    s.asset(name)
        .or_else(|| (name == CART).then(|| s.find(Kind::Cover)).flatten())
}

/// `std::fs::read` que também lê de dentro de um `.sixt`.
pub fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let Some((file, name)) = split(path) else {
        return std::fs::read(path);
    };
    let s = Sixt::open(&file).map_err(std::io::Error::other)?;
    let e = entry(&s, &name).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{} não tem {name}", file.display()),
        )
    })?;
    s.read(e).map_err(std::io::Error::other)
}

/// O primeiro de `names` que existe em `s`, como caminho virtual.
pub fn first(s: &Sixt, names: &[&str]) -> Option<PathBuf> {
    names
        .iter()
        .find(|n| entry(s, n).is_some())
        .map(|n| join(s.path(), n))
}

/// As páginas de `dir_name/` em `s` (caminhos virtuais, em ordem de nome),
/// só as imagens.
pub fn pages(s: &Sixt, dir_name: &str) -> Vec<PathBuf> {
    s.assets_under(&format!("{}/", dir_name.trim_end_matches('/')))
        .into_iter()
        .filter(|e| crate::manual::is_page_name(&e.name))
        .map(|e| join(s.path(), &e.name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_paths_read_blocks_and_fall_back_to_files() {
        let dir = std::env::temp_dir().join(format!("sixt-src-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rom: Vec<u8> = (0..0x8000u32).map(|i| (i % 7) as u8).collect();
        let file = dir.join("Game (USA).sixt");
        let mut b = sixteen_domain::sixt::Builder::new(&rom, "Game (USA).sfc").unwrap();
        b.cover(b"cartucho".to_vec());
        b.asset("box.png", b"caixa".to_vec()).unwrap();
        b.asset("manual/002.jpg", b"p2".to_vec()).unwrap();
        b.asset("manual/001.jpg", b"p1".to_vec()).unwrap();
        b.asset("manual/notas.txt", b"x".to_vec()).unwrap();
        b.write(&file).unwrap();

        assert_eq!(read(&file.join("box.png")).unwrap(), b"caixa");
        assert_eq!(read(&file.join(CART)).unwrap(), b"cartucho");
        assert_eq!(read(&file.join("manual").join("001.jpg")).unwrap(), b"p1");
        assert!(read(&file.join("nada.png")).is_err());
        assert_eq!(
            split(&file.join("manual/001.jpg")),
            Some((file.clone(), "manual/001.jpg".into()))
        );
        // Arquivo comum: lê do disco.
        std::fs::write(dir.join("solto.png"), b"disco").unwrap();
        assert_eq!(read(&dir.join("solto.png")).unwrap(), b"disco");
        assert!(split(&dir.join("solto.png")).is_none());

        let s = Sixt::open(&file).unwrap();
        assert_eq!(
            first(&s, &["box.jpg", "box.png"]),
            Some(file.join("box.png"))
        );
        assert_eq!(
            pages(&s, "manual"),
            [file.join("manual/001.jpg"), file.join("manual/002.jpg")]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
