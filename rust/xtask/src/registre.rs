//! Registres des barrières de qualité : ensembles exacts d'exceptions, une ligne
//! `clé | justification` par exception (format de `doc/developpement/testing.md`).

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Séparateur entre la clé et la justification (son dernier exemple sur la ligne).
pub const SEPARATEUR: &str = " | ";

/// Début du message de [`comparer`] pour un écart constaté absent du registre.
pub const ECART_ABSENT: &str = "écart absent du registre : ";

/// Multi-ensemble des clés d'un registre, dans l'ordre du fichier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registre {
    cles: Vec<String>,
}

impl Registre {
    /// Lit un registre : la clé est ce qui précède le dernier séparateur de la ligne
    /// (elle peut en contenir), la justification ce qui le suit, obligatoire et jamais `DETTE`.
    pub fn lire(texte: &str) -> Result<Registre, String> {
        let mut cles = Vec::new();
        for (index, ligne) in texte.lines().enumerate() {
            let numero = index + 1;
            let contenu = ligne.trim();
            if contenu.is_empty() || contenu.starts_with('#') {
                continue;
            }
            let Some((cle, justification)) = ligne
                .rsplit_once(SEPARATEUR)
                .map(|(cle, justification)| (cle.trim(), justification.trim()))
                .filter(|(_, justification)| !justification.is_empty())
            else {
                return Err(format!(
                    "ligne {numero} : justification absente (format « clé | justification »)"
                ));
            };
            if justification.starts_with("DETTE") {
                return Err(format!(
                    "ligne {numero} : une justification DETTE n'est plus admise"
                ));
            }
            cles.push(cle.to_string());
        }
        Ok(Registre { cles })
    }

    /// Clés inscrites, une par ligne, dans l'ordre du fichier.
    pub fn cles(&self) -> &[String] {
        &self.cles
    }
}

/// Compare les écarts constatés au registre : messages triés, vide si conforme.
pub fn comparer(ecarts_constates: &[String], registre: &Registre) -> Vec<String> {
    let mut restants: BTreeMap<&str, isize> = BTreeMap::new();
    for cle in ecarts_constates {
        *restants.entry(cle).or_default() += 1;
    }
    for cle in &registre.cles {
        *restants.entry(cle).or_default() -= 1;
    }
    let mut messages = Vec::new();
    for (cle, solde) in restants {
        let message = match solde.cmp(&0) {
            Ordering::Greater => format!("{ECART_ABSENT}{cle}"),
            Ordering::Less => format!("ligne périmée du registre (à retirer) : {cle}"),
            Ordering::Equal => continue,
        };
        messages.extend(std::iter::repeat_n(message, solde.unsigned_abs()));
    }
    messages.sort();
    messages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chaines(valeurs: &[&str]) -> Vec<String> {
        valeurs.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn les_lignes_vides_et_les_commentaires_sont_ignores() {
        let texte = "# en-tête\n\n   \n  # commentaire indenté\na.rs | justifiée\n";
        let registre = Registre::lire(texte).unwrap();
        assert_eq!(registre.cles(), chaines(&["a.rs"]));
    }

    #[test]
    fn la_cle_et_la_justification_sont_trimees() {
        let texte = "  src/a.rs   |   raison A  \nsrc/b.rs | raison B\n";
        let registre = Registre::lire(texte).unwrap();
        assert_eq!(registre.cles(), chaines(&["src/a.rs", "src/b.rs"]));
    }

    #[test]
    fn une_cle_contenant_le_separateur_est_conservee_entiere() {
        let texte = "src/a.rs: replace | with ^ in f | équivalent car les bits sont disjoints\n";
        let registre = Registre::lire(texte).unwrap();
        assert_eq!(
            registre.cles(),
            chaines(&["src/a.rs: replace | with ^ in f"])
        );
    }

    #[test]
    fn une_ligne_sans_justification_est_refusee_avec_son_numero() {
        let erreur = Registre::lire("# en-tête\nsrc/a.rs\n").unwrap_err();
        assert!(erreur.contains("ligne 2"), "message : {erreur}");
    }

    #[test]
    fn une_justification_vide_est_refusee_avec_son_numero() {
        let erreur = Registre::lire("src/a.rs | ok\nsrc/b.rs |   \n").unwrap_err();
        assert!(erreur.contains("ligne 2"), "message : {erreur}");
    }

    #[test]
    fn une_ligne_sans_separateur_espace_est_refusee() {
        let erreur = Registre::lire("src/a.rs|justification\n").unwrap_err();
        assert!(erreur.contains("ligne 1"), "message : {erreur}");
    }

    #[test]
    fn une_justification_dette_est_refusee_avec_son_numero() {
        let erreur = Registre::lire("a.rs | ok\n\nb.rs | DETTE : plus tard\n").unwrap_err();
        assert!(erreur.contains("ligne 3"), "message : {erreur}");
        assert!(erreur.contains("DETTE"), "message : {erreur}");
    }

    #[test]
    fn un_registre_vide_sans_ecart_est_conforme() {
        let registre = Registre::lire("# rien\n").unwrap();
        assert!(registre.cles().is_empty());
        assert!(comparer(&[], &registre).is_empty());
    }

    #[test]
    fn un_registre_egal_aux_ecarts_est_conforme() {
        let registre = Registre::lire("a | r\nb | r\na | r\n").unwrap();
        assert!(comparer(&chaines(&["b", "a", "a"]), &registre).is_empty());
    }

    #[test]
    fn un_ecart_constate_deux_fois_mais_inscrit_une_fois_est_signale() {
        let registre = Registre::lire("a | r\n").unwrap();
        assert_eq!(
            comparer(&chaines(&["a", "a"]), &registre),
            chaines(&["écart absent du registre : a"])
        );
    }

    #[test]
    fn une_cle_inscrite_deux_fois_mais_constatee_une_fois_est_perimee() {
        let registre = Registre::lire("a | r\na | r\n").unwrap();
        assert_eq!(
            comparer(&chaines(&["a"]), &registre),
            chaines(&["ligne périmée du registre (à retirer) : a"])
        );
    }

    #[test]
    fn les_messages_sont_tries() {
        let registre = Registre::lire("z | r\nb | r\n").unwrap();
        assert_eq!(
            comparer(&chaines(&["y", "c"]), &registre),
            chaines(&[
                "ligne périmée du registre (à retirer) : b",
                "ligne périmée du registre (à retirer) : z",
                "écart absent du registre : c",
                "écart absent du registre : y",
            ])
        );
    }
}
