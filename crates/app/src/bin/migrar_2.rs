//! Migra a biblioteca para a 2.0 — um `.sixt` por jogo em `roms/`. Sem
//! argumentos só mostra o que faria; com `--aplicar`, faz. Nada é apagado
//! (veja `sixteen_app::migrar`).
//!
//!   cargo run --bin migrar-2              # mostra o plano
//!   cargo run --bin migrar-2 -- --aplicar # migra

use sixteen_app::migrar::{migrar_jogo, planejar, Pastas};

fn main() -> anyhow::Result<()> {
    let aplicar = std::env::args().any(|a| a == "--aplicar");
    let p = Pastas::do_app();
    let plano = planejar(&p)?;
    if plano.is_empty() {
        println!("nada a migrar em {}", p.roms.display());
        return Ok(());
    }
    for j in &plano {
        println!("{}", j.resumo());
    }
    let sem_cartucho = plano.iter().filter(|j| j.cartucho.is_none()).count();
    println!(
        "\n{} jogo(s) viram .sixt em {}; {sem_cartucho} sem arte de cartucho.",
        plano.len(),
        p.roms.display()
    );
    if !aplicar {
        println!(
            "Nada mudou. Rode com --aplicar para migrar (roms soltas vão para {}).",
            p.backup.display()
        );
        return Ok(());
    }
    let mut falhas = 0;
    for j in &plano {
        if let Err(e) = migrar_jogo(&p, j) {
            falhas += 1;
            eprintln!("FALHOU {}: {e:#}", j.nome);
        }
    }
    println!(
        "migrados: {}, falhas: {falhas}. Roms soltas em {}.",
        plano.len() - falhas,
        p.backup.join("roms").display()
    );
    Ok(())
}
