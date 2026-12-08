//! Tâches de développement : barrières de qualité (cargo xtask verify).

pub mod commande;
pub mod couverture;
pub mod mutations;
pub mod principal;
pub mod registre;
pub mod verification;

#[cfg(test)]
mod faux;
