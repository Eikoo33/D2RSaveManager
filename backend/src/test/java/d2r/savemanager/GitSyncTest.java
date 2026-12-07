package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.backup.GitSync;

/**
 * Commit / push du dossier des sauvegardes : dépôt temporaire dont le remote est un dépôt nu local (jamais de
 * réseau). Ignoré si git n'est pas installé.
 */
class GitSyncTest {

    @TempDir
    Path tmp;

    private final GitSync git = new GitSync();

    @Test
    void commitsOnlyTheSavesFolderAndPushes() throws Exception {
        assumeTrue(gitAvailable());
        Path remote = tmp.resolve("remote.git");
        run(tmp, "git", "init", "--quiet", "--bare", "-b", "main", remote.toString());
        Path repo = tmp.resolve("repo");
        run(tmp, "git", "init", "--quiet", "-b", "main", repo.toString());
        run(repo, "git", "config", "user.name", "Test");
        run(repo, "git", "config", "user.email", "test@example.invalid");
        Path saves = Files.createDirectories(repo.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Files.writeString(repo.resolve("notes.txt"), "hors des sauvegardes");
        run(repo, "git", "add", "notes.txt");
        run(repo, "git", "commit", "--quiet", "-m", "init");

        // sans branche distante : commit, pas de push
        Files.writeString(saves.resolve("Azula.d2s"), "v2");
        GitSync.Repo detected = git.detect(saves);
        assertTrue(detected.hasRepo());
        assertEquals("main", detected.branch());
        assertNull(detected.upstream());
        GitSync.Result r = git.commitAndPush(saves, "MANUAL", "Copie {trigger} du {date}");
        assertEquals(GitSync.COMMITTED, r.status());
        assertNotNull(r.commit());

        // avec origin/main : push des commits en attente, puis rien à faire
        run(repo, "git", "remote", "add", "origin", remote.toString());
        run(repo, "git", "push", "--quiet", "-u", "origin", "main");
        assertEquals("origin/main", git.detect(saves).upstream());
        assertEquals(GitSync.NOTHING, git.commitAndPush(saves, "DAILY", null).status());

        // nouveau fichier et fichier indexé hors du dossier : seul le dossier des sauvegardes est commité
        Files.writeString(saves.resolve("Ella.d2s"), "e1");
        Files.writeString(repo.resolve("notes.txt"), "modifié");
        run(repo, "git", "add", "notes.txt");
        r = git.commitAndPush(saves, "GAME", "");
        assertEquals(GitSync.PUSHED, r.status(), r.message());
        String files = run(repo, "git", "show", "--name-only", "--format=", "HEAD");
        assertTrue(files.contains("saves/Ella.d2s"));
        assertFalse(files.contains("notes.txt"));
        assertTrue(run(repo, "git", "status", "--porcelain").contains("M  notes.txt"));
        assertEquals(run(repo, "git", "rev-parse", "HEAD"), run(remote, "git", "rev-parse", "main"));
        assertTrue(run(repo, "git", "log", "-1", "--format=%s").startsWith("Sauvegarde D2R du "));
        assertTrue(run(repo, "git", "log", "-1", "--skip=1", "--format=%s").startsWith("Copie "));
    }

    @Test
    void buildsTheCommitMessage() {
        java.time.LocalDateTime when = java.time.LocalDateTime.of(2026, 12, 7, 22, 5, 9);
        String m = GitSync.message("Copie {trigger} du {date} à {time}", when, "DAILY");
        assertTrue(m.equals("Copie Quotidienne du 07/12/2026 à 22:05:09") || m.equals("Copie Daily du 07/12/2026 à 22:05:09"), m);
        assertTrue(GitSync.message("  ", when, "MANUAL").startsWith("Sauvegarde D2R du 07/12/2026 à 22:05:09 ("));
    }

    @Test
    void reportsFoldersOutsideARepository() throws Exception {
        assumeTrue(gitAvailable());
        Path plain = Files.createDirectories(tmp.resolve("plain"));
        // GIT_CEILING_DIRECTORIES n'est pas réglable ici : le dossier temporaire ne doit pas être dans un dépôt
        GitSync.Repo detected = git.detect(plain);
        assumeTrue(!detected.hasRepo());
        assertTrue(detected.gitFound());
        assertNull(detected.error());
        assertEquals(GitSync.ERROR, git.commitAndPush(plain, "MANUAL", null).status());
    }

    private static boolean gitAvailable() {
        try {
            return new ProcessBuilder("git", "--version").start().waitFor() == 0;
        } catch (IOException | InterruptedException e) {
            return false;
        }
    }

    private static String run(Path dir, String... cmd) throws IOException, InterruptedException {
        List<String> args = new ArrayList<>(List.of(cmd));
        Process p = new ProcessBuilder(args).directory(dir.toFile()).redirectErrorStream(true).start();
        String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (p.waitFor() != 0) {
            throw new IOException(String.join(" ", cmd) + " : " + out);
        }
        return out.strip();
    }
}
