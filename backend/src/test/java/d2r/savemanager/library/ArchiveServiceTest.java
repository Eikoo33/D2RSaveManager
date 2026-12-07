package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.ArchiveService.CharacterRef;
import d2r.savemanager.library.ArchiveService.MoveResult;

/**
 * Archivage dans un dossier de sauvegardes temporaire : déplacement de tous les fichiers d'un personnage, refus
 * avant tout déplacement en cas de conflit, gestion des dossiers d'archive.
 */
class ArchiveServiceTest {

    @TempDir
    Path tmp;

    private Path saves;
    private boolean gameRunning;
    private ArchiveService archives;

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        // seul invalidate() est appelé : les dépendances d'analyse ne servent pas
        SaveLibrary library = new SaveLibrary(settings, null, null, null, null, List.of());
        GameProcess game = new GameProcess() {
            @Override
            public boolean isRunning() {
                return gameRunning;
            }
        };
        archives = new ArchiveService(settings, library, game);
    }

    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

    /** fichiers d'un personnage, plus un filtre commun et un autre personnage au nom proche */
    private void character(Path dir, String name) throws IOException {
        Files.createDirectories(dir);
        for (String ext : List.of("d2s", "key", "ctl", "map", "ma0", "ma1")) {
            Files.writeString(dir.resolve(name + "." + ext), name + ext);
        }
    }

    private List<String> names(Path dir) throws IOException {
        try (Stream<Path> files = Files.list(dir)) {
            return files.map(p -> p.getFileName().toString()).sorted().toList();
        }
    }

    @Test
    void movesAllFilesOfACharacterIntoANewFolder() throws IOException {
        character(saves, "Azula");
        character(saves, "Azulax");
        Files.writeString(saves.resolve("default.fltr"), "filtre");
        List<MoveResult> moved = archives.move(List.of(new CharacterRef("", "Azula")), "Mules", true, false);

        assertEquals(1, moved.size());
        assertEquals("", moved.get(0).from());
        assertEquals("Mules", moved.get(0).to());
        assertEquals(List.of("Azula.ctl", "Azula.d2s", "Azula.key", "Azula.ma0", "Azula.ma1", "Azula.map"),
                names(saves.resolve("Mules")));
        assertEquals(6, moved.get(0).files().size());
        // l'autre personnage et le filtre commun restent
        assertTrue(Files.exists(saves.resolve("Azulax.d2s")));
        assertTrue(Files.exists(saves.resolve("default.fltr")));
        assertFalse(Files.exists(saves.resolve("Azula.d2s")));
        // contenu intact
        assertEquals("Azulad2s", Files.readString(saves.resolve("Mules/Azula.d2s")));
    }

    @Test
    void movesBackToActiveCharacters() throws IOException {
        character(saves.resolve("Mules"), "Ella");
        archives.move(List.of(new CharacterRef("Mules", "Ella")), "", false, false);
        assertTrue(Files.exists(saves.resolve("Ella.d2s")));
        assertTrue(names(saves.resolve("Mules")).isEmpty());
    }

    @Test
    void refusesMissingTargetUnlessAskedToCreateIt() throws IOException {
        character(saves, "Azula");
        assertThrows(NotFoundException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "Absent", false, false));
        assertTrue(Files.exists(saves.resolve("Azula.d2s")));
    }

    @Test
    void refusesAnUnknownCharacter() {
        assertThrows(NotFoundException.class,
                () -> archives.move(List.of(new CharacterRef("", "Personne")), "Mules", true, false));
    }

    @Test
    void conflictMovesNothingAtAll() throws IOException {
        character(saves, "Azula");
        character(saves, "Ella");
        // le dossier cible contient déjà un fichier d'Ella : ni Azula ni Ella ne bougent
        Files.createDirectories(saves.resolve("Mules"));
        Files.writeString(saves.resolve("Mules/Ella.key"), "ancien");
        ConflictException e = assertThrows(ConflictException.class, () -> archives.move(
                List.of(new CharacterRef("", "Azula"), new CharacterRef("", "Ella")), "Mules", false, false));
        assertEquals("FILE_EXISTS", e.code());
        assertTrue(Files.exists(saves.resolve("Azula.d2s")));
        assertTrue(Files.exists(saves.resolve("Ella.d2s")));
        assertEquals(List.of("Ella.key"), names(saves.resolve("Mules")));
    }

    @Test
    void refusesAnActiveHomonym() throws IOException {
        character(saves, "Ella");
        character(saves.resolve("Mules"), "ella");
        ConflictException e = assertThrows(ConflictException.class,
                () -> archives.move(List.of(new CharacterRef("Mules", "ella")), "", false, false));
        assertEquals("FILE_EXISTS", e.code());
    }

    @Test
    void refusesTheSameFolder() throws IOException {
        character(saves, "Azula");
        ConflictException e = assertThrows(ConflictException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "", false, false));
        assertEquals("SAME_FOLDER", e.code());
    }

    @Test
    void refusesWhileTheGameIsRunningUnlessForced() throws IOException {
        character(saves, "Azula");
        gameRunning = true;
        ConflictException e = assertThrows(ConflictException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "Mules", true, false));
        assertEquals("GAME_RUNNING", e.code());
        assertTrue(Files.exists(saves.resolve("Azula.d2s")));
        archives.move(List.of(new CharacterRef("", "Azula")), "Mules", true, true);
        assertTrue(Files.exists(saves.resolve("Mules/Azula.d2s")));
    }

    @Test
    void refusesInvalidFolderNames() throws IOException {
        character(saves, "Azula");
        assertThrows(IllegalArgumentException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "../dehors", true, false));
        assertFalse(Files.exists(tmp.resolve("dehors")));
    }

    @Test
    void createsRenamesAndDeletesFolders() throws IOException {
        archives.createFolder("Mules");
        assertTrue(Files.isDirectory(saves.resolve("Mules")));
        assertEquals("FOLDER_EXISTS",
                assertThrows(ConflictException.class, () -> archives.createFolder("Mules")).code());

        archives.renameFolder("Mules", "Runes", false);
        assertTrue(Files.isDirectory(saves.resolve("Runes")));
        assertFalse(Files.exists(saves.resolve("Mules")));
        // changement de casse seulement : permis
        archives.renameFolder("Runes", "RUNES", false);
        assertTrue(names(saves).contains("RUNES"));

        Files.writeString(saves.resolve("RUNES/Ella.d2s"), "x");
        assertEquals("FOLDER_NOT_EMPTY",
                assertThrows(ConflictException.class, () -> archives.deleteFolder("RUNES")).code());
        Files.delete(saves.resolve("RUNES/Ella.d2s"));
        archives.deleteFolder("RUNES");
        assertTrue(names(saves).isEmpty());
        assertThrows(NotFoundException.class, () -> archives.deleteFolder("RUNES"));
    }

    @Test
    void renameRefusesAnExistingTargetAndTheRunningGame() throws IOException {
        archives.createFolder("A");
        archives.createFolder("B");
        assertEquals("FOLDER_EXISTS",
                assertThrows(ConflictException.class, () -> archives.renameFolder("A", "B", false)).code());
        assertThrows(NotFoundException.class, () -> archives.renameFolder("Absent", "C", false));
        gameRunning = true;
        assertEquals("GAME_RUNNING",
                assertThrows(ConflictException.class, () -> archives.renameFolder("A", "C", false)).code());
    }
}
