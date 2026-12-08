package d2r.savemanager.describe;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;

import java.util.Map;

import org.junit.jupiter.api.Test;

/** Mise en forme des textes du jeu, sur des formats tels qu'ils figurent dans les tables. */
class TextFormatTest {

    @Test
    void variantsOfAnUntaggedText() {
        assertEquals(Map.of("", "Coiffe"), TextFormat.variants("Coiffe"));
    }

    @Test
    void variantsOfATaggedTextKeepTheFirstTextOfEachGender() {
        assertEquals(Map.of("ms", "Grand", "fs", "Grande", "mp", "Grands"),
                TextFormat.variants("[ms]Grand[fs]Grande[mp]Grands[fs]Autre"));
    }

    @Test
    void plainKeepsTheFirstVariantWithoutColorCodes() {
        assertEquals("Grand", TextFormat.plain("[ms]Grand[fs]Grande"));
        assertEquals("Rune", TextFormat.plain("ÿc4 Rune "));
    }

    @Test
    void genderOfATaggedNoun() {
        assertEquals("fs", TextFormat.gender("[fs]Coiffe"));
        assertNull(TextFormat.gender("Coiffe"));
    }

    @Test
    void formatNameAgreesTheAdjectiveWithTheNoun() {
        assertEquals("Coiffe Grande", TextFormat.formatName("a0n1:%1 %0", "[ms]Grand[fs]Grande", "[fs]Coiffe"));
    }

    @Test
    void formatNameTakesTheFirstVariantWhenTheNounHasNoGender() {
        assertEquals("Casque Grand", TextFormat.formatName("a0n1:%1 %0", "[ms]Grand[fs]Grande", "Casque"));
    }

    @Test
    void formatNameTakesTheFirstVariantWhenTheAdjectiveLacksTheNounGender() {
        assertEquals("Coiffe Grand du Renard", TextFormat.formatName("a0n1:%1 %0 %2", "[ms]Grand[mp]Grands", "[fs]Coiffe",
                "du Renard"));
    }

    @Test
    void formatNameWithoutAgreementRuleAndExtraSpaces() {
        assertEquals("Grand Casque", TextFormat.formatName("%0  %1", "[ms]Grand[fs]Grande", " Casque "));
    }

    @Test
    void formatSequentialArgumentsWithSign() {
        assertEquals("+5 to Strength", TextFormat.format("%+d to Strength", 5));
        assertEquals("-5 to Strength", TextFormat.format("%+d to Strength", -5));
        assertEquals("Adds 3-7 damage", TextFormat.format("Adds %d-%d damage", 3, 7));
        assertEquals("+2 to Fire Ball (Sorceress Only)",
                TextFormat.format("%+d to %s %s", 2, "Fire Ball", "(Sorceress Only)"));
    }

    @Test
    void formatPercentSignsAndColorCodes() {
        assertEquals("+20% Enhanced Damage", TextFormat.format("ÿc3%+d%% Enhanced Damage", 20));
    }

    @Test
    void formatFrenchPercentWithNonBreakingSpace() {
        assertEquals("Dégâts physiques subis réduits de 10 %",
                TextFormat.format("Dégâts physiques subis réduits de %d% %", 10));
    }

    @Test
    void formatPositionalArguments() {
        assertEquals("10% de chances de lancer Nova - niv. 3 en touchant",
                TextFormat.format("%0%% de chances de lancer %2 - niv. %1 en touchant", 10, 3, "Nova"));
    }

    @Test
    void formatATextWithoutArgument() {
        assertEquals("Knockback", TextFormat.format(" Knockback ", 1));
    }
}
