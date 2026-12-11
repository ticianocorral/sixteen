//! `chave-update` — a chave que assina os releases do auto-update.
//!
//! ```text
//! chave-update gerar <arquivo-da-seed>      cria a chave; a pública vai
//!                                           para crates/app/src/update_pubkey.txt
//! chave-update assinar <seed> <SHA256SUMS>  grava <SHA256SUMS>.sig
//! chave-update verificar <SHA256SUMS> [sig] confere com a chave embutida
//! ```
//!
//! A seed (chave privada) é gravada com permissão 0600 e NUNCA dentro do
//! repositório. Ela vai para o secret `UPDATE_SIGNING_KEY` do GitHub e para
//! um backup seu: perdida, nenhum app já instalado aceita update de outra
//! chave.
//!
//! Ferramenta de desenvolvimento: não entra em nenhum pacote.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sixteen_app::update_sig;

fn pubkey_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/update_pubkey.txt")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let res = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["gerar", seed] => gerar(Path::new(seed)),
        ["assinar", seed, sums] => assinar(Path::new(seed), Path::new(sums)),
        ["verificar", sums] => verificar(Path::new(sums), &sig_path(Path::new(sums))),
        ["verificar", sums, sig] => verificar(Path::new(sums), Path::new(sig)),
        _ => Err(
            "uso: chave-update gerar <seed> | assinar <seed> <SHA256SUMS> | \
                  verificar <SHA256SUMS> [sig]"
                .into(),
        ),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("chave-update: {e}");
            ExitCode::FAILURE
        }
    }
}

fn sig_path(sums: &Path) -> PathBuf {
    let mut n = sums.as_os_str().to_os_string();
    n.push(".sig");
    PathBuf::from(n)
}

fn gerar(seed_path: &Path) -> Result<(), String> {
    // Fora do repositório: uma seed commitada por engano é uma chave vazada.
    let parent = seed_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent
        .canonicalize()
        .map_err(|e| format!("{}: {e}", parent.display()))?;
    let root = repo_root().canonicalize().unwrap_or_default();
    if !root.as_os_str().is_empty() && parent.starts_with(&root) {
        return Err(format!(
            "a seed não pode ficar dentro do repositório ({}) — escolha outro lugar",
            root.display()
        ));
    }
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed).map_err(|e| format!("aleatoriedade: {e}"))?;
    write_secret(seed_path, &format!("{}\n", hex::encode(seed)))?;
    let key = update_sig::parse_seed(&hex::encode(seed)).ok_or("seed inválida")?;
    let public = hex::encode(key.verifying_key().to_bytes());
    std::fs::write(
        pubkey_file(),
        format!(
            "# Chave pública ed25519 dos releases (32 bytes em hex), escrita por\n\
             # `cargo run -p sixteen-app --bin chave-update -- gerar <arquivo-da-seed>`.\n\
             # Sem chave aqui o app não oferece nenhum update automático.\n\
             {public}\n"
        ),
    )
    .map_err(|e| format!("{}: {e}", pubkey_file().display()))?;
    println!("seed (privada) gravada em {} (0600)", seed_path.display());
    println!("chave pública: {public}");
    println!("escrita em {}", pubkey_file().display());
    println!();
    println!("Próximos passos:");
    println!(
        "  1. gh secret set UPDATE_SIGNING_KEY < {}",
        seed_path.display()
    );
    println!("  2. guarde uma cópia da seed fora deste computador");
    println!("  3. commite o update_pubkey.txt");
    Ok(())
}

/// Cria `path` (sem sobrescrever) já com permissão 0600.
fn write_secret(path: &Path, text: &str) -> Result<(), String> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(path)
        .map_err(|e| format!("{}: {e} (não sobrescrevo uma seed)", path.display()))?;
    f.write_all(text.as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn assinar(seed_path: &Path, sums: &Path) -> Result<(), String> {
    let seed =
        std::fs::read_to_string(seed_path).map_err(|e| format!("{}: {e}", seed_path.display()))?;
    let key = update_sig::parse_seed(&seed).ok_or("seed inválida (32 bytes em hex)")?;
    let msg = std::fs::read(sums).map_err(|e| format!("{}: {e}", sums.display()))?;
    let out = sig_path(sums);
    std::fs::write(&out, format!("{}\n", update_sig::sign_hex(&key, &msg)))
        .map_err(|e| format!("{}: {e}", out.display()))?;
    println!("assinatura em {}", out.display());
    Ok(())
}

fn verificar(sums: &Path, sig: &Path) -> Result<(), String> {
    let key = update_sig::embedded_key()
        .ok_or("nenhuma chave pública em update_pubkey.txt (rode `gerar` e recompile)")?;
    let msg = std::fs::read(sums).map_err(|e| format!("{}: {e}", sums.display()))?;
    let sig = std::fs::read_to_string(sig).map_err(|e| format!("{}: {e}", sig.display()))?;
    if update_sig::verify(&key, &msg, &sig) {
        println!("ok: {} assinado pela chave embutida", sums.display());
        Ok(())
    } else {
        Err(format!("{}: assinatura NÃO confere", sums.display()))
    }
}
