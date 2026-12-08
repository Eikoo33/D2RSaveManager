//! Table tabulée (`.txt`) du jeu : une ligne d'en-tête, puis une ligne par enregistrement.

use std::collections::HashMap;

/// Table tabulée lue depuis le texte d'un fichier `.txt` du jeu.
pub struct TableTxt {
    colonnes: HashMap<String, usize>,
    lignes: Vec<Vec<String>>,
}

impl TableTxt {
    /// Lit une table : BOM et `\r` retirés, en-tête insensible à la casse, lignes blanches
    /// ignorées.
    pub fn lire(contenu: &str) -> TableTxt {
        let contenu = contenu.strip_prefix('\u{FEFF}').unwrap_or(contenu);
        let mut lignes = contenu.split('\n').map(|ligne| ligne.replace('\r', ""));
        let mut colonnes = HashMap::new();
        let en_tete = lignes.next().unwrap_or_default();
        for (indice, nom) in en_tete.split('\t').enumerate() {
            let nom = trimer(nom).to_lowercase();
            if !nom.is_empty() {
                colonnes.entry(nom).or_insert(indice);
            }
        }
        let lignes = lignes
            .filter(|ligne| !ligne.trim().is_empty())
            .map(|ligne| ligne.split('\t').map(str::to_owned).collect())
            .collect();
        TableTxt { colonnes, lignes }
    }

    /// Nombre d'enregistrements (lignes non blanches après l'en-tête).
    pub fn taille(&self) -> usize {
        self.lignes.len()
    }

    /// Vrai si l'en-tête nomme cette colonne (sans tenir compte de la casse).
    pub fn a_colonne(&self, colonne: &str) -> bool {
        self.colonnes.contains_key(&colonne.to_lowercase())
    }

    /// Cellule trimée ; `""` si la colonne est inconnue, la ligne hors bornes ou la cellule
    /// absente.
    pub fn texte(&self, ligne: usize, colonne: &str) -> &str {
        self.colonnes
            .get(&colonne.to_lowercase())
            .and_then(|&indice| self.lignes.get(ligne)?.get(indice))
            .map_or("", |cellule| trimer(cellule))
    }

    /// Cellule lue comme un entier, 0 si elle est vide ou non numérique.
    pub fn entier(&self, ligne: usize, colonne: &str) -> i32 {
        self.entier_ou(ligne, colonne, 0)
    }

    /// Cellule lue comme un entier, `defaut` si elle est vide ou non numérique.
    pub fn entier_ou(&self, ligne: usize, colonne: &str, defaut: i32) -> i32 {
        self.texte(ligne, colonne).parse().unwrap_or(defaut)
    }

    /// Vrai si la cellule vaut `1` ou `true` (sans tenir compte de la casse).
    pub fn booleen(&self, ligne: usize, colonne: &str) -> bool {
        let valeur = self.texte(ligne, colonne);
        valeur == "1" || valeur.eq_ignore_ascii_case("true")
    }
}

/// Retire les caractères jusqu'à l'espace (U+0020) aux deux bouts, comme `String.trim()` de
/// Java : les contrôles partent, l'espace insécable reste.
fn trimer(texte: &str) -> &str {
    texte.trim_matches(|c| c <= ' ')
}

#[cfg(test)]
mod tests {
    use super::TableTxt;

    /// Même contenu que `testdata/table.txt` côté Java : BOM, fins de ligne CRLF, colonne
    /// sans nom, colonne `Code` en double, ligne vide, ligne courte sans `\r` final.
    const TABLE: &str = "\u{FEFF}Name\tCode\tLevel\t\tSpawnable\tCode\r\n\
                         Ber Rune\tr30\t63\t\t1\tdouble\r\n\
                         \r\n\
                         Shako\tuap \t\t\ttrue\r\n\
                         Court\tx\tabc";

    #[test]
    fn ignore_les_lignes_blanches() {
        let table = TableTxt::lire(TABLE);
        assert_eq!(table.taille(), 3);
        assert_eq!(TableTxt::lire("Nom\n  \t \n\nA\n").taille(), 1);
    }

    #[test]
    fn lit_les_colonnes_sans_tenir_compte_de_la_casse() {
        let table = TableTxt::lire(TABLE);
        assert_eq!(table.texte(0, "name"), "Ber Rune");
        assert_eq!(table.texte(0, "NAME"), "Ber Rune");
        assert!(table.a_colonne("level"));
        assert!(table.a_colonne("LEVEL"));
        assert!(!table.a_colonne("absent"));
        assert!(!table.a_colonne(""));
    }

    #[test]
    fn retire_le_bom_et_les_retours_chariot() {
        let table = TableTxt::lire(TABLE);
        assert!(table.a_colonne("name"));
        assert_eq!(table.texte(0, "code"), "r30");
        // la dernière cellule d'une ligne CRLF ne garde pas le \r
        assert_eq!(table.texte(1, "spawnable"), "true");
    }

    #[test]
    fn trime_les_noms_de_colonnes() {
        let table = TableTxt::lire(" Nom \tValeur\nA\t1\n");
        assert_eq!(table.texte(0, "nom"), "A");
    }

    #[test]
    fn trime_comme_java_les_caracteres_jusqu_a_l_espace() {
        // String.trim() de Java retire les caractères <= U+0020 (contrôles compris), mais pas
        // l'espace insécable U+00A0 ni U+0085, que str::trim() retirerait.
        let table = TableTxt::lire("\u{1}Nom\u{1F}\tAutre\n\u{A0}A\u{85}\t\u{1}x\u{B}\n");
        assert_eq!(table.texte(0, "nom"), "\u{A0}A\u{85}");
        assert_eq!(table.texte(0, "autre"), "x");
        let table = TableTxt::lire("\u{A0}Nom\nA\n");
        assert!(!table.a_colonne("nom"));
        assert!(table.a_colonne("\u{A0}nom"));
    }

    #[test]
    fn garde_la_premiere_des_colonnes_en_double_et_trime_les_valeurs() {
        let table = TableTxt::lire(TABLE);
        assert_eq!(table.texte(0, "code"), "r30");
        assert_eq!(table.texte(1, "code"), "uap");
    }

    #[test]
    fn rend_une_chaine_vide_pour_une_cellule_introuvable() {
        let table = TableTxt::lire(TABLE);
        // cellule absente de la ligne courte, ligne hors bornes, colonne inconnue
        assert_eq!(table.texte(2, "spawnable"), "");
        assert_eq!(table.texte(3, "name"), "");
        assert_eq!(table.texte(99, "name"), "");
        assert_eq!(table.texte(0, "absent"), "");
    }

    #[test]
    fn lit_un_entier_avec_zero_par_defaut() {
        let table = TableTxt::lire(TABLE);
        assert_eq!(table.entier(0, "level"), 63);
        assert_eq!(table.entier(1, "level"), 0);
        assert_eq!(table.entier(2, "level"), 0);
    }

    #[test]
    fn lit_un_entier_avec_un_defaut_choisi() {
        let table = TableTxt::lire("A\tB\tC\tD\n12\t-3\t1.5\t99999999999\n");
        assert_eq!(table.entier_ou(0, "a", 5), 12);
        assert_eq!(table.entier_ou(0, "b", 5), -3);
        assert_eq!(TableTxt::lire("A\n+5\n").entier_ou(0, "a", 0), 5);
        // non numérique, hors des entiers 32 bits, vide, introuvable
        assert_eq!(table.entier_ou(0, "c", 5), 5);
        assert_eq!(table.entier_ou(0, "d", 5), 5);
        let table = TableTxt::lire(TABLE);
        assert_eq!(table.entier_ou(1, "level", -1), -1);
        assert_eq!(table.entier_ou(2, "level", 7), 7);
        assert_eq!(table.entier_ou(0, "absent", 7), 7);
    }

    #[test]
    fn lit_un_booleen() {
        let table = TableTxt::lire(TABLE);
        assert!(table.booleen(0, "Spawnable"));
        assert!(table.booleen(1, "spawnable"));
        assert!(!table.booleen(2, "spawnable"));
        let table = TableTxt::lire("A\tB\tC\tD\nTRUE\t0\toui\t\n");
        assert!(table.booleen(0, "a"));
        assert!(!table.booleen(0, "b"));
        assert!(!table.booleen(0, "c"));
        assert!(!table.booleen(0, "d"));
    }
}
