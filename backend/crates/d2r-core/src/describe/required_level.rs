//! Level required to use an item, computed as the game does (`ITEMS_GetRequiredLevel` of
//! `D2Common`): the affixes of its quality or its unique / set row, its base, its socketed
//! items, the skills it carries, then the required level stat.

use d2r_game_data::item_stat::ItemStat;
use d2r_save::item::{Item, QualityData, RareAffixes};

use super::item_describer::ItemDescriber;

/// Highest character level (`experience.txt`): a crafted item requires one level less at most.
const HIGHEST_CHARACTER_LEVEL: i32 = 99;

/// Level added to a crafted item, before 3 per affix.
const CRAFTED_BONUS: i32 = 10;

/// Level added to a crafted item for each of its affixes.
const CRAFTED_BONUS_PER_AFFIX: i32 = 3;

/// Level added to a skill of any class (`item_nonclassskill`): the game counts it so for a
/// character of another class than the skill's, the description knows no character.
const OTHER_CLASS_SKILL_BONUS: i32 = 6;

// itemstatcost.txt
const ITEM_LEVELREQ: i32 = 92;
const ITEM_NONCLASSSKILL: i32 = 97;
const ITEM_SINGLESKILL: i32 = 107;

/// Level required to use an item, `None` without requirement: the highest of the level of its
/// quality (its affixes, its unique or set row), of its base and of what it carries (its
/// socketed items and its skills), then `added` (its required level stat).
pub(super) fn complete_level(
    quality_level: i32,
    base_level: i32,
    carried_level: Option<i32>,
    added: i32,
) -> Option<i32> {
    Some(quality_level.max(base_level))
        .max(carried_level)
        .map(|level| level + added)
        .filter(|&level| level > 0)
}

impl ItemDescriber<'_> {
    /// Complete level required to use `item` (`DescribedItem.level_req`), `None` without
    /// requirement.
    ///
    /// # Panics
    ///
    /// If the code of the item or of a socketed item is unknown: the reading refuses such an
    /// item.
    pub fn item_required_level(&self, item: &Item) -> Option<i32> {
        let base = self.codec.item(&item.code).expect("base of a read item");
        let row_level = match item.quality {
            QualityData::Unique { row } => self
                .uniques_and_sets
                .unique(row)
                .map(|unique| unique.level_req),
            QualityData::Set { row } => self
                .uniques_and_sets
                .set_item(row)
                .map(|set_item| set_item.level_req),
            _ => None,
        };
        self.required_level(
            item,
            base.level_req,
            row_level.unwrap_or(0),
            item.socketed
                .iter()
                .filter_map(|child| self.item_required_level(child)),
        )
    }

    /// Level required to use `item`, `None` without requirement: `base_level` (its base),
    /// `row_level` (its known unique or set row, 0 otherwise) and `socketed_levels` (those of
    /// its socketed items) already known.
    fn required_level(
        &self,
        item: &Item,
        base_level: i32,
        row_level: i32,
        socketed_levels: impl IntoIterator<Item = i32>,
    ) -> Option<i32> {
        let quality_level = match &item.quality {
            QualityData::Magic { prefix, suffix } => [
                self.affixes.magic_prefix_level(*prefix),
                self.affixes.magic_suffix_level(*suffix),
                self.automatic_affix_level(item),
            ]
            .into_iter()
            .flatten()
            .max()
            .unwrap_or(0),
            QualityData::Rare(affixes) => self
                .rare_affix_levels(affixes)
                .chain(self.automatic_affix_level(item))
                .max()
                .unwrap_or(0),
            QualityData::Crafted(affixes) => {
                let (highest, bonus) = self
                    .rare_affix_levels(affixes)
                    .fold((0, CRAFTED_BONUS), |(highest, bonus), level| {
                        (highest.max(level), bonus + CRAFTED_BONUS_PER_AFFIX)
                    });
                (highest + bonus).min(HIGHEST_CHARACTER_LEVEL - 1)
            }
            QualityData::Unique { .. } | QualityData::Set { .. } => row_level,
            _ => 0,
        };
        let stats = || item.stats.iter().chain(&item.runeword_stats);
        let skill_level = self.skill_level(stats());
        let carried_level = socketed_levels.into_iter().chain(skill_level).max();
        let added: i32 = stats()
            .filter(|stat| stat.id == ITEM_LEVELREQ)
            .map(|stat| stat.value)
            .sum();
        complete_level(quality_level, base_level, carried_level, added)
    }

    /// Highest level required by the known skills among `stats`, those an item holds; `None`
    /// without one.
    pub(super) fn skill_level<'s>(&self, stats: impl Iterator<Item = &'s ItemStat>) -> Option<i32> {
        stats
            .filter_map(|stat| {
                let bonus = match stat.id {
                    ITEM_SINGLESKILL => 0,
                    ITEM_NONCLASSSKILL => OTHER_CLASS_SKILL_BONUS,
                    _ => return None,
                };
                let skill = self.skills_and_classes.skill(stat.layer)?;
                Some(skill.level_req + bonus)
            })
            .max()
    }

    /// Required levels of the known prefixes and suffixes of a rare or crafted item.
    fn rare_affix_levels<'a>(&'a self, affixes: &'a RareAffixes) -> impl Iterator<Item = i32> + 'a {
        let prefixes = affixes
            .prefixes
            .iter()
            .flatten()
            .filter_map(|&id| self.affixes.magic_prefix_level(id));
        let suffixes = affixes
            .suffixes
            .iter()
            .flatten()
            .filter_map(|&id| self.affixes.magic_suffix_level(id));
        prefixes.chain(suffixes)
    }

    /// Required level of the known automatic affix of `item`.
    fn automatic_affix_level(&self, item: &Item) -> Option<i32> {
        self.affixes.automatic_affix_level(item.auto_affix?)
    }
}
