//! Development tasks: quality gates (cargo xtask verify).

pub mod cli;
pub mod command;
pub mod coverage;
pub mod ledger;
pub mod mutations;
pub mod verify;

#[cfg(test)]
mod fakes;
