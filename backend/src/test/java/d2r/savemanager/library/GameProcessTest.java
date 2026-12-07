package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeFalse;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.time.Duration;
import java.util.Locale;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/**
 * Détection du jeu par la liste des processus. Le vrai {@code tasklist.exe} n'est jamais lancé : un script du
 * {@code @TempDir} le remplace (chemin WSL), ou le système est déclaré sans {@code tasklist}.
 */
class GameProcessTest {

    @TempDir
    Path tmp;

    private final GameProcess game = new GameProcess();

    @BeforeEach
    void linux() {
        // les faux tasklist sont des scripts shell
        assumeTrue(tmp.getFileSystem().supportedFileAttributeViews().contains("posix"));
        game.osName = "Linux";
        game.wslTasklist = tmp.resolve("tasklist.exe");
    }

    /** faux tasklist.exe : script shell exécutable */
    private void tasklist(String script) throws IOException {
        Files.writeString(game.wslTasklist, "#!/bin/sh\n" + script + "\n");
        Files.setPosixFilePermissions(game.wslTasklist, PosixFilePermissions.fromString("rwx------"));
    }

    @Test
    void sansTasklistLeJeuNEstPasLance() {
        assertFalse(game.isRunning());
    }

    @Test
    void jeuLanceSiTasklistListeD2R() throws IOException {
        tasklist("echo 'D2R.exe                      4242 Console                    1  2 345 678 K'");

        assertTrue(game.isRunning());
    }

    @Test
    void jeuArreteSiTasklistNeListePasD2R() throws IOException {
        tasklist("echo 'INFO: No tasks are running which match the specified criteria.'");

        assertFalse(game.isRunning());
    }

    @Test
    void sousWindowsTasklistIntrouvableDonneJeuArrete() {
        // sous Windows, c'est le vrai tasklist qui serait lancé
        assumeFalse(System.getProperty("os.name", "").toLowerCase(Locale.ROOT).contains("win"));
        game.osName = "Windows 11";

        assertFalse(game.isRunning());
    }

    @Test
    void tasklistTropLentDonneJeuArrete() throws IOException {
        // la sortie est fermée tout de suite, mais le processus ne se termine pas dans le délai
        tasklist("echo D2R.exe; exec >&- 2>&-; sleep 3");
        game.timeout = Duration.ofMillis(50);

        assertFalse(game.isRunning());
    }

    @Test
    void interruptionPendantLAttenteDonneJeuArreteEtGardeLInterruption() throws IOException {
        tasklist("echo D2R.exe; exec >&- 2>&-; sleep 1");
        Thread.currentThread().interrupt();
        try {
            assertFalse(game.isRunning());
        } finally {
            assertTrue(Thread.interrupted());
        }
    }

    @Test
    void resultatRepris3SecondesSansRelancerTasklist() throws IOException {
        tasklist("echo D2R.exe");
        assertTrue(game.isRunning());

        // le jeu est fermé, mais la réponse précédente vaut encore
        tasklist("echo");
        assertTrue(game.isRunning());
    }
}
