package d2r.savemanager.backup;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Field;
import java.time.Instant;

import org.junit.jupiter.api.Test;

class BackupRunTest {

    private static final Instant DEBUT = Instant.parse("2026-12-07T10:15:30Z");

    private static BackupRun copie() {
        return new BackupRun(DEBUT, BackupRun.MANUAL, "/sauvegardes", "/copies/20261207");
    }

    @Test
    void leConstructeurRetientLeDebutLeDeclencheurEtLesDossiers() {
        BackupRun run = copie();

        assertEquals(DEBUT, run.getStartedAt());
        assertEquals("MANUAL", run.getTriggerType());
        assertEquals("/sauvegardes", run.getSourceDir());
        assertEquals("/copies/20261207", run.getTargetDir());
    }

    @Test
    void leConstructeurJpaLaisseUneCopieVide() {
        BackupRun run = new BackupRun();

        assertNull(run.getId());
        assertNull(run.getStartedAt());
        assertNull(run.getTriggerType());
        assertNull(run.getGitStatus());
    }

    @Test
    void lIdentifiantGenereParLaBaseEstRelu() throws Exception {
        BackupRun run = copie();
        Field id = BackupRun.class.getDeclaredField("id");
        id.setAccessible(true);
        id.set(run, 42L);

        assertEquals(42L, run.getId());
    }

    @Test
    void finishRetientLesCompteursEtLesNoms() {
        BackupRun run = copie();

        run.finish(1234L, true, 3, 5, 98765L, 2, "a.d2s\nb.d2i", "disque plein");

        assertEquals(1234L, run.getDurationMs());
        assertTrue(run.isCreatedFolder());
        assertEquals(3, run.getCopiedFiles());
        assertEquals(5, run.getUnchangedFiles());
        assertEquals(98765L, run.getCopiedBytes());
        assertEquals(2, run.getFailedFiles());
        assertEquals("a.d2s\nb.d2i", run.getCopiedNames());
        assertEquals("disque plein", run.getError());
    }

    @Test
    void finishSansDossierCreeNiErreur() {
        BackupRun run = copie();

        run.finish(0L, false, 0, 0, 0L, 0, null, null);

        assertFalse(run.isCreatedFolder());
        assertNull(run.getCopiedNames());
        assertNull(run.getError());
    }

    @Test
    void finishGardeUneErreurDeMilleCaracteres() {
        BackupRun run = copie();
        String erreur = "e".repeat(1000);

        run.finish(1L, false, 0, 0, 0L, 1, null, erreur);

        assertEquals(erreur, run.getError());
    }

    @Test
    void finishTronqueUneErreurAuDelaDeMilleCaracteres() {
        BackupRun run = copie();

        run.finish(1L, false, 0, 0, 0L, 1, null, "e".repeat(1000) + "x");

        assertEquals("e".repeat(1000), run.getError());
    }

    @Test
    void gitRetientLeStatutLeCommitEtLeMessage() {
        BackupRun run = copie();

        run.git(new GitSync.Result("PUSHED", "abc1234", "pas de branche distante"));

        assertEquals("PUSHED", run.getGitStatus());
        assertEquals("abc1234", run.getGitCommit());
        assertEquals("pas de branche distante", run.getGitMessage());
    }

    @Test
    void gitSansMessage() {
        BackupRun run = copie();

        run.git(new GitSync.Result("NOTHING", null, null));

        assertEquals("NOTHING", run.getGitStatus());
        assertNull(run.getGitCommit());
        assertNull(run.getGitMessage());
    }

    @Test
    void gitGardeUnMessageDeMilleCaracteres() {
        BackupRun run = copie();
        String message = "m".repeat(1000);

        run.git(new GitSync.Result("ERROR", null, message));

        assertEquals(message, run.getGitMessage());
    }

    @Test
    void gitTronqueUnMessageAuDelaDeMilleCaracteres() {
        BackupRun run = copie();

        run.git(new GitSync.Result("ERROR", null, "m".repeat(1000) + "x"));

        assertEquals("m".repeat(1000), run.getGitMessage());
    }
}
