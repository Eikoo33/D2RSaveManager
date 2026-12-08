//! Tables de codage d'une version de sauvegarde : ce que la lecture binaire doit savoir des
//! statistiques (largeurs en bits) et des objets de base (familles qui changent la suite
//! des bits). Les fichiers du jeu sont embarqués et analysés au premier usage.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use crate::erreur::ErreurLecture;
use crate::table_txt::TableTxt;

/// Textes des cinq fichiers du jeu dont sont tirées les tables de codage.
pub(crate) struct SourcesCodage<'a> {
    /// `itemstatcost.txt`.
    pub(crate) itemstatcost: &'a str,
    /// `itemtypes.txt`.
    pub(crate) itemtypes: &'a str,
    /// `weapons.txt`.
    pub(crate) weapons: &'a str,
    /// `armor.txt`.
    pub(crate) armor: &'a str,
    /// `misc.txt`.
    pub(crate) misc: &'a str,
}

/// Ce que la lecture doit savoir d'une statistique.
#[derive(Debug, PartialEq)]
pub struct DefinitionStat {
    /// Largeur de la valeur dans un objet (`Save Bits`).
    pub bits_sauvegarde: u32,
    /// Décalage retranché à la valeur lue (`Save Add`).
    pub ajout_sauvegarde: i32,
    /// Largeur du paramètre dans un objet (`Save Param Bits`).
    pub bits_parametre: u32,
    /// Largeur de la valeur dans les statistiques du personnage (`CSvBits`).
    pub bits_personnage: u32,
}

/// Ce que la lecture doit savoir d'un objet de base, d'après son type et ses colonnes.
#[derive(Debug, Default, PartialEq)]
pub struct BaseObjet {
    /// Type descendant de `armo`.
    pub armure: bool,
    /// Type descendant de `weap`.
    pub arme: bool,
    /// Type descendant de `gold`.
    pub or: bool,
    /// Colonne `stackable` non nulle.
    pub empilable: bool,
    /// Type descendant de `char`.
    pub charme: bool,
    /// Type descendant de `body`.
    pub partie_du_corps: bool,
    /// Type descendant de `play`.
    pub partie_de_joueur: bool,
    /// Type descendant de `scro` ou de `book`.
    pub parchemin_ou_livre: bool,
    /// Colonne `quest` non nulle.
    pub quete: bool,
    /// Colonne `questdiffcheck` non nulle.
    pub difficulte_de_quete: bool,
}

/// Sources embarquées d'un dossier de `donnees/codec/`.
macro_rules! sources {
    ($dossier:literal) => {
        SourcesCodage {
            itemstatcost: include_str!(concat!("../donnees/codec/", $dossier, "/itemstatcost.txt")),
            itemtypes: include_str!(concat!("../donnees/codec/", $dossier, "/itemtypes.txt")),
            weapons: include_str!(concat!("../donnees/codec/", $dossier, "/weapons.txt")),
            armor: include_str!(concat!("../donnees/codec/", $dossier, "/armor.txt")),
            misc: include_str!(concat!("../donnees/codec/", $dossier, "/misc.txt")),
        }
    };
}

static TABLES_97: LazyLock<TablesCodage> = LazyLock::new(|| TablesCodage::lire(&sources!("97")));
static TABLES_99: LazyLock<TablesCodage> = LazyLock::new(|| TablesCodage::lire(&sources!("99")));
static TABLES_105: LazyLock<TablesCodage> = LazyLock::new(|| TablesCodage::lire(&sources!("105")));

/// Nombre d'identifiants de statistiques possibles (9 bits).
const NOMBRE_DE_STATS: usize = 512;

/// Tables de codage d'une version de sauvegarde.
pub struct TablesCodage {
    stats: [Option<DefinitionStat>; NOMBRE_DE_STATS],
    objets: HashMap<String, BaseObjet>,
}

impl TablesCodage {
    /// Tables de la version de sauvegarde : jusqu'à 98, celles de la 97 ; jusqu'à 103,
    /// celles de la 99 ; au-delà, celles de la 105.
    pub fn pour_version(version: u32) -> &'static TablesCodage {
        match version {
            0..=98 => LazyLock::force(&TABLES_97),
            99..=103 => LazyLock::force(&TABLES_99),
            _ => LazyLock::force(&TABLES_105),
        }
    }

    /// Analyse les fichiers du jeu.
    pub(crate) fn lire(sources: &SourcesCodage<'_>) -> TablesCodage {
        TablesCodage {
            stats: lire_stats(sources.itemstatcost),
            objets: lire_objets(sources),
        }
    }

    /// Définition de la statistique `id`.
    pub fn stat(&self, id: u32) -> Result<&DefinitionStat, ErreurLecture> {
        self.stats
            .get(id as usize)
            .and_then(Option::as_ref)
            .ok_or(ErreurLecture::StatInconnue { id })
    }

    /// Objet de base du code (sans espaces).
    pub fn objet(&self, code: &str) -> Result<&BaseObjet, ErreurLecture> {
        self.objets
            .get(code)
            .ok_or_else(|| ErreurLecture::ObjetInconnu {
                code: code.to_owned(),
            })
    }
}

/// Une définition par identifiant, pris dans `*ID`, sinon `ID`, sinon le numéro de ligne ;
/// la dernière ligne d'un identifiant gagne. Un identifiant hors de 0..512 fait paniquer,
/// comme l'exception du chargement Java : les fichiers embarqués n'en ont pas.
fn lire_stats(itemstatcost: &str) -> [Option<DefinitionStat>; NOMBRE_DE_STATS] {
    let table = TableTxt::lire(itemstatcost);
    let mut stats = std::array::from_fn(|_| None);
    for ligne in 0..table.taille() {
        let numero = table.entier_ou(ligne, "ID", ligne as i32);
        let id = table.entier_ou(ligne, "*ID", numero) as usize;
        stats[id] = Some(DefinitionStat {
            bits_sauvegarde: table.entier(ligne, "Save Bits") as u32,
            ajout_sauvegarde: table.entier(ligne, "Save Add"),
            bits_parametre: table.entier(ligne, "Save Param Bits") as u32,
            bits_personnage: table.entier(ligne, "CSvBits") as u32,
        });
    }
    stats
}

/// Objets de `weapons`, `armor` puis `misc` : le premier code gagne, les lignes sans code
/// sont ignorées. Les familles viennent des descendants des types racines.
fn lire_objets(sources: &SourcesCodage<'_>) -> HashMap<String, BaseObjet> {
    let types = TableTxt::lire(sources.itemtypes);
    let liens: Vec<_> = (0..types.taille())
        .map(|ligne| {
            (
                types.texte(ligne, "Code"),
                types.texte(ligne, "Equiv1"),
                types.texte(ligne, "Equiv2"),
            )
        })
        .filter(|(code, _, _)| !code.is_empty())
        .collect();
    let [
        armures,
        armes,
        ors,
        charmes,
        corps,
        joueurs,
        parchemins,
        livres,
    ] = [
        "armo", "weap", "gold", "char", "body", "play", "scro", "book",
    ]
    .map(|racine| descendants(racine, &liens));
    let mut objets = HashMap::new();
    for source in [sources.weapons, sources.armor, sources.misc] {
        let table = TableTxt::lire(source);
        for ligne in 0..table.taille() {
            let code = table.texte(ligne, "code");
            if code.is_empty() {
                continue;
            }
            let type_objet = table.texte(ligne, "type");
            objets.entry(code.to_owned()).or_insert_with(|| BaseObjet {
                armure: armures.contains(type_objet),
                arme: armes.contains(type_objet),
                or: ors.contains(type_objet),
                empilable: table.entier(ligne, "stackable") != 0,
                charme: charmes.contains(type_objet),
                partie_du_corps: corps.contains(type_objet),
                partie_de_joueur: joueurs.contains(type_objet),
                parchemin_ou_livre: parchemins.contains(type_objet) || livres.contains(type_objet),
                quete: table.entier(ligne, "quest") != 0,
                difficulte_de_quete: table.entier(ligne, "questdiffcheck") != 0,
            });
        }
    }
    objets
}

/// La racine et tous ses descendants par `Equiv1` / `Equiv2`, calculés par passes : chacune
/// ajoute les types dont un parent est déjà dans l'ensemble. Une passe incomplète ajoute au
/// moins un type, donc autant de passes que de liens suffisent, cycles compris (une sortie
/// anticipée ferait boucler sans fin le mutant de sa condition).
fn descendants<'a>(racine: &'a str, liens: &[(&'a str, &'a str, &'a str)]) -> HashSet<&'a str> {
    let mut ensemble = HashSet::from([racine]);
    for _ in 0..liens.len() {
        for &(code, parent1, parent2) in liens {
            if ensemble.contains(parent1) || ensemble.contains(parent2) {
                ensemble.insert(code);
            }
        }
    }
    ensemble
}

#[cfg(test)]
mod tests {
    use super::{BaseObjet, DefinitionStat, SourcesCodage, TablesCodage};
    use crate::erreur::ErreurLecture;
    use std::ptr;

    fn stat(
        bits_sauvegarde: u32,
        ajout_sauvegarde: i32,
        bits_parametre: u32,
        bits_personnage: u32,
    ) -> DefinitionStat {
        DefinitionStat {
            bits_sauvegarde,
            ajout_sauvegarde,
            bits_parametre,
            bits_personnage,
        }
    }

    /// Tables écrites pour un test : `types` et les trois fichiers d'objets ont les colonnes
    /// `code` (`Code`), `type`, `Equiv1`, `Equiv2`, `stackable`, `quest`, `questdiffcheck`.
    fn tables(
        itemstatcost: &str,
        itemtypes: &str,
        weapons: &str,
        armor: &str,
        misc: &str,
    ) -> TablesCodage {
        TablesCodage::lire(&SourcesCodage {
            itemstatcost,
            itemtypes,
            weapons,
            armor,
            misc,
        })
    }

    const TYPES: &str = "Code\tEquiv1\tEquiv2\nweap\t\t\narmo\t\t\ngold\t\t\n";
    const OBJETS_VIDES: &str = "code\ttype\n";

    #[test]
    fn choisit_les_tables_selon_la_version() {
        let v97 = TablesCodage::pour_version(97);
        let v99 = TablesCodage::pour_version(99);
        let v105 = TablesCodage::pour_version(105);
        assert!(ptr::eq(TablesCodage::pour_version(0), v97));
        assert!(ptr::eq(TablesCodage::pour_version(98), v97));
        assert!(ptr::eq(TablesCodage::pour_version(103), v99));
        assert!(ptr::eq(TablesCodage::pour_version(104), v105));
        assert!(ptr::eq(TablesCodage::pour_version(u32::MAX), v105));
        // fireresist : 8 bits et +50 en 97, 9 bits et +200 ensuite
        assert_eq!(v97.stat(39), Ok(&stat(8, 50, 0, 0)));
        assert_eq!(v99.stat(39), Ok(&stat(9, 200, 0, 0)));
        // « Old Book » (wa1) n'existe qu'à partir de la 105 ; item_noconsume (205) à partir de
        // la 99
        assert_eq!(v97.stat(205), Ok(&stat(0, 0, 0, 0)));
        assert_eq!(v99.stat(205), Ok(&stat(7, 0, 0, 0)));
        assert!(v99.objet("wa1").is_err());
        assert!(v105.objet("wa1").is_ok());
    }

    #[test]
    fn lit_les_definitions_de_stats_des_tables_du_jeu() {
        for version in [97, 99, 105] {
            let tables = TablesCodage::pour_version(version);
            // strength, experience, item_charged_skill, item_nonclassskill
            assert_eq!(tables.stat(0), Ok(&stat(8, 32, 0, 10)), "v{version}");
            assert_eq!(tables.stat(13), Ok(&stat(0, 0, 0, 32)), "v{version}");
            assert_eq!(tables.stat(204), Ok(&stat(16, 0, 16, 0)), "v{version}");
            assert_eq!(tables.stat(97), Ok(&stat(6, 0, 9, 0)), "v{version}");
        }
        // en 105, l'identifiant 367 (heraldtier) existe
        assert_eq!(
            TablesCodage::pour_version(105).stat(367),
            Ok(&stat(0, 0, 0, 0))
        );
    }

    #[test]
    fn refuse_une_stat_inconnue() {
        let inconnue = |id| Err(ErreurLecture::StatInconnue { id });
        let v105 = TablesCodage::pour_version(105);
        assert_eq!(v105.stat(368), inconnue(368));
        assert_eq!(v105.stat(511), inconnue(511));
        assert_eq!(v105.stat(512), inconnue(512));
        assert_eq!(v105.stat(u32::MAX), inconnue(u32::MAX));
        assert_eq!(TablesCodage::pour_version(97).stat(359), inconnue(359));
        // en 99, deux lignes portent l'identifiant 206 et aucune le 207
        assert_eq!(TablesCodage::pour_version(99).stat(207), inconnue(207));
    }

    #[test]
    fn prend_l_identifiant_dans_etoile_id_puis_id_puis_le_numero_de_ligne() {
        let objets = OBJETS_VIDES;
        let t = tables(
            "*ID\tID\tSave Bits\n5\t9\t1\n\t9\t2\nx\t\t3\n",
            TYPES,
            objets,
            objets,
            objets,
        );
        assert_eq!(t.stat(5), Ok(&stat(1, 0, 0, 0)));
        assert_eq!(t.stat(9), Ok(&stat(2, 0, 0, 0)));
        assert_eq!(t.stat(2), Ok(&stat(3, 0, 0, 0)));
        let t = tables("Save Bits\n1\n2\n", TYPES, objets, objets, objets);
        assert_eq!(t.stat(0), Ok(&stat(1, 0, 0, 0)));
        assert_eq!(t.stat(1), Ok(&stat(2, 0, 0, 0)));
    }

    #[test]
    fn la_derniere_ligne_d_un_identifiant_gagne() {
        let objets = OBJETS_VIDES;
        let t = tables("ID\tSave Bits\n4\t1\n4\t2\n", TYPES, objets, objets, objets);
        assert_eq!(t.stat(4), Ok(&stat(2, 0, 0, 0)));
    }

    #[test]
    fn lit_les_bases_d_objets_des_tables_du_jeu() {
        let defaut = BaseObjet::default;
        for version in [97, 99, 105] {
            let tables = TablesCodage::pour_version(version);
            let objet = |code| tables.objet(code).unwrap();
            // Shako, Hand Axe, Ber
            assert_eq!(
                objet("uap"),
                &BaseObjet {
                    armure: true,
                    ..defaut()
                },
                "v{version}"
            );
            assert_eq!(
                objet("hax"),
                &BaseObjet {
                    arme: true,
                    ..defaut()
                },
                "v{version}"
            );
            assert_eq!(objet("r30"), &defaut(), "v{version}");
            // or, flèches, tome de portail
            assert_eq!(
                objet("gld"),
                &BaseObjet {
                    or: true,
                    empilable: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("aqv"),
                &BaseObjet {
                    empilable: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("tbk"),
                &BaseObjet {
                    parchemin_ou_livre: true,
                    empilable: true,
                    ..defaut()
                }
            );
            // petit charme, parchemin d'identification, oreille, cœur
            assert_eq!(
                objet("cm1"),
                &BaseObjet {
                    charme: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("isc"),
                &BaseObjet {
                    parchemin_ou_livre: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("ear"),
                &BaseObjet {
                    partie_de_joueur: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("hrt"),
                &BaseObjet {
                    partie_du_corps: true,
                    ..defaut()
                }
            );
            // Horadric Cube (quête sans difficulté), Wirt's Leg (arme de quête), Book of Skill
            assert_eq!(
                objet("box"),
                &BaseObjet {
                    quete: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("leg"),
                &BaseObjet {
                    arme: true,
                    quete: true,
                    difficulte_de_quete: true,
                    ..defaut()
                }
            );
            assert_eq!(
                objet("ass"),
                &BaseObjet {
                    quete: true,
                    difficulte_de_quete: true,
                    ..defaut()
                }
            );
        }
        // Old Book : une armure de la 105
        assert_eq!(
            TablesCodage::pour_version(105).objet("wa1"),
            Ok(&BaseObjet {
                armure: true,
                ..BaseObjet::default()
            })
        );
    }

    #[test]
    fn refuse_un_objet_inconnu() {
        let inconnu = |code: &str| {
            Err(ErreurLecture::ObjetInconnu {
                code: code.to_owned(),
            })
        };
        let v105 = TablesCodage::pour_version(105);
        assert_eq!(v105.objet("zzzz"), inconnu("zzzz"));
        // les lignes sans code (séparateurs) ne créent pas d'objet ; le code se cherche tel quel
        assert_eq!(v105.objet(""), inconnu(""));
        assert_eq!(v105.objet("uap "), inconnu("uap "));
        assert_eq!(TablesCodage::pour_version(97).objet("wa1"), inconnu("wa1"));
    }

    #[test]
    fn le_premier_code_gagne_dans_l_ordre_armes_armures_divers() {
        let t = tables(
            "ID\n",
            TYPES,
            "code\ttype\tquest\nabc\tweap\t\n",
            "code\ttype\nabc\tarmo\ndef\tarmo\n",
            "code\ttype\tquest\nabc\tgold\t\ndef\tgold\t\nghi\t\t1\nghi\t\t0\n",
        );
        assert_eq!(
            t.objet("abc"),
            Ok(&BaseObjet {
                arme: true,
                ..BaseObjet::default()
            })
        );
        assert_eq!(
            t.objet("def"),
            Ok(&BaseObjet {
                armure: true,
                ..BaseObjet::default()
            })
        );
        assert_eq!(
            t.objet("ghi"),
            Ok(&BaseObjet {
                quete: true,
                ..BaseObjet::default()
            })
        );
    }

    #[test]
    fn suit_les_types_par_equiv1_et_equiv2_sur_plusieurs_niveaux() {
        // les enfants sont listés avant leurs parents, avec un cycle et une ligne sans code
        let types = "Code\tEquiv1\tEquiv2\n\
                     hache\tmelee\t\n\
                     melee\tweap\t\n\
                     hybride\tmisc\thache\n\
                     cycle1\tcycle2\t\n\
                     cycle2\tcycle1\tarmo\n\
                     \tweap\t\n\
                     scha\tchar\t\n\
                     tome\tbook\t\n\
                     weap\t\t\n";
        let t = tables(
            "ID\n",
            types,
            "code\ttype\na\thache\nb\thybride\nc\tmisc\n",
            "code\ttype\nd\tcycle1\n",
            "code\ttype\ne\t\nf\tscha\ng\ttome\nh\tscro\ni\tbody\nj\tplay\nk\tgold\n",
        );
        let defaut = BaseObjet::default;
        assert_eq!(
            t.objet("a"),
            Ok(&BaseObjet {
                arme: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("b"),
            Ok(&BaseObjet {
                arme: true,
                ..defaut()
            })
        );
        assert_eq!(t.objet("c"), Ok(&defaut()));
        assert_eq!(
            t.objet("d"),
            Ok(&BaseObjet {
                armure: true,
                ..defaut()
            })
        );
        // un type vide n'hérite pas de la ligne sans code
        assert_eq!(t.objet("e"), Ok(&defaut()));
        assert_eq!(
            t.objet("f"),
            Ok(&BaseObjet {
                charme: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("g"),
            Ok(&BaseObjet {
                parchemin_ou_livre: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("h"),
            Ok(&BaseObjet {
                parchemin_ou_livre: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("i"),
            Ok(&BaseObjet {
                partie_du_corps: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("j"),
            Ok(&BaseObjet {
                partie_de_joueur: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("k"),
            Ok(&BaseObjet {
                or: true,
                ..defaut()
            })
        );
    }

    #[test]
    fn lit_les_colonnes_numeriques_des_objets() {
        let t = tables(
            "ID\n",
            TYPES,
            OBJETS_VIDES,
            OBJETS_VIDES,
            "code\ttype\tstackable\tquest\tquestdiffcheck\n\
             a\t\t2\t0\t0\n\
             b\t\t0\t3\t0\n\
             c\t\t\t\t1\n\
             d\t\tx\t-1\t\n",
        );
        let defaut = BaseObjet::default;
        assert_eq!(
            t.objet("a"),
            Ok(&BaseObjet {
                empilable: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("b"),
            Ok(&BaseObjet {
                quete: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("c"),
            Ok(&BaseObjet {
                difficulte_de_quete: true,
                ..defaut()
            })
        );
        assert_eq!(
            t.objet("d"),
            Ok(&BaseObjet {
                quete: true,
                ..defaut()
            })
        );
    }
}
