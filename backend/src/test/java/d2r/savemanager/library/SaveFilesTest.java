package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/** Règles sur les fichiers et dossiers de sauvegarde. */
class SaveFilesTest {

    @TempDir
    Path tmp;

    @Test
    void baseNameAndExtension() {
        assertEquals("Azula", SaveFiles.baseName(Path.of("/s/Azula.d2s")));
        assertEquals("d2s", SaveFiles.extension(Path.of("/s/Azula.d2s")));
        assertEquals("Mules", SaveFiles.baseName(Path.of("/s/Mules")));
        assertEquals("", SaveFiles.extension(Path.of("/s/Mules")));
        assertEquals("a.b", SaveFiles.baseName(Path.of("a.b.c")));
        // un nom qui commence par un point n'a que l'extension
        assertEquals("", SaveFiles.baseName(Path.of("/s/.git")));
        assertEquals("git", SaveFiles.extension(Path.of("/s/.git")));
    }

    @Test
    void characterFilesMatchNameCaseInsensitivelyAndKnownExtensions() throws IOException {
        for (String f : List.of("Azula.d2s", "azula.KEY", "Azula.ctlo", "Azula.keyo", "Azula.ma12", "Azula.map",
                "Azula.fltr", "Azula.txt", "Azulax.d2s", "SharedStash.d2i")) {
            Files.writeString(tmp.resolve(f), "x");
        }
        Files.createDirectories(tmp.resolve("Azula.ma1"));
        List<String> names = SaveFiles.characterFiles(tmp, "AZULA").stream()
                .map(p -> p.getFileName().toString()).toList();
        assertEquals(List.of("Azula.ctlo", "Azula.d2s", "Azula.keyo", "Azula.ma12", "Azula.map", "azula.KEY"), names);
    }

    @Test
    void archiveFolders() throws IOException {
        Files.createDirectories(tmp.resolve("Mules"));
        Files.createDirectories(tmp.resolve(".git"));
        Files.writeString(tmp.resolve("Azula.d2s"), "x");
        assertTrue(SaveFiles.isArchiveFolder(tmp.resolve("Mules")));
        assertFalse(SaveFiles.isArchiveFolder(tmp.resolve(".git")));
        assertFalse(SaveFiles.isArchiveFolder(tmp.resolve("Azula.d2s")));
        assertFalse(SaveFiles.isArchiveFolder(tmp.resolve("Absent")));
        // un coffre partagé ou un filtre n'est pas un dossier d'archive, même sous forme de dossier
        Files.createDirectories(tmp.resolve("Coffre.d2i"));
        Files.createDirectories(tmp.resolve("Filtre.FLTR"));
        assertFalse(SaveFiles.isArchiveFolder(tmp.resolve("Coffre.d2i")));
        assertFalse(SaveFiles.isArchiveFolder(tmp.resolve("Filtre.FLTR")));
    }

    @Test
    void folderNameRules() {
        assertEquals("Mules 2", SaveFiles.validateFolderName(" Mules 2 "));
        for (String bad : List.of("", "   ", "..", ".cache", "fin.", "a|b", "a?b", "a*b", "a<b", "nul", "COM1",
                "lpt9", "x".repeat(81))) {
            assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName(bad), bad);
        }
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.validateFolderName(null));
        // un nom qui commence comme un nom réservé reste permis
        assertEquals("CONSOLE", SaveFiles.validateFolderName("CONSOLE"));
        // 80 caractères : la limite est permise
        assertEquals("x".repeat(80), SaveFiles.validateFolderName("x".repeat(80)));
    }

    @Test
    void resolveFolder() {
        Path root = Path.of("/saves");
        assertEquals(root, SaveFiles.resolveFolder(root, null));
        assertEquals(root, SaveFiles.resolveFolder(root, " "));
        assertEquals(root.resolve("Mules"), SaveFiles.resolveFolder(root, "Mules"));
        assertThrows(IllegalArgumentException.class, () -> SaveFiles.resolveFolder(root, "../x"));
    }
}
