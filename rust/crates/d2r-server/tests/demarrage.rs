//! Démarrage de l'exécutable `d2r-server`.

use std::process::Command;

#[test]
fn le_serveur_se_termine_avec_succes() {
    let statut = Command::new(env!("CARGO_BIN_EXE_d2r-server"))
        .status()
        .expect("lancement de d2r-server");
    assert!(statut.success(), "statut de sortie : {statut}");
}
