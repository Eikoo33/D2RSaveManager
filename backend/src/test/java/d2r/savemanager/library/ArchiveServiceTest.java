package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.List;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.slf4j.LoggerFactory;

import ch.qos.logback.classic.Logger;
import ch.qos.logback.classic.spi.ILoggingEvent;
import ch.qos.logback.core.read.ListAppender;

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
    /** nombre d'appels à SaveLibrary.invalidate() : après un changement sur le disque, le scan doit être refait */
    private int invalidations;
    private AppSettings settings;
    private SaveLibrary library;
    private GameProcess game;
    private ArchiveService archives;
    private final ListAppender<ILoggingEvent> log = new ListAppender<>();

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        // seul invalidate() est appelé : les dépendances d'analyse ne servent pas
        library = new SaveLibrary(settings, null, null, null, null, List.of()) {
            @Override
            public void invalidate() {
                invalidations++;
            }
        };
        game = new GameProcess() {
            @Override
            public boolean isRunning() {
                return gameRunning;
            }
        };
        archives = new ArchiveService(settings, library, game);
        log.start();
        logger().addAppender(log);
    }

    @AfterEach
    void tearDown() throws IOException {
        logger().detachAppender(log);
        Language.setCurrent(Language.EN);
        // les tests de permissions retirent des droits : on les rend pour que @TempDir puisse tout supprimer
        restorePermissions(tmp);
    }

    /** de haut en bas : un dossier doit être lisible avant qu'on liste son contenu */
    private static void restorePermissions(Path dir) throws IOException {
        if (dir.getFileSystem().supportedFileAttributeViews().contains("posix")) {
            Files.setPosixFilePermissions(dir, PosixFilePermissions.fromString("rwx------"));
        }
        try (Stream<Path> children = Files.list(dir)) {
            for (Path child : children.filter(Files::isDirectory).toList()) {
                restorePermissions(child);
            }
        }
    }

    private static Logger logger() {
        return (Logger) LoggerFactory.getLogger(ArchiveService.class);
    }

    /** retire des droits d'un dossier (POSIX, hors root : root passe outre les droits) */
    private static void chmod(Path dir, String permissions) throws IOException {
        assumeTrue(dir.getFileSystem().supportedFileAttributeViews().contains("posix"));
        assumeTrue(!"root".equals(System.getProperty("user.name")));
        Files.setPosixFilePermissions(dir, PosixFilePermissions.fromString(permissions));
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
        assertEquals("Azula", moved.get(0).name());
        assertEquals("", moved.get(0).from());
        assertEquals("Mules", moved.get(0).to());
        assertEquals(List.of("Azula.ctl", "Azula.d2s", "Azula.key", "Azula.ma0", "Azula.ma1", "Azula.map"),
                names(saves.resolve("Mules")));
        assertEquals(List.of("Azula.ctl", "Azula.d2s", "Azula.key", "Azula.ma0", "Azula.ma1", "Azula.map"),
                moved.get(0).files());
        assertEquals(1, invalidations);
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
        // d'autres personnages actifs, ou un fichier d'Ella qui n'est pas une sauvegarde, ne sont pas des homonymes
        Files.writeString(saves.resolve("Azula.d2s"), "autre");
        Files.writeString(saves.resolve("Ella.txt"), "note");
        MoveResult back = archives.move(List.of(new CharacterRef("Mules", "Ella")), "", false, false).get(0);
        assertEquals("Mules", back.from());
        assertEquals("", back.to());
        assertTrue(Files.exists(saves.resolve("Ella.d2s")));
        assertTrue(names(saves.resolve("Mules")).isEmpty());
    }

    @Test
    void aMissingFolderOrTargetMeansTheActiveCharacters() throws IOException {
        character(saves, "Azula");
        MoveResult out = archives.move(List.of(new CharacterRef(null, "Azula")), "Mules", true, false).get(0);
        assertEquals("", out.from());
        MoveResult back = archives.move(List.of(new CharacterRef("Mules", "Azula")), null, false, false).get(0);
        assertEquals("", back.to());
        assertTrue(Files.exists(saves.resolve("Azula.d2s")));
        // le journal nomme les personnages actifs « (actifs) »
        assertEquals(List.of("Azula : (actifs) -> Mules", "Azula : Mules -> (actifs)"),
                log.list.stream().map(ILoggingEvent::getFormattedMessage).toList());
    }

    @Test
    void refusesAMissingSavesFolder() throws IOException {
        Files.delete(saves);
        assertThrows(NotFoundException.class, () -> archives.createFolder("Mules"));
    }

    @Test
    void reportsATargetThatCannotBeCreated() throws IOException {
        character(saves, "Azula");
        // un fichier porte déjà le nom du dossier cible
        Files.writeString(saves.resolve("Mules"), "fichier");
        assertThrows(UncheckedIOException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "Mules", true, false));
        assertTrue(Files.exists(saves.resolve("Azula.d2s")));
    }

    @Test
    void reportsAMissingSourceFolder() throws IOException {
        Files.createDirectories(saves.resolve("Mules"));
        assertThrows(UncheckedIOException.class,
                () -> archives.move(List.of(new CharacterRef("Absent", "Azula")), "Mules", false, false));
    }

    @Test
    void refusesACharacterWithoutItsSaveFile() throws IOException {
        // une clé sans .d2s n'est pas un personnage
        Files.writeString(saves.resolve("Azula.key"), "cle");
        assertThrows(NotFoundException.class,
                () -> archives.move(List.of(new CharacterRef("", "Azula")), "Mules", true, false));
        assertTrue(Files.exists(saves.resolve("Azula.key")));
    }

    @Test
    void reportsAnUnreadableSavesFolderWhenMovingBack() throws IOException {
        character(saves.resolve("Mules"), "Ella");
        // le dossier des sauvegardes reste traversable mais ne peut plus être listé
        chmod(saves, "-wx------");
        assertThrows(UncheckedIOException.class,
                () -> archives.move(List.of(new CharacterRef("Mules", "Ella")), "", false, false));
        assertTrue(Files.exists(saves.resolve("Mules/Ella.d2s")));
    }

    @Test
    void anInterruptedMovePutsTheCharacterFilesBack() throws IOException {
        Files.writeString(saves.resolve("Azula.d2s"), "actif");
        Path other = Files.createDirectories(saves.resolve("Autres"));
        Files.writeString(other.resolve("Azula.ctl"), "ctl");
        Files.writeString(other.resolve("Azula.d2s"), "archive");
        // les vérifications passent (Mules est vide), mais le premier personnage y dépose Azula.d2s :
        // le second déplace Azula.ctl puis bute sur Azula.d2s
        UncheckedIOException e = assertThrows(UncheckedIOException.class, () -> archives.move(
                List.of(new CharacterRef("", "Azula"), new CharacterRef("Autres", "Azula")), "Mules", true, false));
        assertTrue(e.getMessage().contains("files put back"), e.getMessage());
        assertEquals(List.of("Azula.ctl", "Azula.d2s"), names(other));
        assertEquals("archive", Files.readString(other.resolve("Azula.d2s")));
        assertEquals(List.of("Azula.d2s"), names(saves.resolve("Mules")));
        assertEquals("actif", Files.readString(saves.resolve("Mules/Azula.d2s")));
        assertEquals(1, invalidations);
    }

    @Test
    void aFailedRollbackLeavesTheFileWhereItIs() throws IOException {
        Path other = Files.createDirectories(saves.resolve("Autres"));
        Files.writeString(other.resolve("Azula.ctl"), "ctl");
        Files.writeString(other.resolve("Azula.d2s"), "archive");
        // disque qui accepte le premier déplacement puis refuse tout
        ArchiveService failing = new ArchiveService(settings, library, game) {
            private int moves;

            @Override
            void moveFile(Path from, Path to) throws IOException {
                if (moves++ > 0) {
                    throw new IOException("disque plein");
                }
                super.moveFile(from, to);
            }
        };
        UncheckedIOException e = assertThrows(UncheckedIOException.class, () -> failing.move(
                List.of(new CharacterRef("Autres", "Azula")), "Mules", true, false));
        assertTrue(e.getMessage().contains("disque plein"), e.getMessage());
        assertEquals(List.of("Azula.ctl"), names(saves.resolve("Mules")));
        assertEquals(List.of("Azula.d2s"), names(other));
        assertEquals(1, invalidations);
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
        assertEquals(1, invalidations);
        assertEquals("FOLDER_EXISTS",
                assertThrows(ConflictException.class, () -> archives.createFolder("Mules")).code());

        invalidations = 0;
        archives.renameFolder("Mules", "Runes", false);
        assertTrue(Files.isDirectory(saves.resolve("Runes")));
        assertFalse(Files.exists(saves.resolve("Mules")));
        assertEquals(1, invalidations);
        // changement de casse seulement : permis
        archives.renameFolder("Runes", "RUNES", false);
        assertTrue(names(saves).contains("RUNES"));

        Files.writeString(saves.resolve("RUNES/Ella.d2s"), "x");
        assertEquals("FOLDER_NOT_EMPTY",
                assertThrows(ConflictException.class, () -> archives.deleteFolder("RUNES")).code());
        Files.delete(saves.resolve("RUNES/Ella.d2s"));
        invalidations = 0;
        archives.deleteFolder("RUNES");
        assertTrue(names(saves).isEmpty());
        assertEquals(1, invalidations);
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

    @Test
    void renamingAFolderToItsOwnNameKeepsIt() throws IOException {
        archives.createFolder("Mules");
        Files.writeString(saves.resolve("Mules/Ella.d2s"), "x");
        archives.renameFolder("Mules", "Mules", false);
        assertEquals(List.of("Mules"), names(saves));
        assertEquals("x", Files.readString(saves.resolve("Mules/Ella.d2s")));
    }

    @Test
    void aCaseOnlyRenameGoesThroughATemporaryName() throws IOException {
        archives.createFolder("Runes");
        // disque insensible à la casse (Windows) : un renommage direct de Runes en RUNES y est refusé
        ArchiveService caseInsensitive = new ArchiveService(settings, library, game) {
            @Override
            void moveFile(Path from, Path to) throws IOException {
                String a = from.getFileName().toString();
                String b = to.getFileName().toString();
                if (!a.equals(b) && a.equalsIgnoreCase(b)) {
                    throw new IOException("même nom à la casse près");
                }
                super.moveFile(from, to);
            }
        };
        caseInsensitive.renameFolder("Runes", "RUNES", false);
        assertEquals(List.of("RUNES"), names(saves));
    }

    @Test
    void reportsFolderOperationsRefusedByTheDisk() throws IOException {
        archives.createFolder("Vide");
        archives.createFolder("Illisible");
        chmod(saves.resolve("Illisible"), "-wx------");
        assertThrows(UncheckedIOException.class, () -> archives.deleteFolder("Illisible"));
        // dossier des sauvegardes en lecture seule : ni création, ni renommage, ni suppression
        chmod(saves, "r-x------");
        invalidations = 0;
        assertThrows(UncheckedIOException.class, () -> archives.createFolder("Mules"));
        assertThrows(UncheckedIOException.class, () -> archives.renameFolder("Vide", "Autre", false));
        assertThrows(UncheckedIOException.class, () -> archives.deleteFolder("Vide"));
        // le scan est invalidé même après un échec
        assertEquals(3, invalidations);
        assertTrue(Files.isDirectory(saves.resolve("Vide")));
    }
}
