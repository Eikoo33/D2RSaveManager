//! Tâches de développement : barrières de qualité (cargo xtask verify).

use std::path::Path;
use std::process::ExitCode;

use xtask::commande::CommandeSysteme;
use xtask::principal::principal;

// Le code est rendu par `main` (et non par `std::process::exit`) pour que la couverture du
// binaire, lancé par le test d'intégration, soit enregistrée à sa sortie.
fn main() -> ExitCode {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    ExitCode::from(principal(
        &std::env::args().skip(1).collect::<Vec<_>>(),
        racine,
        &mut CommandeSysteme::new(racine),
        &mut std::io::stdout(),
    ))
}
