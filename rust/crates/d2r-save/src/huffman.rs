//! Décodage Huffman des codes d'objets (sauvegardes D2R, version supérieure à 96).

use crate::erreur::ErreurLecture;
use crate::lecteur_bits::LecteurBits;

/// Longueur du plus long code.
const LONGUEUR_MAX: u32 = 9;

/// Table du jeu : symbole, code (bit de poids fort d'abord), longueur.
const CODES: [(char, u32, u32); 37] = [
    ('0', 0b11111011, 8),
    (' ', 0b10, 2),
    ('1', 0b1111100, 7),
    ('2', 0b001100, 6),
    ('3', 0b1101101, 7),
    ('4', 0b11111010, 8),
    ('5', 0b00010110, 8),
    ('6', 0b1101111, 7),
    ('7', 0b01111, 5),
    ('8', 0b000100, 6),
    ('9', 0b01110, 5),
    ('a', 0b11110, 5),
    ('b', 0b0101, 4),
    ('c', 0b01000, 5),
    ('d', 0b110001, 6),
    ('e', 0b110000, 6),
    ('f', 0b010011, 6),
    ('g', 0b11010, 5),
    ('h', 0b00011, 5),
    ('i', 0b1111110, 7),
    ('j', 0b000101110, 9),
    ('k', 0b010010, 6),
    ('l', 0b11101, 5),
    ('m', 0b01101, 5),
    ('n', 0b001101, 6),
    ('o', 0b1111111, 7),
    ('p', 0b11001, 5),
    ('q', 0b11011001, 8),
    ('r', 0b11100, 5),
    ('s', 0b0010, 4),
    ('t', 0b01100, 5),
    ('u', 0b00001, 5),
    ('v', 0b1101110, 7),
    ('w', 0b00000, 5),
    ('x', 0b00111, 5),
    ('y', 0b0001010, 7),
    ('z', 0b11011000, 8),
];

/// Table de décodage, indexée par les 9 prochains bits du flux (le premier lu en bit de
/// poids faible) : symbole et longueur du code qui les commence, longueur 0 si aucun.
struct TableDecodage {
    symboles: [char; 1 << LONGUEUR_MAX],
    longueurs: [u32; 1 << LONGUEUR_MAX],
}

const TABLE: TableDecodage = construire_table();

/// Remplit, pour chaque code, toutes les cases dont les premiers bits du flux sont ce code.
const fn construire_table() -> TableDecodage {
    let mut table = TableDecodage {
        symboles: ['\0'; 1 << LONGUEUR_MAX],
        longueurs: [0; 1 << LONGUEUR_MAX],
    };
    let mut i = 0;
    while i < CODES.len() {
        let (symbole, code, longueur) = CODES[i];
        // le flux livre le bit de poids fort du code en premier : il arrive en poids faible
        let flux = code.reverse_bits() >> (32 - longueur);
        let mut suite = 0;
        while suite < 1 << (LONGUEUR_MAX - longueur) {
            // `+` plutôt que `|` : les bits ne se recouvrent pas, et `^` serait un mutant
            // équivalent
            let indice = (flux + (suite << longueur)) as usize;
            table.symboles[indice] = symbole;
            table.longueurs[indice] = longueur;
            suite += 1;
        }
        i += 1;
    }
    table
}

/// Lit un code d'objet : 4 symboles Huffman. La chaîne est rendue brute, espaces compris
/// (`"r30 "`) ; les retirer est le travail de l'appelant.
pub fn lire_code_objet(lecteur: &mut LecteurBits<'_>) -> Result<String, ErreurLecture> {
    let mut code = String::with_capacity(4);
    for _ in 0..4 {
        let disponibles = lecteur.bits_restants().min(u64::from(LONGUEUR_MAX)) as u32;
        // ne peut pas échouer : au plus 9 bits, et pas plus que les bits restants
        let motif = lecteur
            .apercu_bits(disponibles)
            .expect("aperçu limité aux bits restants") as usize;
        let longueur = TABLE.longueurs[motif];
        if longueur == 0 || longueur > disponibles {
            return Err(ErreurLecture::CodeHuffmanInvalide);
        }
        lecteur.sauter_bits(u64::from(longueur));
        code.push(TABLE.symboles[motif]);
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::{TABLE, construire_table, lire_code_objet};
    use crate::ecrivain_bits::{CODES_HUFFMAN, EcrivainBits};
    use crate::erreur::ErreurLecture;
    use crate::lecteur_bits::LecteurBits;

    #[test]
    fn la_table_calculee_a_l_execution_est_celle_de_la_compilation() {
        // `TABLE` est évaluée par le compilateur, que la mesure de couverture ne voit pas :
        // ce test exécute aussi `construire_table` au moment des tests.
        let table = construire_table();
        assert_eq!(table.symboles, TABLE.symboles);
        assert_eq!(table.longueurs, TABLE.longueurs);
    }

    #[test]
    fn lit_deux_codes_d_objets_a_la_suite_espaces_compris() {
        let donnees = EcrivainBits::default().ecrire_code("r30 uap ").octets;
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lire_code_objet(&mut lecteur), Ok("r30 ".to_owned()));
        assert_eq!(lire_code_objet(&mut lecteur), Ok("uap ".to_owned()));
        // 5 + 7 + 8 + 2 puis 5 + 5 + 5 + 2 bits
        assert_eq!(lecteur.position_bits(), 39);
    }

    #[test]
    fn lit_chacun_des_37_symboles() {
        for (symbole, _, longueur) in CODES_HUFFMAN {
            let texte = symbole.to_string().repeat(4);
            let donnees = EcrivainBits::default().ecrire_code(&texte).octets;
            let mut lecteur = LecteurBits::nouveau(&donnees);
            assert_eq!(
                lire_code_objet(&mut lecteur),
                Ok(texte),
                "symbole {symbole:?}"
            );
            assert_eq!(lecteur.position_bits(), u64::from(4 * longueur));
        }
    }

    #[test]
    fn un_seul_motif_de_9_bits_ne_commence_aucun_code() {
        // la table couvre 511 des 512 motifs de 9 bits ; les zéros qui suivent le motif se
        // lisent « w » et ne peuvent pas former le motif refusé, qui finit par un 1
        let refuses: Vec<u32> = (0..512)
            .filter(|&motif| {
                let donnees = EcrivainBits::default()
                    .ecrire_poids_fort_d_abord(motif, 9)
                    .ecrire(0, 36)
                    .octets;
                lire_code_objet(&mut LecteurBits::nouveau(&donnees)).is_err()
            })
            .collect();
        assert_eq!(refuses, vec![0b000101111]);
    }

    #[test]
    fn refuse_le_motif_sans_symbole() {
        let donnees = EcrivainBits::default()
            .ecrire_poids_fort_d_abord(0b000101111, 9)
            .ecrire_code("r30")
            .octets;
        assert_eq!(
            lire_code_objet(&mut LecteurBits::nouveau(&donnees)),
            Err(ErreurLecture::CodeHuffmanInvalide)
        );
    }

    #[test]
    fn refuse_un_code_qui_depasse_la_fin_des_donnees() {
        // « r3 » occupe 12 bits : les 4 bits de bourrage (0000) commencent le code de « w »,
        // qui en demande 5
        let donnees = EcrivainBits::default().ecrire_code("r3").octets;
        assert_eq!(
            lire_code_objet(&mut LecteurBits::nouveau(&donnees)),
            Err(ErreurLecture::CodeHuffmanInvalide)
        );
        assert_eq!(
            lire_code_objet(&mut LecteurBits::nouveau(&[])),
            Err(ErreurLecture::CodeHuffmanInvalide)
        );
    }
}
