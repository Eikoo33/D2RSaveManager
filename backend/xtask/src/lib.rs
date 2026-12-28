//! Development tasks: quality gates (cargo xtask verify, mutation shards).

pub mod cli;
pub mod command;
pub mod compare;
pub mod coverage;
pub mod layers;
pub mod ledger;
pub mod measure;
pub mod mutations;
pub mod shards;
pub mod tags;
pub mod verify;

#[cfg(test)]
mod fakes;
