//! The rune upgrades of the Horadric Cube: a number of runes of one rank (a rune `rNN`, from El
//! `r01` to Zod `r33`) make one rune of the rank just above. Deduced from the game: the cube
//! recipes are in `cubemain.txt`, which the application does not embed; from El to Pul (`r01`
//! to `r21`) the cube takes 3 runes, from Um to Cham (`r22` to `r32`) it takes 2 (and a gem,
//! which the collection does not follow).

/// The rune the Horadric Cube upgrades into the rune of code `code` (the code of the rank just
/// below), with how many of it one rune `code` takes; none for El (`r01`), the lowest rune, and
/// for a code that is not a rune's.
pub fn cube_upgrade(code: &str) -> Option<(String, u32)> {
    let rank: u8 = code.strip_prefix('r')?.parse().ok()?;
    let lower = rank.checked_sub(1).filter(|&lower| lower > 0)?;
    let quantity = if lower <= PUL { 3 } else { 2 };
    Some((format!("r{lower:02}"), quantity))
}

/// Rank of Pul, the highest rune of which the cube takes 3.
const PUL: u8 = 21;

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::cube_upgrade;

    fn upgrade(lower: &str, quantity: u32) -> Option<(String, u32)> {
        Some((lower.to_owned(), quantity))
    }

    #[tag(unit)]
    #[test]
    fn three_runes_up_to_pul_make_the_rune_above() {
        assert_eq!(cube_upgrade("r02"), upgrade("r01", 3));
        assert_eq!(cube_upgrade("r12"), upgrade("r11", 3));
        assert_eq!(cube_upgrade("r22"), upgrade("r21", 3));
    }

    #[tag(unit)]
    #[test]
    fn two_runes_from_um_make_the_rune_above() {
        assert_eq!(cube_upgrade("r23"), upgrade("r22", 2));
        assert_eq!(cube_upgrade("r25"), upgrade("r24", 2));
        assert_eq!(cube_upgrade("r33"), upgrade("r32", 2));
    }

    #[tag(unit)]
    #[test]
    fn el_and_what_is_not_a_rune_are_never_made_in_the_cube() {
        assert_eq!(cube_upgrade("r01"), None);
        assert_eq!(cube_upgrade("r00"), None);
        assert_eq!(cube_upgrade("rx1"), None);
        assert_eq!(cube_upgrade("x02"), None);
        assert_eq!(cube_upgrade(""), None);
    }
}
