//! Bibliothèque du format des sauvegardes de Diablo II: Resurrected, sans entrée-sortie
//! (elle reçoit et rend des octets, pas des fichiers) : `BitReader`, Huffman, lecture des
//! `.d2s` v97 à v105 et des `.d2i` (onglet matériaux compris), tables de codage nécessaires
//! à la lecture. L'écriture est conçue (§ 2 bis du plan de migration) mais pas implémentée.

#[cfg(test)]
mod ecrivain_bits;
pub mod erreur;
pub mod huffman;
pub mod lecteur_bits;
pub mod objet;
pub mod table_txt;
pub mod tables_codage;
