//! Erreurs de lecture des sauvegardes. Chaque variante porte ses données (nombre de bits,
//! position…), pour que les adaptateurs puissent en rédiger le message dans leur langue.

/// Erreur de lecture d'une sauvegarde.
#[derive(Debug, PartialEq)]
pub enum ErreurLecture {
    /// Lecture de plus de 32 bits d'un coup.
    NombreDeBitsInvalide {
        /// Nombre de bits demandé.
        nombre: u32,
    },
    /// Lecture au-delà de la fin des données.
    FinDeFichier {
        /// Position, en bits, de la lecture refusée.
        bit: u64,
    },
    /// Aucun code Huffman ne correspond aux bits lus, ou le code dépasse la fin des
    /// données.
    CodeHuffmanInvalide,
    /// Statistique absente des tables de codage de la version lue.
    StatInconnue {
        /// Identifiant de la statistique.
        id: u32,
    },
    /// Code d'objet absent des tables de codage de la version lue.
    ObjetInconnu {
        /// Code de l'objet, tel qu'il a été cherché.
        code: String,
    },
    /// Objet dont la lecture a échoué : code lu jusque-là (vide si le code n'a pas pu être
    /// lu), position de la lecture au moment de l'échec, et sa cause.
    ObjetIllisible {
        /// Code de l'objet, sans espaces.
        code: String,
        /// Position, en bits, au moment de l'échec.
        bit: u64,
        /// Erreur d'origine.
        cause: Box<ErreurLecture>,
    },
    /// Objet complet (non compact) : sa lecture n'est pas encore écrite (provisoire).
    ObjetCompletNonLu,
}
