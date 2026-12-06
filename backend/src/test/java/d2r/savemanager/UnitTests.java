package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.nio.file.Path;

import org.junit.jupiter.api.Test;

import d2r.savemanager.describe.TextFormat;
import d2r.savemanager.library.SaveFiles;
import d2r.savemanager.library.SearchTestAccess;

class UnitTests {

    @Test
    void printfFormats() {
        assertEquals("+12 à la Force", TextFormat.format("%+d à la Force", 12));
        assertEquals("-3 à la Force", TextFormat.format("%+d à la Force", -3));
        assertEquals("Ajoute 3 à 5 pts de dégâts de Feu", TextFormat.format("Ajoute %d à %d pts de dégâts de Feu", 3, 5));
        assertEquals("20% de chances", TextFormat.format("%d%% de chances", 20));
        assertEquals("Dégâts réduits de 10 %", TextFormat.format("Dégâts réduits de %d% %", 10));
    }

    @Test
    void positionalFormats() {
        assertEquals("10% de chances de lancer Nova - niv. 4 quand touché",
                TextFormat.format("%0%% de chances de lancer %2 - niv. %1 quand touché", 10, 4, "Nova"));
    }

    @Test
    void frenchGrammarAgreement() {
        // « Sturdy » s'accorde avec le genre du nom de base
        String sturdy = "[fs]solide[ms]solide[fp]solides[mp]solides";
        assertEquals("Coiffe solide", TextFormat.formatName("a0n1:%1 %0", sturdy, "[fs]Coiffe"));
        String damaged = "[ms]endommagé[fs]endommagée[mp]endommagés[fp]endommagées";
        assertEquals("Coiffe endommagée", TextFormat.formatName("a0n1:%1 %0", damaged, "[fs]Coiffe"));
        assertEquals("Anneau endommagé", TextFormat.formatName("a0n1:%1 %0", damaged, "[ms]Anneau"));
        assertEquals("Charme mineur de vita", TextFormat.formatName("a1n0:%0 %1", "[ms]Charme mineur", "de vita"));
        assertEquals("Sturdy Cap", TextFormat.formatName("%0 %1", "Sturdy", "Cap"));
    }

    @Test
    void searchMatchesWordStarts() {
        String text = SearchTestAccess.words("Rune Ber · Charme mineur béryl — +20% à la vitesse");
        assertEquals(true, SearchTestAccess.matches(text, "ber"));
        assertEquals(true, SearchTestAccess.matches(text, "beryl"));
        assertEquals(true, SearchTestAccess.matches(text, "rune ber"));
        assertEquals(true, SearchTestAccess.matches(text, "jah|ber"));
        assertEquals(false, SearchTestAccess.matches(text, "eryl"));
        assertEquals(false, SearchTestAccess.matches(text, "rune -charme"));
        assertEquals(true, SearchTestAccess.matches(text, "\"charme mineur\""));
        assertEquals(true, SearchTestAccess.matches(text, "VITESSE 20%"));
    }

    @Test
    void folderNamesAreValidated() {
        assertEquals("Mules runes", SaveFiles.validateFolderName("  Mules runes "));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName("../evil"));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName("a/b"));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName(".git"));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName("CON"));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName("a:b"));
        assertEquals(Path.of("/x"), SaveFiles.resolveFolder(Path.of("/x"), ""));
    }
}
