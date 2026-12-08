//! Objets des sauvegardes : modèle brut (tel que décodé) et lecture d'un objet.

use crate::erreur::ErreurLecture;
use crate::huffman::lire_code_objet;
use crate::lecteur_bits::LecteurBits;
use crate::tables_codage::TablesCodage;

/// Objet compact : code, position et quelques champs seulement.
pub const DRAPEAU_COMPACT: u32 = 0x0020_0000;
/// Oreille d'un personnage.
pub const DRAPEAU_OREILLE: u32 = 0x0001_0000;
/// Qualité basse (objet acheté au joueur) : retiré des drapeaux gardés.
pub const DRAPEAU_QUALITE_BASSE: u32 = 0x0200_0000;
/// Drapeau sans usage connu, retiré des drapeaux gardés (comme le fait le Java).
pub const DRAPEAU_0X80000: u32 = 0x0008_0000;
/// Qualité normale.
pub const QUALITE_NORMALE: i32 = 2;

/// Drapeaux lus mais pas gardés. `+` plutôt que `|` : les bits ne se recouvrent pas, et `^`
/// serait un mutant équivalent.
const DRAPEAUX_RETIRES: u32 = DRAPEAU_QUALITE_BASSE + DRAPEAU_0X80000;
/// Statistique de la difficulté d'un objet de quête.
const STAT_DIFFICULTE_QUETE: u32 = 356;
/// Objets dont la taille de pile est enregistrée, dans les versions 100 et 101.
const EMPILABLES_V100: [&str; 81] = [
    "rvs", "rvl", "gcv", "gfv", "gsv", "gzv", "gpv", "gcy", "gfy", "gsy", "gly", "gpy", "gcb",
    "gfb", "gsb", "glb", "gpb", "gcg", "gfg", "gsg", "glg", "gpg", "gcr", "gfr", "gsr", "glr",
    "gpr", "gcw", "gfw", "gsw", "glw", "gpw", "skc", "skf", "sku", "skl", "skz", "r01", "r02",
    "r03", "r04", "r05", "r06", "r07", "r08", "r09", "r10", "r11", "r12", "r13", "r14", "r15",
    "r16", "r17", "r18", "r19", "r20", "r21", "r22", "r23", "r24", "r25", "r26", "r27", "r28",
    "r29", "r30", "r31", "r32", "r33", "pk1", "pk2", "pk3", "dhn", "bey", "mbr", "toa", "tes",
    "ceh", "bet", "fed",
];

/// Statistique d'un objet : identifiant, couche (paramètre) et valeur.
#[derive(Clone, Debug, PartialEq)]
pub struct StatObjet {
    /// Identifiant (ligne de `itemstatcost.txt`).
    pub id: i32,
    /// Couche : paramètre de la statistique (compétence, classe…).
    pub couche: i32,
    /// Valeur, `Save Add` déjà retranché.
    pub valeur: i32,
}

/// Objet brut, tel que décodé depuis une sauvegarde (port de `ParsedItem`).
#[derive(Clone, Debug, PartialEq)]
pub struct Objet {
    /// Drapeaux, sans la qualité basse ni 0x80000.
    pub drapeaux: u32,
    /// Code de l'objet, sans espaces.
    pub code: String,
    /// Mode : 0 rangé, 1 équipé, 3 au sol…
    pub mode: i32,
    /// Emplacement porté (objet équipé).
    pub emplacement: i32,
    /// Colonne (ou abscisse au sol).
    pub x: i32,
    /// Ligne (ou ordonnée au sol).
    pub y: i32,
    /// Page de rangement : 0 inventaire, 3 cube, 4 coffre, -1 aucune.
    pub page: i32,
    /// Objet compact.
    pub compact: bool,
    /// Qualité (1 inférieure à 9 tempérée).
    pub qualite: i32,
    /// Niveau de l'objet.
    pub niveau: i32,
    /// Ligne de la table de la qualité (set, unique, inférieure, supérieure), -1 sinon.
    pub indice_fichier: i32,
    /// Préfixe magique.
    pub prefixe_magique: i32,
    /// Suffixe magique.
    pub suffixe_magique: i32,
    /// Premier mot du nom rare.
    pub nom_rare_1: i32,
    /// Second mot du nom rare.
    pub nom_rare_2: i32,
    /// Préfixes rares.
    pub prefixes_rares: [i32; 3],
    /// Suffixes rares.
    pub suffixes_rares: [i32; 3],
    /// Identifiant du mot runique, -1 sinon.
    pub id_mot_runique: i32,
    /// Nom personnalisé.
    pub nom_personnalise: Option<String>,
    /// Nom du personnage d'une oreille.
    pub nom_oreille: Option<String>,
    /// Niveau du personnage d'une oreille.
    pub niveau_oreille: i32,
    /// Défense d'une armure.
    pub defense: Option<i32>,
    /// Durabilité maximale.
    pub durabilite_max: Option<i32>,
    /// Durabilité actuelle.
    pub durabilite: Option<i32>,
    /// Quantité (objets empilables).
    pub quantite: Option<i32>,
    /// Taille de pile avancée (versions 100 et suivantes).
    pub taille_pile: Option<i32>,
    /// Nombre de chasses.
    pub chasses_totales: i32,
    /// Nombre de chasses remplies (objets sertis qui suivent).
    pub chasses_remplies: i32,
    /// Difficulté d'un objet de quête, -1 sinon.
    pub difficulte_quete: i32,
    /// Variante d'image (charmes, anneaux, amulettes, joyaux…), de 0 à 7, -1 sinon.
    pub variante_image: i32,
    /// Statistiques propres.
    pub stats: Vec<StatObjet>,
    /// Listes de bonus d'un objet de set.
    pub stats_bonus_set: Vec<Vec<StatObjet>>,
    /// Statistiques du mot runique.
    pub stats_mot_runique: Vec<StatObjet>,
    /// Objets sertis.
    pub sertis: Vec<Objet>,
}

impl Objet {
    /// Objet vide portant ces drapeaux, avec les valeurs par défaut du Java.
    fn nouveau(drapeaux: u32) -> Objet {
        Objet {
            drapeaux,
            code: String::new(),
            mode: 0,
            emplacement: 0,
            x: 0,
            y: 0,
            page: -1,
            compact: drapeaux & DRAPEAU_COMPACT != 0,
            qualite: QUALITE_NORMALE,
            niveau: 1,
            indice_fichier: -1,
            prefixe_magique: 0,
            suffixe_magique: 0,
            nom_rare_1: 0,
            nom_rare_2: 0,
            prefixes_rares: [0; 3],
            suffixes_rares: [0; 3],
            id_mot_runique: -1,
            nom_personnalise: None,
            nom_oreille: None,
            niveau_oreille: 0,
            defense: None,
            durabilite_max: None,
            durabilite: None,
            quantite: None,
            taille_pile: None,
            chasses_totales: 0,
            chasses_remplies: 0,
            difficulte_quete: -1,
            variante_image: -1,
            stats: Vec::new(),
            stats_bonus_set: Vec::new(),
            stats_mot_runique: Vec::new(),
            sertis: Vec::new(),
        }
    }
}

/// Lit un objet d'une sauvegarde de version 97 à 105, puis s'aligne sur l'octet suivant.
/// Une erreur après les drapeaux est enveloppée dans [`ErreurLecture::ObjetIllisible`].
pub fn lire_objet(
    lecteur: &mut LecteurBits<'_>,
    version: u32,
    tables: &TablesCodage,
) -> Result<Objet, ErreurLecture> {
    let mut objet = Objet::nouveau(lecteur.lire_u32()? & !DRAPEAUX_RETIRES);
    if !objet.compact {
        return Err(ErreurLecture::ObjetCompletNonLu);
    }
    if let Err(cause) = lire_compact(lecteur, &mut objet, version, tables) {
        return Err(ErreurLecture::ObjetIllisible {
            code: objet.code,
            bit: lecteur.position_bits(),
            cause: Box::new(cause),
        });
    }
    lecteur.aligner_sur_octet();
    Ok(objet)
}

/// Suite d'un objet compact : format, position, code (ou oreille), difficulté de quête,
/// données de royaume et taille de pile.
fn lire_compact(
    lecteur: &mut LecteurBits<'_>,
    objet: &mut Objet,
    version: u32,
    tables: &TablesCodage,
) -> Result<(), ErreurLecture> {
    // version de format de l'objet : lue pour avancer, sa valeur ne sert pas
    lecteur.lire_bits(1)?;
    lecteur.lire_bits(2)?;
    lire_position(lecteur, objet)?;
    if objet.drapeaux & DRAPEAU_OREILLE != 0 {
        objet.code = "ear".to_owned();
        lecteur.lire_bits(3)?;
        objet.niveau_oreille = lecteur.lire_bits(7)? as i32;
        objet.nom_oreille = Some(lire_nom(lecteur, version)?);
    } else {
        objet.code = lire_code_objet(lecteur)?.trim_matches(' ').to_owned();
        if tables.objet(&objet.code)?.or {
            lire_or(lecteur)?;
        }
    }
    let base = tables.objet(&objet.code)?;
    if base.quete && base.difficulte_de_quete {
        let stat = tables.stat(STAT_DIFFICULTE_QUETE)?;
        objet.difficulte_quete =
            lecteur.lire_bits(stat.bits_sauvegarde)? as i32 - stat.ajout_sauvegarde;
    }
    lire_royaume(lecteur)?;
    lire_taille_pile(lecteur, objet, version)
}

/// Mode, puis coordonnées au sol (mode 3) ou emplacement, colonne, ligne et page.
fn lire_position(lecteur: &mut LecteurBits<'_>, objet: &mut Objet) -> Result<(), ErreurLecture> {
    objet.mode = lecteur.lire_bits(3)? as i32;
    if objet.mode == 3 {
        objet.x = i32::from(lecteur.lire_u16()?);
        objet.y = i32::from(lecteur.lire_u16()?);
    } else {
        objet.emplacement = lecteur.lire_bits(4)? as i32;
        objet.x = lecteur.lire_bits(4)? as i32;
        objet.y = lecteur.lire_bits(4)? as i32;
        objet.page = lecteur.lire_bits(3)? as i32 - 1;
    }
    Ok(())
}

/// Nom : caractères de 8 bits après la version 97, de 7 bits jusqu'à elle.
fn lire_nom(lecteur: &mut LecteurBits<'_>, version: u32) -> Result<String, ErreurLecture> {
    if version > 97 {
        lecteur.lire_chaine_8_bits()
    } else {
        lecteur.lire_chaine_7_bits()
    }
}

/// Montant d'or : lu pour avancer (sur 32 bits si le premier bit l'annonce, sinon 12), puis
/// un bit.
fn lire_or(lecteur: &mut LecteurBits<'_>) -> Result<(), ErreurLecture> {
    let grand = lecteur.lire_booleen()?;
    lecteur.lire_bits(if grand { 32 } else { 12 })?;
    lecteur.lire_booleen()?;
    Ok(())
}

/// Données de royaume : 4 × 32 bits si un bit les annonce, sautées sans contrôle.
fn lire_royaume(lecteur: &mut LecteurBits<'_>) -> Result<(), ErreurLecture> {
    if lecteur.lire_booleen()? {
        lecteur.sauter_bits(4 * 32);
    }
    Ok(())
}

/// Taille de pile : jamais jusqu'à la version 99, pour les objets de la liste en 100 et 101,
/// annoncée par un bit ensuite.
fn lire_taille_pile(
    lecteur: &mut LecteurBits<'_>,
    objet: &mut Objet,
    version: u32,
) -> Result<(), ErreurLecture> {
    let presente = match version {
        ..=99 => false,
        100 | 101 => EMPILABLES_V100.contains(&objet.code.as_str()),
        _ => lecteur.lire_booleen()?,
    };
    if presente {
        objet.taille_pile = Some(i32::from(lecteur.lire_u8()?));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        DRAPEAU_0X80000, DRAPEAU_COMPACT, DRAPEAU_OREILLE, DRAPEAU_QUALITE_BASSE, Objet, lire_objet,
    };
    use crate::ecrivain_bits::EcrivainBits;
    use crate::erreur::ErreurLecture;
    use crate::lecteur_bits::LecteurBits;
    use crate::tables_codage::{SourcesCodage, TablesCodage};

    const IDENTIFIE: u32 = 0x0000_0010;
    const COMPACT: u32 = DRAPEAU_COMPACT | IDENTIFIE;

    /// Début d'un objet rangé : drapeaux, version de format (3 bits), mode, emplacement,
    /// colonne, ligne, page + 1.
    fn range(drapeaux: u32, emplacement: u64, x: u64, y: u64, page: i64) -> EcrivainBits {
        EcrivainBits::default()
            .ecrire(u64::from(drapeaux), 32)
            .ecrire(0, 3)
            .ecrire(0, 3)
            .ecrire(emplacement, 4)
            .ecrire(x, 4)
            .ecrire(y, 4)
            .ecrire((page + 1) as u64, 3)
    }

    /// Rune Ral (r08) compacte, en colonne x, au format de la version.
    fn rune(version: u32, x: u64) -> Vec<u8> {
        let ecrivain = range(COMPACT, 0, x, 0, 0).ecrire_code("r08 ").ecrire(0, 1);
        match version {
            ..=99 => ecrivain,
            100 | 101 => ecrivain.ecrire(1, 8),
            _ => ecrivain.ecrire(0, 1),
        }
        .octets
    }

    /// La rune attendue : tous les champs, avec les valeurs par défaut du Java.
    fn rune_attendue(x: i32) -> Objet {
        Objet {
            drapeaux: COMPACT,
            code: "r08".to_owned(),
            mode: 0,
            emplacement: 0,
            x,
            y: 0,
            page: 0,
            compact: true,
            qualite: 2,
            niveau: 1,
            indice_fichier: -1,
            prefixe_magique: 0,
            suffixe_magique: 0,
            nom_rare_1: 0,
            nom_rare_2: 0,
            prefixes_rares: [0; 3],
            suffixes_rares: [0; 3],
            id_mot_runique: -1,
            nom_personnalise: None,
            nom_oreille: None,
            niveau_oreille: 0,
            defense: None,
            durabilite_max: None,
            durabilite: None,
            quantite: None,
            taille_pile: None,
            chasses_totales: 0,
            chasses_remplies: 0,
            difficulte_quete: -1,
            variante_image: -1,
            stats: Vec::new(),
            stats_bonus_set: Vec::new(),
            stats_mot_runique: Vec::new(),
            sertis: Vec::new(),
        }
    }

    fn lire(version: u32, octets: &[u8]) -> Result<Objet, ErreurLecture> {
        lire_objet(
            &mut LecteurBits::nouveau(octets),
            version,
            TablesCodage::pour_version(version),
        )
    }

    /// Lit les objets à la suite : vérifie que chacun s'arrête au bon octet.
    fn lire_tous(version: u32, objets: &[Vec<u8>]) -> Vec<Objet> {
        let octets = objets.concat();
        let mut lecteur = LecteurBits::nouveau(&octets);
        let objets = (0..objets.len())
            .map(|_| {
                lire_objet(&mut lecteur, version, TablesCodage::pour_version(version)).unwrap()
            })
            .collect();
        assert_eq!(lecteur.bits_restants(), 0);
        objets
    }

    #[test]
    fn lit_une_rune_compacte_avec_les_valeurs_par_defaut() {
        assert_eq!(lire(105, &rune(105, 7)), Ok(rune_attendue(7)));
        assert_eq!(
            lire_tous(105, &[rune(105, 1), rune(105, 2)]),
            [rune_attendue(1), rune_attendue(2)]
        );
    }

    #[test]
    fn retire_la_qualite_basse_et_0x80000_des_drapeaux() {
        let drapeaux = COMPACT | DRAPEAU_QUALITE_BASSE | DRAPEAU_0X80000 | 0x8000_0000;
        let octets = range(drapeaux, 0, 7, 0, 0)
            .ecrire_code("r08 ")
            .ecrire(0, 2)
            .octets;
        let objet = lire(105, &octets).unwrap();
        assert_eq!(objet.drapeaux, COMPACT | 0x8000_0000);
        assert!(objet.compact);
    }

    #[test]
    fn lit_la_position_d_un_objet_range() {
        let octets = range(COMPACT, 5, 9, 3, 4)
            .ecrire_code("r08 ")
            .ecrire(0, 2)
            .octets;
        let objet = lire(105, &octets).unwrap();
        assert_eq!((objet.mode, objet.emplacement), (0, 5));
        assert_eq!((objet.x, objet.y, objet.page), (9, 3, 4));
        // page 0 dans le fichier : aucune
        let octets = range(COMPACT, 0, 0, 0, -1)
            .ecrire_code("r08 ")
            .ecrire(0, 2)
            .octets;
        assert_eq!(lire(105, &octets).unwrap().page, -1);
    }

    #[test]
    fn lit_un_objet_au_sol() {
        let octets = EcrivainBits::default()
            .ecrire(u64::from(COMPACT), 32)
            .ecrire(0, 3)
            .ecrire(3, 3)
            .ecrire(300, 16)
            .ecrire(1000, 16)
            .ecrire_code("r08 ")
            .ecrire(0, 2)
            .octets;
        let objet = lire(105, &octets).unwrap();
        assert_eq!((objet.mode, objet.x, objet.y), (3, 300, 1000));
        assert_eq!((objet.emplacement, objet.page), (0, -1));
    }

    #[test]
    fn lit_une_oreille_compacte_avec_un_nom_de_8_bits() {
        let octets = range(COMPACT | DRAPEAU_OREILLE, 0, 4, 1, 0)
            .ecrire(2, 3)
            .ecrire(57, 7)
            .ecrire_chaine_8_bits("Zoé")
            .ecrire(0, 2)
            .octets;
        assert_eq!(
            lire(105, &octets),
            Ok(Objet {
                drapeaux: COMPACT | DRAPEAU_OREILLE,
                code: "ear".to_owned(),
                y: 1,
                nom_oreille: Some("Zoé".to_owned()),
                niveau_oreille: 57,
                ..rune_attendue(4)
            })
        );
    }

    #[test]
    fn les_noms_sont_en_caracteres_de_7_bits_jusqu_a_la_version_97() {
        let oreille = |chaine: fn(EcrivainBits, &str) -> EcrivainBits| {
            chaine(
                range(COMPACT | DRAPEAU_OREILLE, 0, 0, 0, 0)
                    .ecrire(1, 3)
                    .ecrire(9, 7),
                "Kain",
            )
            .ecrire(0, 1)
            .octets
        };
        let objets = lire_tous(
            97,
            &[oreille(EcrivainBits::ecrire_chaine_7_bits), rune(97, 5)],
        );
        assert_eq!(objets[0].nom_oreille.as_deref(), Some("Kain"));
        assert_eq!(objets[0].niveau_oreille, 9);
        assert_eq!(objets[1], rune_attendue(5));
        let oreille = lire(98, &oreille(EcrivainBits::ecrire_chaine_8_bits)).unwrap();
        assert_eq!(oreille.nom_oreille.as_deref(), Some("Kain"));
    }

    #[test]
    fn saute_le_montant_d_or_d_un_objet_compact() {
        // petit montant : 12 bits, puis un bit ; ensuite royaume (non) et pile (oui, 77)
        let petit = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("gld ")
            .ecrire(0, 1)
            .ecrire(0x800, 12)
            .ecrire(0, 1)
            .ecrire(0, 1)
            .ecrire(1, 1)
            .ecrire(77, 8)
            .octets;
        // grand montant : 32 bits
        let grand = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("gld ")
            .ecrire(1, 1)
            .ecrire(123_456, 32)
            .ecrire(0, 1)
            .ecrire(0, 1)
            .ecrire(1, 1)
            .ecrire(78, 8)
            .octets;
        let objets = lire_tous(105, &[petit, grand, rune(105, 3)]);
        assert_eq!(objets[0].code, "gld");
        assert_eq!(objets[0].taille_pile, Some(77));
        assert_eq!(objets[1].taille_pile, Some(78));
        assert_eq!(objets[2], rune_attendue(3));
    }

    #[test]
    fn saute_les_donnees_de_royaume() {
        for version in [97, 105] {
            let mut ecrivain = range(COMPACT, 0, 0, 0, 0).ecrire_code("r08 ").ecrire(1, 1);
            for _ in 0..4 {
                ecrivain = ecrivain.ecrire(0xFFFF_FFFF, 32);
            }
            if version > 101 {
                ecrivain = ecrivain.ecrire(0, 1);
            }
            let objets = lire_tous(version, &[ecrivain.octets, rune(version, 6)]);
            assert_eq!(objets[1], rune_attendue(6), "v{version}");
        }
    }

    #[test]
    fn lit_la_difficulte_des_objets_de_quete() {
        // Livre de compétence (bks) : difficulté sur 2 bits
        let livre = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("bks ")
            .ecrire(2, 2)
            .ecrire(0, 2)
            .octets;
        let livre = lire(105, &livre).unwrap();
        assert_eq!(livre.difficulte_quete, 2);
        assert_eq!(livre.taille_pile, None);
        // Coffret horadrim (box) : objet de quête sans difficulté
        let cube = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("box ")
            .ecrire(0, 1)
            .ecrire(1, 1)
            .ecrire(5, 8)
            .octets;
        let cube = lire(105, &cube).unwrap();
        assert_eq!(cube.difficulte_quete, -1);
        assert_eq!(cube.taille_pile, Some(5));
    }

    #[test]
    fn retranche_le_save_add_de_la_difficulte_de_quete() {
        let tables = TablesCodage::lire(&SourcesCodage {
            itemstatcost: "*ID\tSave Bits\tSave Add\n356\t2\t1\n",
            itemtypes: "Code\tEquiv1\tEquiv2\n",
            weapons: "code\n",
            armor: "code\n",
            misc: "code\tquest\tquestdiffcheck\nqqq\t1\t1\n",
        });
        let octets = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("qqq ")
            .ecrire(3, 2)
            .ecrire(0, 2)
            .octets;
        let objet = lire_objet(&mut LecteurBits::nouveau(&octets), 105, &tables).unwrap();
        assert_eq!(objet.difficulte_quete, 2);
    }

    #[test]
    fn la_taille_de_pile_depend_de_la_version() {
        // jusqu'à 99 : jamais
        let objets = lire_tous(99, &[rune(99, 0), rune(99, 1)]);
        assert_eq!(objets[0].taille_pile, None);
        assert_eq!(objets[1].x, 1);
        // le bit qui suit les données de royaume n'est que du bourrage
        let bourrage_a_un = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("r08 ")
            .ecrire(0, 1)
            .ecrire(1, 1)
            .octets;
        let objets = lire_tous(99, &[bourrage_a_un, rune(99, 1)]);
        assert_eq!(objets[0].taille_pile, None);
        assert_eq!(objets[1].x, 1);
        // 100 et 101 : selon la liste des objets empilables de ces versions
        assert_eq!(lire(100, &rune(100, 0)).unwrap().taille_pile, Some(1));
        let rune_de_6 = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("r08 ")
            .ecrire(0, 1)
            .ecrire(6, 8)
            .octets;
        assert_eq!(lire(101, &rune_de_6).unwrap().taille_pile, Some(6));
        let potion = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("hp1 ")
            .ecrire(0, 1)
            .octets;
        let objets = lire_tous(101, &[potion, rune(101, 2)]);
        assert_eq!(objets[0].taille_pile, None);
        assert_eq!(objets[1].x, 2);
        // depuis 102 : un bit l'annonce
        let annoncee = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("hp1 ")
            .ecrire(0, 1)
            .ecrire(1, 1)
            .ecrire(12, 8)
            .octets;
        assert_eq!(lire(102, &annoncee).unwrap().taille_pile, Some(12));
    }

    #[test]
    fn enveloppe_une_erreur_avec_le_code_et_la_position() {
        let inconnu = range(COMPACT, 0, 0, 0, 0)
            .ecrire_code("zzz ")
            .ecrire(0, 2)
            .octets;
        // 32 bits de drapeaux, 3 de format, 18 de position, 3 × 8 + 2 de code
        assert_eq!(
            lire(105, &inconnu),
            Err(ErreurLecture::ObjetIllisible {
                code: "zzz".to_owned(),
                bit: 79,
                cause: Box::new(ErreurLecture::ObjetInconnu {
                    code: "zzz".to_owned()
                }),
            })
        );
        // le code s'arrête après « r08 » (72 bits) : l'espace final manque
        let tronque = &rune(105, 0)[..9];
        assert_eq!(
            lire(105, tronque),
            Err(ErreurLecture::ObjetIllisible {
                code: String::new(),
                bit: 72,
                cause: Box::new(ErreurLecture::CodeHuffmanInvalide),
            })
        );
        // drapeaux incomplets : l'erreur n'est pas enveloppée, comme en Java
        assert_eq!(
            lire(105, &[0; 3]),
            Err(ErreurLecture::FinDeFichier { bit: 0 })
        );
    }

    #[test]
    fn un_objet_complet_n_est_pas_encore_lu() {
        let octets = range(IDENTIFIE, 0, 0, 0, 0).ecrire_code("hax ").octets;
        assert_eq!(lire(105, &octets), Err(ErreurLecture::ObjetCompletNonLu));
    }
}
