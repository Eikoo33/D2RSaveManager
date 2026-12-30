//! Copies of a same unique item, set item or runeword compared by the values the game picked when
//! it made them: the copies that can be spared without losing anything, and the stored copies
//! better than one that is worn. A choice of the application.

use crate::describe::described_item::DescribedItem;
use crate::describe::rolls::{RollPlace, RolledValue, UnrolledStat};

/// Whether a copy can be spared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holding {
    /// It is kept whatever the other copies are: worn, a charm that acts on its owner, or better
    /// than a worn copy.
    Needed,
    /// It is only stored.
    Stored,
}

/// A copy among those of the same item.
#[derive(Clone, Copy, Debug)]
pub struct HeldCopy<'a> {
    /// The copy, described.
    pub item: &'a DescribedItem,
    /// Whether it can be spared.
    pub holding: Holding,
}

/// A copy that can be spared: another one, kept, is alike and at least as good on every
/// value. Both are positions in the list of the copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpareCopy {
    /// The copy that can be spared.
    pub copy: usize,
    /// The kept copy, the first one of the list that is at least as good.
    pub kept: usize,
}

/// Whether the sockets count when two copies are compared.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sockets {
    /// Two copies need the same number of sockets, all empty.
    Counted,
    /// Neither their number nor their content matters.
    Ignored,
}

/// A copy, reduced to what compares it.
struct Compared<'a> {
    /// What two copies must share.
    alike: Alike<'a>,
    /// The values the game picked: for each roll, the opposite of its distance to the best end of
    /// its range; then the defense, when it has one.
    values: Vec<i32>,
}

/// What two copies must share to be compared.
#[derive(PartialEq)]
struct Alike<'a> {
    code: &'a str,
    ethereal: bool,
    /// None when the sockets do not count.
    sockets: Option<u32>,
    /// What the game gives, or draws without a range.
    unrolled_stats: &'a [UnrolledStat],
}

impl<'a> Compared<'a> {
    /// `item`, ready to be compared; none when it cannot be: it is not identified, one of its
    /// rolls is missing or out of its range, or something lies in its sockets while they count.
    fn of(item: &'a DescribedItem, sockets: Sockets) -> Option<Self> {
        let counted = sockets == Sockets::Counted;
        // the runes of a runeword are the runeword itself
        let filled = !item.runeword && !item.socketed.is_empty();
        if !item.identified || (counted && filled) {
            return None;
        }
        let rolls = item
            .rolls
            .iter()
            .filter(|roll| counted || roll.place != RollPlace::Sockets);
        Some(Compared {
            alike: Alike {
                code: &item.code,
                ethereal: item.ethereal,
                sockets: counted.then_some(item.sockets),
                unrolled_stats: &item.unrolled_stats,
            },
            values: rolls
                .map(closeness)
                .chain(item.defense.map(Some))
                .collect::<Option<_>>()?,
        })
    }

    /// Whether this copy is alike `other` and at least as good on every value.
    fn is_as_good_as(&self, other: &Compared) -> bool {
        self.alike == other.alike
            && self
                .values
                .iter()
                .zip(&other.values)
                .all(|(own, other)| own >= other)
    }

    /// Whether this copy is as good as `other` and better on a value.
    fn beats(&self, other: &Compared) -> bool {
        self.is_as_good_as(other) && self.values != other.values
    }
}

/// How close `roll` is to the best end of its range, 0 at best and negative otherwise; none when
/// its value is missing or out of the range.
fn closeness(roll: &RolledValue) -> Option<i32> {
    let value = roll.value.filter(|_| roll.in_range)?;
    Some(-(roll.max - value).abs())
}

/// Whether another copy of `copies` replaces the one at `position`: it beats it, or it is equal
/// and comes before.
fn is_replaced(copies: &[(usize, Compared)], position: usize) -> bool {
    let (_, copy) = &copies[position];
    copies.iter().enumerate().any(|(other, (_, candidate))| {
        candidate.beats(copy) || (other < position && candidate.is_as_good_as(copy))
    })
}

/// The copies of `items` that can be compared, each with its position.
fn comparable<'a>(
    items: impl Iterator<Item = &'a DescribedItem>,
    sockets: Sockets,
) -> Vec<(usize, Compared<'a>)> {
    items
        .enumerate()
        .filter_map(|(position, item)| Some((position, Compared::of(item, sockets)?)))
        .collect()
}

/// The copies of `copies` that can be spared, in their order. `copies` are the copies of one
/// item, those to keep first when two of them are equal coming first.
pub fn spare_copies(copies: &[HeldCopy]) -> Vec<SpareCopy> {
    let compared = comparable(copies.iter().map(|copy| copy.item), Sockets::Counted);
    let (spare, kept): (Vec<usize>, Vec<usize>) = (0..compared.len()).partition(|&position| {
        copies[compared[position].0].holding == Holding::Stored && is_replaced(&compared, position)
    });
    // what replaces a copy may be replaced in turn, never for ever: a kept copy ends the chain
    spare
        .into_iter()
        .filter_map(|spare| {
            let (copy, spare) = &compared[spare];
            kept.iter()
                .map(|&kept| &compared[kept])
                .find(|(_, kept)| kept.is_as_good_as(spare))
                .map(|(kept, _)| SpareCopy {
                    copy: *copy,
                    kept: *kept,
                })
        })
        .collect()
}

/// The positions, in `stored`, of the copies better than `worn`, whatever their sockets hold:
/// only those that no other one beats, and the first one of those that are equal. `stored` are
/// copies of the same item as `worn`.
pub fn better_copies(worn: &DescribedItem, stored: &[&DescribedItem]) -> Vec<usize> {
    let Some(worn) = Compared::of(worn, Sockets::Ignored) else {
        return Vec::new();
    };
    let mut better = comparable(stored.iter().copied(), Sockets::Ignored);
    better.retain(|(_, copy)| copy.beats(&worn));
    (0..better.len())
        .filter(|&position| !is_replaced(&better, position))
        .map(|position| better[position].0)
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::En;
    use d2r_save::item::{
        FLAG_ETHEREAL, FLAG_IDENTIFIED, FLAG_RUNEWORD, Item, ItemFlags, QualityData,
    };
    use d2r_test_tag::tag;

    use super::{HeldCopy, Holding, SpareCopy, better_copies, spare_copies};
    use crate::describe::described_item::DescribedItem;
    use crate::describe::item_describer::ItemDescriber;

    // itemstatcost.txt
    const MAXMANA: i32 = 9;
    const ITEM_ARMOR_PERCENT: i32 = 16;
    const ITEM_MAXDAMAGE_PERCENT: i32 = 17;
    const ITEM_MINDAMAGE_PERCENT: i32 = 18;
    const FIRERESIST: i32 = 39;
    const ITEM_ATTACKERTAKESDAMAGE: i32 = 78;
    const ITEM_MAGICBONUS: i32 = 80;
    const ITEM_ADDCLASSSKILLS: i32 = 83;

    /// No copy is better.
    const NONE: [usize; 0] = [];

    // item-runes.json: what a save holds for a runeword
    const INSIGHT: u16 = 20568;

    fn stats(stats: &[(i32, i32, i32)]) -> Vec<ItemStat> {
        stats
            .iter()
            .map(|&(id, layer, value)| ItemStat { id, layer, value })
            .collect()
    }

    /// Identified unique `row` of `uniqueitems.txt`, of the base `code`, holding the stats
    /// `(id, layer, value)`.
    fn unique(code: &str, row: u16, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            quality: QualityData::Unique { row },
            stats: self::stats(stats),
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    /// War Traveler, whose three rolls are its magic find (30 to 50), its enhanced defense (150
    /// to 190) and the damage to the attacker (5 to 10).
    fn war_traveler(magic_find: i32, defense: i32, thorns: i32) -> Item {
        unique(
            "xtb",
            240,
            &[
                (ITEM_ARMOR_PERCENT, 0, defense),
                (ITEM_ATTACKERTAKESDAMAGE, 0, thorns),
                (ITEM_MAGICBONUS, 0, magic_find),
            ],
        )
    }

    /// Harlequin Crest, which has no roll, of the defense `defense`.
    fn harlequin_crest(defense: i32) -> Item {
        Item {
            defense: Some(defense),
            ..unique("uap", 248, &[])
        }
    }

    /// `item` with `sockets` sockets that hold `held`.
    fn with_sockets(item: Item, sockets: u32, held: &[&str]) -> Item {
        let held = held.iter().map(|code| Item {
            code: (*code).to_owned(),
            ..Item::new(FLAG_IDENTIFIED)
        });
        Item {
            total_sockets: sockets,
            socketed: held.collect(),
            ..item
        }
    }

    fn describe(item: &Item) -> DescribedItem {
        ItemDescriber::game(GameKind::Warlock).describe_item(item, 50, En)
    }

    /// The spare copies of `copies`, as `(copy, kept)`.
    fn spare_among(copies: &[(Holding, Item)]) -> Vec<(usize, usize)> {
        let items: Vec<DescribedItem> = copies.iter().map(|(_, item)| describe(item)).collect();
        let copies: Vec<HeldCopy> = copies
            .iter()
            .zip(&items)
            .map(|(&(holding, _), item)| HeldCopy { item, holding })
            .collect();
        spare_copies(&copies)
            .into_iter()
            .map(|SpareCopy { copy, kept }| (copy, kept))
            .collect()
    }

    /// The spare copies of `items`, all stored.
    fn spare<const N: usize>(items: [Item; N]) -> Vec<(usize, usize)> {
        spare_among(&items.map(|item| (Holding::Stored, item)))
    }

    /// The copies of `stored` better than `worn`.
    fn better<const N: usize>(worn: &Item, stored: [Item; N]) -> Vec<usize> {
        let stored = stored.map(|item| describe(&item));
        better_copies(&describe(worn), &stored.each_ref())
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_spare_behind_a_copy_at_least_as_good_on_every_roll() {
        let copies = [war_traveler(30, 170, 7), war_traveler(38, 170, 9)];
        assert_eq!(spare(copies), [(0, 1)]);
    }

    #[tag(unit)]
    #[test]
    fn of_two_equal_copies_the_first_one_is_kept() {
        let copy = war_traveler(38, 170, 9);
        assert_eq!(spare([copy.clone(), copy]), [(1, 0)]);
        // copies of an item without any roll: Gull, whose values are fixed
        let gull = unique("dgr", 39, &[(ITEM_MAGICBONUS, 0, 100)]);
        assert_eq!(spare([gull.clone(), gull.clone(), gull]), [(1, 0), (2, 0)]);
    }

    #[tag(unit)]
    #[test]
    fn two_copies_with_a_strong_point_each_are_both_kept() {
        assert_eq!(
            spare([war_traveler(50, 150, 5), war_traveler(30, 190, 10)]),
            []
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_spare_only_behind_a_copy_that_is_kept() {
        // each copy beats the one before: the last one alone is kept, and named for the others
        let copies = [30, 38, 45].map(|magic_find| war_traveler(magic_find, 170, 7));
        assert_eq!(spare(copies), [(0, 2), (1, 2)]);
        // two kept copies beat the last one: the first of them is named
        let copies = [
            war_traveler(50, 150, 7),
            war_traveler(40, 190, 7),
            war_traveler(40, 150, 7),
        ];
        assert_eq!(spare(copies), [(2, 0)]);
    }

    #[tag(unit)]
    #[test]
    fn a_copy_in_use_is_never_spare_and_makes_another_one_spare() {
        let [low, high] = [30, 38].map(|magic_find| war_traveler(magic_find, 170, 7));
        let among = |in_use: &Item, stored: &Item| {
            spare_among(&[
                (Holding::Needed, in_use.clone()),
                (Holding::Stored, stored.clone()),
            ])
        };
        assert_eq!(among(&high, &low), [(1, 0)]);
        assert_eq!(among(&high, &high), [(1, 0)]);
        assert_eq!(among(&low, &high), []);
    }

    #[tag(unit)]
    #[test]
    fn the_defense_the_base_was_made_with_counts_like_a_roll() {
        let [low, high] = [102, 141].map(harlequin_crest);
        assert_eq!(spare([low.clone(), high.clone()]), [(0, 1)]);
        assert_eq!(better(&low, [high.clone()]), [0]);
        assert_eq!(better(&high, [low]), NONE);
    }

    #[tag(unit)]
    #[test]
    fn the_best_end_of_a_negative_range_is_its_highest_value() {
        // Flame Rift, -90 to -70
        let [worst, best] = [-90, -70].map(|value| unique("cm3", 402, &[(FIRERESIST, 0, value)]));
        assert_eq!(spare([worst.clone(), best.clone()]), [(0, 1)]);
        assert_eq!(better(&worst, [best]), [0]);
    }

    #[tag(unit)]
    #[test]
    fn a_copy_with_a_missing_or_out_of_range_roll_is_never_compared() {
        let good = war_traveler(50, 190, 10);
        let missing = unique("xtb", 240, &[(ITEM_ARMOR_PERCENT, 0, 150)]);
        let below = war_traveler(29, 150, 5);
        let above = war_traveler(51, 190, 10);
        for odd in [missing, below, above] {
            assert_eq!(spare([odd.clone(), good.clone()]), []);
            assert_eq!(spare([odd.clone(), odd.clone()]), []);
            assert_eq!(better(&odd, [good.clone()]), NONE);
            assert_eq!(better(&war_traveler(30, 150, 5), [odd]), NONE);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unidentified_copy_is_never_compared() {
        let good = war_traveler(50, 190, 10);
        let unidentified = Item {
            flags: ItemFlags::new(0),
            ..war_traveler(30, 150, 5)
        };
        assert_eq!(spare([unidentified.clone(), good.clone()]), []);
        assert_eq!(better(&unidentified, [good]), NONE);
    }

    #[tag(unit)]
    #[test]
    fn copies_of_another_base_or_ethereal_state_are_not_alike() {
        let good = war_traveler(50, 190, 10);
        let low = war_traveler(30, 150, 5);
        let ethereal = Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_ETHEREAL),
            ..low.clone()
        };
        // the same unique, its base upgraded in the Horadric Cube
        let upgraded = Item {
            code: "utb".to_owned(),
            ..low
        };
        for other in [ethereal, upgraded] {
            assert_eq!(spare([other.clone(), good.clone()]), []);
            assert_eq!(better(&other, [good.clone()]), NONE);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_number_of_sockets_and_their_content_only_count_for_the_spare_copies() {
        let good = || war_traveler(50, 190, 10);
        let low = || war_traveler(30, 150, 5);
        let empty = with_sockets(good(), 1, &[]);
        // another number of sockets
        assert_eq!(spare([low(), empty.clone()]), []);
        // a filled copy against an empty one, then two filled copies
        let filled = with_sockets(low(), 1, &["r15"]);
        assert_eq!(spare([filled.clone(), empty.clone()]), []);
        assert_eq!(
            spare([
                with_sockets(low(), 1, &[]),
                with_sockets(good(), 1, &["r15"])
            ]),
            []
        );
        assert_eq!(
            spare([filled.clone(), with_sockets(good(), 1, &["r15"])]),
            []
        );
        // a worn item nearly always has its socket filled
        assert_eq!(better(&filled, [good(), low()]), [0]);
        assert_eq!(better(&low(), [with_sockets(good(), 1, &["r15"])]), [0]);
        assert_eq!(better(&with_sockets(good(), 1, &["r15"]), [good()]), NONE);
    }

    /// Crown of Ages of the defense `defense`, whose sockets, 1 or 2, are a roll, like its
    /// added defense, its damage reduction and its resistances.
    fn crown_of_ages(defense: i32, sockets: u32) -> Item {
        let mut all = vec![(ITEM_ARMOR_PERCENT, 0, 50), (31, 0, 120), (36, 0, 12)];
        all.extend([39, 41, 43, 45].map(|id| (id, 0, 25)));
        Item {
            defense: Some(defense),
            total_sockets: sockets,
            ..unique("urn", 344, &all)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_roll_of_the_sockets_does_not_count_against_a_worn_copy() {
        // no socket at all is out of the range, and does not matter either
        for sockets in [0, 1, 2] {
            let stored = crown_of_ages(399, 1);
            assert_eq!(better(&crown_of_ages(350, sockets), [stored]), [0]);
        }
        assert_eq!(
            better(&crown_of_ages(350, 1), [crown_of_ages(350, 2)]),
            NONE
        );
        assert_eq!(
            spare([crown_of_ages(350, 1), crown_of_ages(399, 1)]),
            [(0, 1)]
        );
    }

    #[tag(unit)]
    #[test]
    fn what_the_game_draws_without_a_range_must_be_the_same() {
        // Hellfire Torch: the class of its skills, then four attributes and four resistances
        let torch = |class, value: i32| {
            let mut all = vec![(ITEM_ADDCLASSSKILLS, class, 3)];
            all.extend([0, 1, 2, 3].map(|id| (id, 0, value)));
            all.extend([39, 41, 43, 45].map(|id| (id, 0, value)));
            unique("cm2", 400, &all)
        };
        assert_eq!(spare([torch(3, 12), torch(3, 18)]), [(0, 1)]);
        assert_eq!(spare([torch(1, 12), torch(3, 18)]), []);
        assert_eq!(better(&torch(1, 12), [torch(3, 18), torch(1, 13)]), [1]);
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_is_compared_as_saved_and_not_at_the_level_of_the_owner() {
        // Harlequin Crest: 1.5 life per level (stat 216), of a character of level 86 then 99
        let crest = |defense| Item {
            stats: stats(&[(216, 0, 12)]),
            ..harlequin_crest(defense)
        };
        let describer = ItemDescriber::game(GameKind::Warlock);
        let worn = describer.describe_item(&crest(102), 86, En);
        let stored = describer.describe_item(&crest(141), 99, En);
        assert_ne!(worn.properties, stored.properties);
        assert_eq!(better_copies(&worn, &[&stored]), [0]);
    }

    #[tag(unit)]
    #[test]
    fn the_charges_left_do_not_count_but_their_skill_and_their_number_do() {
        // Arachnid Mesh: charges of a skill, `left` out of `most`; its own are 11 of Venom, level 3
        let mesh = |defense, skill, level, left, most| {
            let charges = (204, (skill << 6) | level, (most << 8) | left);
            unique("ulc", 373, &[(ITEM_ARMOR_PERCENT, 0, defense), charges])
        };
        let full = || mesh(100, 278, 3, 11, 11);
        assert_eq!(spare([full(), mesh(101, 278, 3, 5, 11)]), [(0, 1)]);
        assert_eq!(better(&full(), [mesh(101, 278, 3, 5, 11)]), [0]);
        for other in [
            mesh(101, 277, 3, 11, 11),
            mesh(101, 278, 4, 11, 11),
            mesh(101, 278, 3, 11, 12),
        ] {
            assert_eq!(spare([full(), other.clone()]), []);
            assert_eq!(better(&full(), [other]), NONE);
        }
    }

    /// Insight in the base `code`, of the four rolls `rolls`: its damage, its attack rating, its
    /// Critical Strike and its aura.
    fn insight(code: &str, [damage, attack_rating, skill, aura]: [i32; 4]) -> Item {
        Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            runeword_id: Some(INSIGHT),
            quality: QualityData::Normal { charm_affix: None },
            runeword_stats: stats(&[
                (ITEM_MAXDAMAGE_PERCENT, 0, damage),
                (ITEM_MINDAMAGE_PERCENT, 0, damage),
                (97, 9, skill),
                (119, 0, attack_rating),
                (151, 120, aura),
            ]),
            ..with_sockets(unique(code, 0, &[]), 4, &["r08", "r03", "r07", "r12"])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_runes_of_a_runeword_are_no_content_of_its_sockets() {
        let low = insight("7pa", [210, 200, 3, 13]);
        let high = insight("7pa", [240, 208, 4, 15]);
        assert_eq!(spare([low.clone(), high.clone()]), [(0, 1)]);
        assert_eq!(better(&low, [high.clone()]), [0]);
        // another base
        assert_eq!(spare([insight("7s8", [210, 200, 3, 13]), high.clone()]), []);
        // a superior base has stats of its own
        let superior = Item {
            quality: QualityData::Superior { row: 0 },
            stats: stats(&[(MAXMANA, 0, 5)]),
            ..low
        };
        assert_eq!(spare([superior, high]), []);
    }

    #[tag(unit)]
    #[test]
    fn a_stored_copy_is_better_when_it_wins_somewhere_and_loses_nowhere() {
        let worn = war_traveler(38, 170, 7);
        assert_eq!(better(&worn, [war_traveler(39, 170, 7)]), [0]);
        assert_eq!(better(&worn, [war_traveler(38, 170, 7)]), NONE);
        assert_eq!(better(&worn, [war_traveler(50, 169, 10)]), NONE);
    }

    #[tag(unit)]
    #[test]
    fn of_several_better_copies_those_that_no_other_beats_are_given() {
        let worn = war_traveler(30, 150, 5);
        // one is at least as good as the others: it is given alone, the first one when equal
        let best = war_traveler(50, 190, 10);
        let candidates = [war_traveler(40, 160, 6), best.clone(), best];
        assert_eq!(better(&worn, candidates), [1]);
        // two strong points, and a copy beaten by the second one
        let candidates = [
            war_traveler(50, 150, 5),
            war_traveler(30, 190, 10),
            war_traveler(30, 180, 10),
        ];
        assert_eq!(better(&worn, candidates), [0, 1]);
    }
}
