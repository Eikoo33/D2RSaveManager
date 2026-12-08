package d2r.savemanager.describe;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;

import java.util.List;

import org.junit.jupiter.api.Test;

import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.ParsedItem;
import d2r.savemanager.parser.ParsedItem.Stat;

/**
 * Description des objets avec les vraies tables du jeu, sur des objets construits en test (les valeurs que
 * permettent les champs binaires d'une sauvegarde, y compris celles qu'aucune sauvegarde de référence n'a).
 */
class ItemDescriberTest {

    private static final GameData DATA = new GameData();
    private static final ItemDescriber DESCRIBER = new ItemDescriber(DATA);

    private static ParsedItem item(String code, int quality) {
        ParsedItem item = new ParsedItem();
        item.code = code;
        item.quality = quality;
        item.flags = ParsedItem.IDENTIFIED;
        return item;
    }

    private static DescribedItem describe(ParsedItem item) {
        return DESCRIBER.describe(item, Language.EN, 50);
    }

    private static List<String> stats(Language lang, Stat... stats) {
        return DESCRIBER.describeStats(List.of(stats), lang, 40);
    }

    private static List<String> stats(Stat... stats) {
        return stats(Language.EN, stats);
    }

    private static Stat stat(int id, int value) {
        return new Stat(id, 0, value);
    }

    // ------------------------------------------------------------------ qualité, nom, niveau requis

    @Test
    void qualityOutsideTheGameValuesIsUnknown() {
        DescribedItem d = describe(item("cap", 12));
        assertEquals("unknown", d.quality());
        assertEquals("Unknown", d.qualityLabel());
        assertEquals("Inconnu", DESCRIBER.describe(item("cap", 12), Language.FR, 1).qualityLabel());
        assertEquals("Cap", d.name());
    }

    @Test
    void earNamesItsOwner() {
        ParsedItem ear = item("ear", ParsedItem.Q_NORMAL);
        ear.earName = "Lydia";
        ear.earLevel = 12;
        assertEquals("Lydia — Ear (12)", describe(ear).name());
    }

    @Test
    void uniqueMissingFromTheTablesKeepsItsBaseName() {
        ParsedItem unique = item("cap", ParsedItem.Q_UNIQUE);
        unique.fileIndex = 4000;
        DescribedItem d = describe(unique);
        assertEquals("Cap", d.name());
        assertNull(d.uniqueId());
        assertNull(d.levelReq());
    }

    @Test
    void uniqueWithoutLevelRequirementOnABaseWithout() {
        ParsedItem viper = item("vip", ParsedItem.Q_UNIQUE);
        viper.fileIndex = 123;
        DescribedItem d = describe(viper);
        assertEquals("Amulet of the Viper", d.name());
        assertNull(d.levelReq());
    }

    @Test
    void setItemMissingFromTheTablesKeepsItsBaseName() {
        ParsedItem set = item("cap", ParsedItem.Q_SET);
        set.fileIndex = 4000;
        DescribedItem d = describe(set);
        assertEquals("Cap", d.name());
        assertNull(d.setKey());
        assertNull(d.setItemId());
    }

    @Test
    void unknownRunewordKeepsItsBaseName() {
        ParsedItem runeword = item("lsd", ParsedItem.Q_NORMAL);
        runeword.flags |= ParsedItem.RUNEWORD;
        runeword.runewordId = 2718;
        DescribedItem d = describe(runeword);
        assertEquals("Long Sword", d.name());
        assertEquals("Runeword", d.qualityLabel());
    }

    @Test
    void inferiorItemNamedByItsLowQualityPrefix() {
        ParsedItem crude = item("cap", ParsedItem.Q_INFERIOR);
        crude.fileIndex = 0;
        assertEquals("Crude Cap", describe(crude).name());
        crude.fileIndex = 5;
        assertEquals("Cap", describe(crude).name());
    }

    @Test
    void rareNameWithASingleKnownAffix() {
        ParsedItem rare = item("cap", ParsedItem.Q_RARE);
        rare.rareName1 = 0;
        rare.rareName2 = 1;
        assertEquals("Bite", describe(rare).name());
        rare.rareName2 = 0;
        assertEquals("Cap", describe(rare).name());
    }

    @Test
    void magicNameWithoutAffixOrWithAnEmptyAffixRow() {
        ParsedItem magic = item("cap", ParsedItem.Q_MAGIC);
        assertEquals("Cap", describe(magic).name());
        magic.magicPrefix = 9;
        assertEquals("Cap", describe(magic).name());
        magic.magicPrefix = 0;
        magic.magicSuffix = 4;
        assertEquals("Cap", describe(magic).name());
    }

    @Test
    void normalCharmNamedByItsAffix() {
        ParsedItem charm = item("cm1", ParsedItem.Q_NORMAL);
        charm.magicPrefix = 1;
        assertEquals("Sturdy Small Charm", describe(charm).name());
        charm.magicPrefix = 0;
        charm.magicSuffix = 1;
        assertEquals("Small Charm of Protection", describe(charm).name());
    }

    // ------------------------------------------------------------------ propriétés

    @Test
    void enhancedDamageNeedsEqualMinAndMax() {
        assertEquals(List.of("+30% Enhanced Minimum Damage", "+20% Enhanced Maximum Damage"), stats(stat(17, 20), stat(18, 30)));
        assertEquals(List.of("+20% Enhanced Maximum Damage"), stats(stat(17, 20)));
    }

    @Test
    void secondaryDamageAloneAndPoisonRange() {
        assertEquals(List.of("+9 to Maximum Damage"), stats(stat(24, 9)));
        assertEquals(List.of("Adds 50-100 poison damage over 2 seconds"), stats(stat(57, 256), stat(58, 512), stat(59, 50)));
        assertEquals(List.of("+256 to Minimum Poison Damage"), stats(stat(57, 256)));
        assertEquals(List.of("+3 to Minimum Damage"), stats(stat(21, 3)));
    }

    @Test
    void negativeResistancesGroupedWithTheirNegativeText() {
        assertEquals(List.of("All Resistances -10"), stats(stat(39, -10), stat(41, -10), stat(43, -10), stat(45, -10)));
        assertEquals(List.of("Cold Resist +10%", "Lightning Resist +10%", "Fire Resist +10%", "Poison Resist +5%"),
                stats(stat(39, 10), stat(41, 10), stat(43, 10), stat(45, 5)));
    }

    @Test
    void statsWithoutDescriptionAreSkipped() {
        // 212 : statistique des anciennes tables (versions 97 à 99), absente des tables actuelles ; 56 : sans texte
        assertEquals(List.of(), stats(stat(212, 3), stat(56, 3), stat(92, 3)));
    }

    @Test
    void perLevelStatDependsOnTheCharacterLevel() {
        assertEquals(List.of("+40 to Strength (Based on Character Level)"), stats(stat(220, 8)));
    }

    @Test
    void replenishDurability() {
        assertEquals(List.of("Repairs 1 durability per second"), stats(stat(252, 0)));
        assertEquals(List.of("Repairs 1 durability in 2 seconds"), stats(stat(252, 50)));
        assertEquals(List.of("Repairs 1 durability per second"), stats(stat(252, 100)));
    }

    @Test
    void classSkillsAndSkillTabs() {
        assertEquals(List.of(), stats(new Stat(83, 1, 0)));
        assertEquals(List.of("+2 to Sorceress Skill Levels"), stats(new Stat(83, 1, 2)));
        assertEquals(List.of("+2 to Lightning Skills (Sorceress Only)"), stats(new Stat(188, 1 << 3 | 1, 2)));
        assertEquals(List.of(), stats(new Stat(188, 20 << 3, 2)));
        assertEquals(List.of(), stats(new Stat(188, 1 << 3 | 3, 2)));
    }

    @Test
    void skillNamesOfMonsterAndUnknownSkills() {
        assertEquals(List.of("+2 to Fire Hit"), stats(new Stat(97, 156, 2)));
        assertEquals(List.of("+2 to #500"), stats(new Stat(97, 500, 2)));
        assertEquals(List.of("+2 to #500"), stats(new Stat(107, 500, 2)));
        assertEquals(List.of("+2 to Fire Hit"), stats(new Stat(107, 156, 2)));
    }

    @Test
    void statsByTimeAndVersusMonsterType() {
        assertEquals(List.of("+44 Defense"), stats(stat(268, (300 << 12) | 5)));
        assertEquals(List.of("+44% Enhanced Defense"), stats(stat(269, (300 << 12) | 5)));
        assertEquals(List.of("50% to Attack Rating versus"), stats(new Stat(179, 3, 50)));
    }

    @Test
    void reanimateNamesTheMonsterAsTheGameDoes() {
        // Tomb Reaver et Faith : propriété reanimate, paramètre 1 (Returned), valeur 10 (captures du jeu, 2026-12-08)
        assertEquals(List.of("10% Reanimate as: Returned"), stats(new Stat(155, 1, 10)));
        assertEquals(List.of("10% ranimé(s) sous forme de\u00a0: Ranimé"), stats(Language.FR, new Stat(155, 1, 10)));
    }

    @Test
    void unknownMonsterIsNamedByItsIndex() {
        assertEquals(List.of("10% Reanimate as: #7"), stats(new Stat(155, 7, 10)));
    }

    @Test
    void flagStatsShowTheirValueAboveOne() {
        assertEquals(List.of("Hit Blinds Target"), stats(stat(113, 1)));
        assertEquals(List.of("Freezes target +3"), stats(stat(134, 3)));
    }

    @Test
    void secondTextOfAProperty() {
        assertEquals(List.of("+40 Defense (Based on Character Level)"), stats(stat(214, 8)));
        assertEquals(List.of("+40 à la défense (Selon niv. du perso.)"), stats(Language.FR, stat(214, 8)));
    }
}
