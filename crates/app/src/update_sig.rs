//! Assinatura do auto-update: o release publica `SHA256SUMS` (o hash de
//! cada pacote) e `SHA256SUMS.sig` (assinatura ed25519 desse arquivo, em
//! hex). O app só oferece um update cujo hash vem de um `SHA256SUMS`
//! assinado pela chave cuja metade pública está embutida aqui
//! (`update_pubkey.txt`).
//!
//! O `digest` que a API do GitHub publica protege o transporte, não a
//! autoria: uma conta, token ou job de release comprometido publicaria um
//! pacote malicioso com o digest certo. A chave privada fica fora do
//! GitHub Actions só como secret de assinatura — e sem ela não há update
//! que o app aceite.
//!
//! Formato da chave privada (gerada por `chave-update gerar`): a seed de
//! 32 bytes em hex, uma linha. A pública: 32 bytes em hex.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// A chave pública dos releases. Vazio = nenhuma chave configurada: o app
/// recusa todo update automático (fail-closed). Linhas com `#` são
/// comentário.
const PUBKEY_FILE: &str = include_str!("update_pubkey.txt");

/// Teto de tamanho do `SHA256SUMS` e da `.sig` baixados.
pub const MAX_SUMS_LEN: u64 = 64 * 1024;

/// A chave pública embutida, se houver uma válida.
pub fn embedded_key() -> Option<VerifyingKey> {
    parse_public_key(PUBKEY_FILE)
}

/// Os 32 bytes em hex de um arquivo de chave (comentários `#` e espaços
/// ignorados).
fn key_bytes(text: &str) -> Option<[u8; 32]> {
    let hex: String = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    hex::decode(hex).ok()?.try_into().ok()
}

pub fn parse_public_key(text: &str) -> Option<VerifyingKey> {
    VerifyingKey::from_bytes(&key_bytes(text)?).ok()
}

pub fn parse_seed(text: &str) -> Option<SigningKey> {
    Some(SigningKey::from_bytes(&key_bytes(text)?))
}

/// Assina `msg`; a assinatura em hex (128 caracteres).
pub fn sign_hex(key: &SigningKey, msg: &[u8]) -> String {
    hex::encode(key.sign(msg).to_bytes())
}

/// `sig_hex` é uma assinatura válida de `msg` por `key`?
pub fn verify(key: &VerifyingKey, msg: &[u8], sig_hex: &str) -> bool {
    let Ok(bytes) = hex::decode(sig_hex.trim()) else {
        return false;
    };
    let Ok(bytes) = <[u8; 64]>::try_from(bytes) else {
        return false;
    };
    // `verify_strict`: recusa assinaturas maleáveis e chaves de ordem baixa.
    key.verify_strict(msg, &Signature::from_bytes(&bytes))
        .is_ok()
}

/// O SHA-256 (hex minúsculo) de `name` num `SHA256SUMS` no formato do
/// `sha256sum` (`<hex>  <nome>`, com `*` opcional antes do nome em modo
/// binário). Nome repetido com hashes diferentes = `None`.
pub fn hash_for(sums: &str, name: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in sums.lines() {
        let Some((hex, file)) = line.split_once(' ') else {
            continue;
        };
        let file = file
            .trim_start_matches(' ')
            .trim_start_matches('*')
            .trim_end();
        if file != name {
            continue;
        }
        if hex.len() != 64 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let hex = hex.to_ascii_lowercase();
        match &found {
            Some(prev) if *prev != hex => return None,
            _ => found = Some(hex),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    #[test]
    fn signature_round_trip_and_tamper() {
        let k = key();
        let msg = b"abc  SixteeN-2.0.0-macos.dmg\n";
        let sig = sign_hex(&k, msg);
        assert_eq!(sig.len(), 128);
        let pubk = k.verifying_key();
        assert!(verify(&pubk, msg, &sig));
        assert!(
            verify(&pubk, msg, &format!("{sig}\n")),
            "quebra de linha final"
        );
        assert!(!verify(&pubk, b"abd  SixteeN-2.0.0-macos.dmg\n", &sig));
        assert!(!verify(&pubk, msg, &sig[..126]));
        assert!(!verify(&pubk, msg, "zz"));
        let other = SigningKey::from_bytes(&[8u8; 32]).verifying_key();
        assert!(!verify(&other, msg, &sig));
    }

    #[test]
    fn key_files_parse() {
        let k = key();
        let pub_hex = hex::encode(k.verifying_key().to_bytes());
        let file = format!("# chave dos releases\n{pub_hex}\n");
        assert_eq!(parse_public_key(&file), Some(k.verifying_key()));
        assert_eq!(parse_public_key(""), None);
        assert_eq!(parse_public_key("# só comentário\n"), None);
        assert_eq!(parse_public_key(&pub_hex[..62]), None);
        let seed = parse_seed(&hex::encode([7u8; 32])).unwrap();
        assert_eq!(seed.verifying_key(), k.verifying_key());
    }

    #[test]
    fn sums_lookup() {
        let a = "a".repeat(64);
        let b = "B".repeat(64);
        let sums =
            format!("{a}  SixteeN-2.0.0-macos.dmg\n{b} *SixteeN-2.0.0-linux-x86_64.AppImage\n");
        assert_eq!(hash_for(&sums, "SixteeN-2.0.0-macos.dmg"), Some(a.clone()));
        assert_eq!(
            hash_for(&sums, "SixteeN-2.0.0-linux-x86_64.AppImage"),
            Some("b".repeat(64))
        );
        assert_eq!(hash_for(&sums, "SixteeN-1.9.0-macos.dmg"), None);
        assert_eq!(
            hash_for("xyz  SixteeN-2.0.0-macos.dmg", "SixteeN-2.0.0-macos.dmg"),
            None
        );
        let dup = format!("{a}  x.dmg\n{}  x.dmg\n", "c".repeat(64));
        assert_eq!(
            hash_for(&dup, "x.dmg"),
            None,
            "nome repetido com hash diferente"
        );
    }

    /// Compatibilidade com o que o CI faz (`openssl pkeyutl -sign -rawin`
    /// com a seed em DER PKCS#8): roda só se houver um openssl 3 com
    /// ed25519 — o do Homebrew no macOS, o do sistema no Linux.
    #[test]
    fn openssl_signature_verifies() {
        let candidates = [
            "/opt/homebrew/opt/openssl/bin/openssl",
            "/usr/local/opt/openssl/bin/openssl",
            "/usr/bin/openssl",
        ];
        let dir = std::env::temp_dir().join(format!("sixteen-sig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let seed = [9u8; 32];
        let mut der = hex::decode("302e020100300506032b657004220420").unwrap();
        der.extend_from_slice(&seed);
        std::fs::write(dir.join("key.der"), &der).unwrap();
        let msg = b"0123  SixteeN-9.9.9-macos.dmg\n";
        std::fs::write(dir.join("SHA256SUMS"), msg).unwrap();
        let mut ran = false;
        for bin in candidates {
            let ok = std::process::Command::new(bin)
                .args(["pkeyutl", "-sign", "-rawin", "-keyform", "DER", "-inkey"])
                .arg(dir.join("key.der"))
                .arg("-in")
                .arg(dir.join("SHA256SUMS"))
                .arg("-out")
                .arg(dir.join("sig"))
                .output()
                .is_ok_and(|o| o.status.success());
            if !ok {
                continue;
            }
            let sig = std::fs::read(dir.join("sig")).unwrap();
            let pubk = SigningKey::from_bytes(&seed).verifying_key();
            assert!(verify(&pubk, msg, &hex::encode(sig)), "{bin}");
            ran = true;
            break;
        }
        let _ = std::fs::remove_dir_all(&dir);
        if !ran {
            eprintln!("openssl com ed25519 não encontrado — compatibilidade não testada");
        }
    }
}
