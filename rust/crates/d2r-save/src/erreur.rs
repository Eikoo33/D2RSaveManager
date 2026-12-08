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
}
