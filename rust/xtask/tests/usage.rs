//! Lancement du binaire `xtask` : sans argument, il affiche l'usage et sort avec le code 2.

use std::process::Command;

#[test]
fn sans_argument_le_binaire_affiche_l_usage_et_sort_avec_le_code_2() {
    let sortie = Command::new(env!("CARGO_BIN_EXE_xtask")).output().unwrap();
    assert_eq!(sortie.status.code(), Some(2));
    let texte = String::from_utf8(sortie.stdout).unwrap();
    assert!(texte.contains("usage"), "texte : {texte}");
}
