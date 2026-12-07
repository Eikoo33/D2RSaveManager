package d2r.savemanager.backup;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/**
 * Commit / push du dossier des sauvegardes : dépôt temporaire dont le remote est un dépôt nu local (jamais de
 * réseau). Ignoré si git n'est pas installé.
 */
class GitSyncTest {

    @TempDir
    Path tmp;

    private AppSettings settings;
    private GitSync git;

    @BeforeEach
    void setUp() {
        settings = new AppSettings(tmp.resolve("saves").toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        git = new GitSync("", settings);
    }

    /** le constructeur d'AppSettings change la langue courante */
    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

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

    @Test
    void usesTheConfiguredGitCommand() throws Exception {
        Path log = tmp.resolve("git.log");
        Path fake = fakeGit(log, "");
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        new GitSync(fake.toString(), settings).detect(saves);
        assertTrue(Files.exists(log), "le faux git n'a pas été appelé");
        assertTrue(Files.readString(log).contains("rev-parse --show-toplevel"));
    }

    @Test
    void everyCallAcceptsAnyOwnerAndNeverConvertsLineEnds() throws Exception {
        Path log = tmp.resolve("git.log");
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        new GitSync(fakeGit(log, "").toString(), settings).commitAndPush(saves, "MANUAL", null);
        List<String> calls = Files.readAllLines(log);
        assertTrue(calls.size() > 1, calls.toString());
        for (String call : calls) {
            assertTrue(call.startsWith("-c safe.directory=* -c core.autocrlf=false -C " + saves + " "), call);
        }
    }

    @Test
    void commitsTheFilesAsTheyAreEvenWithAutocrlf() throws Exception {
        assumeTrue(gitAvailable());
        Path repo = tmp.resolve("repo");
        run(tmp, "git", "init", "--quiet", "-b", "main", repo.toString());
        run(repo, "git", "config", "user.name", "Test");
        run(repo, "git", "config", "user.email", "test@example.invalid");
        // MinGit active autocrlf dans sa configuration système : les fichiers des sauvegardes ne doivent pas changer
        run(repo, "git", "config", "core.autocrlf", "true");
        Files.writeString(repo.resolve("notes.txt"), "init");
        run(repo, "git", "add", "notes.txt");
        run(repo, "git", "commit", "--quiet", "-m", "init");
        Path saves = Files.createDirectories(repo.resolve("saves"));
        Files.writeString(saves.resolve("notes.txt"), "ligne 1\r\nligne 2\r\n");

        assertEquals(GitSync.COMMITTED, git.commitAndPush(saves, "MANUAL", null).status());
        assertEquals("ligne 1\r\nligne 2\r\n", run(repo, "git", "cat-file", "-p", "HEAD:saves/notes.txt") + "\r\n");
    }

    @Test
    void commitsWithAFallbackIdentityWhenNoneIsConfigured() throws Exception {
        assumeTrue(gitAvailable());
        Path saves = isolatedRepo(false);
        assertEquals(GitSync.COMMITTED, isolatedGit().commitAndPush(saves, "MANUAL", null).status());
        assertEquals("D2R Save Manager <d2r-save-manager@localhost> | D2R Save Manager <d2r-save-manager@localhost>",
                run(saves, "git", "log", "-1", "--format=%an <%ae> | %cn <%ce>"));
    }

    @Test
    void keepsTheConfiguredIdentity() throws Exception {
        assumeTrue(gitAvailable());
        Path saves = isolatedRepo(true);
        assertEquals(GitSync.COMMITTED, isolatedGit().commitAndPush(saves, "MANUAL", null).status());
        assertEquals("Test <test@example.invalid> | Test <test@example.invalid>",
                run(saves, "git", "log", "-1", "--format=%an <%ae> | %cn <%ce>"));
    }

    /** git sans configuration système ni globale (celle de la machine a une identité) */
    private GitSync isolatedGit() throws IOException {
        Path global = Files.writeString(tmp.resolve("gitconfig-global"), "");
        Path home = Files.createDirectories(tmp.resolve("home"));
        return new GitSync("", settings) {
            @Override
            void environment(Map<String, String> env) {
                env.put("GIT_CONFIG_NOSYSTEM", "1");
                env.put("GIT_CONFIG_GLOBAL", global.toString());
                env.put("HOME", home.toString());
                // sans adresse devinable : sans identité, git refuse de commiter
                env.put("EMAIL", "");
            }
        };
    }

    /** dépôt avec un fichier de sauvegarde à commiter, avec ou sans identité dans sa configuration */
    private Path isolatedRepo(boolean identity) throws Exception {
        Path repo = tmp.resolve("repo");
        run(tmp, "git", "init", "--quiet", "-b", "main", repo.toString());
        if (identity) {
            run(repo, "git", "config", "user.name", "Test");
            run(repo, "git", "config", "user.email", "test@example.invalid");
        }
        Path saves = Files.createDirectories(repo.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        return saves;
    }

    @Test
    void pushesWithTheConfiguredSshKey() throws Exception {
        Path key = Files.writeString(tmp.resolve("cle d'acces"), "fausse cle");
        settings.updateBackup(null, null, null, null, null, null, null, key.toString());
        Path ssh = tmp.resolve("ssh.log");
        GitSync withKey = fake("\"push --quiet\") printf '%s\\n' \"$GIT_SSH_COMMAND\" > '" + ssh + "';;");
        assertEquals(GitSync.PUSHED, withKey.commitAndPush(saves(), BackupRun.MANUAL, null).status());
        assertEquals(List.of("ssh -i '" + tmp + "/cle d'\\''acces' -o IdentitiesOnly=yes -o BatchMode=yes"
                + " -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='" + tmp + "/known_hosts'"),
                Files.readAllLines(ssh));
    }

    @Test
    void theCacheUsesTheRealClock() {
        long before = System.currentTimeMillis();
        long now = git.now();
        assertTrue(now >= before && now <= System.currentTimeMillis(), before + " / " + now);
    }

    @Test
    void sshCommandPathsUseSlashes() {
        assertEquals("ssh -i 'C:/Users/Moi/.ssh/id_ed25519' -o IdentitiesOnly=yes -o BatchMode=yes"
                + " -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='C:/ProgramData/D2RSaveManager/known_hosts'",
                GitSync.sshCommand(Path.of("C:\\Users\\Moi\\.ssh\\id_ed25519"),
                        Path.of("C:\\ProgramData\\D2RSaveManager\\known_hosts")));
    }

    @Test
    void withoutSshKeyTheMachineSshIsUsed() throws Exception {
        assumeTrue(System.getenv("GIT_SSH_COMMAND") == null);
        Path ssh = tmp.resolve("ssh.log");
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        new GitSync(fakeGit(tmp.resolve("git.log"), "*) printf '%s\\n' \"${GIT_SSH_COMMAND-aucune}\" >> '" + ssh
                + "';;").toString(), settings).detect(saves);
        assertEquals("aucune", Files.readAllLines(ssh).get(0));
    }

    @Test
    void gitRunsWithTheCompletedEnvironment() throws Exception {
        Path mark = tmp.resolve("mark.log");
        GitSync g = new GitSync(fakeGit(log(), "*) printf '%s\\n' \"${D2R_TEST_MARK-absente}\" >> '" + mark
                + "';;").toString(), settings) {
            @Override
            void environment(Map<String, String> env) {
                env.put("D2R_TEST_MARK", "present");
            }
        };
        g.detect(saves());
        assertEquals("present", Files.readAllLines(mark).get(0));
    }

    @Test
    void aMissingSshKeyIsAnErrorWithoutRunningGit() throws Exception {
        settings.updateBackup(null, null, null, null, null, null, null, tmp.resolve("absente").toString());
        Path log = tmp.resolve("git.log");
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Language.setCurrent(Language.FR);
        GitSync.Result r = new GitSync(fakeGit(log, "").toString(), settings).commitAndPush(saves, "MANUAL", null);
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "clé SSH introuvable : " + tmp.resolve("absente")), r);
        assertFalse(Files.exists(log));
        Language.setCurrent(Language.EN);
        assertEquals("SSH key not found: " + tmp.resolve("absente"),
                new GitSync("", settings).commitAndPush(saves, "MANUAL", null).message());
    }

    // ------------------------------------------------------------------ faux git : chaque cas, sans dépôt réel

    /**
     * Réponses du faux git pour un dépôt sur {@code main} qui suit {@code origin/main}, avec une modification à
     * commiter et un commit à pousser ; les autres commandes (add, commit, push) réussissent sans rien dire.
     */
    private static final String FLOW = """
            "rev-parse --show-toplevel") echo /depot;;
            "symbolic-ref --quiet --short HEAD") echo main;;
            "rev-parse --abbrev-ref --symbolic-full-name @{u}") echo origin/main;;
            "diff --cached --quiet -- .") exit 1;;
            "config user.email") echo moi@example.invalid;;
            "rev-parse --short HEAD") echo abc1234;;
            "rev-list --count @{u}..HEAD") echo 1;;
            """;

    private Path log() {
        return tmp.resolve("git.log");
    }

    /** commandes reçues par le faux git, sans les options globales */
    private List<String> calls() throws IOException {
        if (!Files.exists(log())) {
            return List.of();
        }
        return Files.readAllLines(log()).stream().map(l -> l.replaceFirst("^(-[cC] \\S+ )+", "")).toList();
    }

    /** GitSync sur le faux git : {@code overrides} (cas du {@code case}) passent avant ceux de {@link #FLOW} */
    private GitSync fake(String... overrides) throws IOException {
        GitSync g = new GitSync(fakeGit(log(), String.join("\n", overrides) + "\n" + FLOW).toString(), settings);
        g.timeoutSeconds = 10;
        g.pushTimeoutSeconds = 10;
        return g;
    }

    private Path saves() throws IOException {
        return Files.createDirectories(tmp.resolve("saves"));
    }

    @Test
    void aMissingFolderIsNotAskedToGit() throws Exception {
        assertEquals(new GitSync.Repo(true, null, null, null, null), fake().detect(tmp.resolve("absent")));
        assertEquals(List.of(), calls());
    }

    @Test
    void gitNotFound() throws Exception {
        GitSync g = new GitSync(tmp.resolve("absent").toString(), settings);
        assertEquals(new GitSync.Repo(false, null, null, null, "git command not found"), g.detect(saves()));
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git command not found"),
                g.commitAndPush(saves(), BackupRun.MANUAL, null));
        Language.setCurrent(Language.FR);
        assertEquals("commande git introuvable", g.detect(saves()).error());
    }

    @Test
    void aFolderOutsideARepositoryIsNotAnError() throws Exception {
        GitSync g = fake("\"rev-parse --show-toplevel\") echo 'fatal: not a git repository (or any of the parent"
                + " directories): .git'; exit 128;;");
        GitSync.Repo r = g.detect(saves());
        assertEquals(new GitSync.Repo(true, null, null, null, null), r);
        assertFalse(r.hasRepo());
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "The saves folder is not in a git repository"),
                g.commitAndPush(saves(), BackupRun.MANUAL, null));
        assertEquals(List.of("rev-parse --show-toplevel", "rev-parse --show-toplevel"), calls());
    }

    @Test
    void otherDetectionErrorsAreReported() throws Exception {
        GitSync g = fake("\"rev-parse --show-toplevel\") echo 'fatal: detected dubious ownership '; exit 128;;");
        assertEquals(new GitSync.Repo(true, null, null, null, "fatal: detected dubious ownership"), g.detect(saves()));
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "fatal: detected dubious ownership"),
                g.commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    @Test
    void detectsTheBranchAndItsUpstream() throws Exception {
        GitSync.Repo r = fake().detect(saves());
        assertEquals(new GitSync.Repo(true, "/depot", "main", "origin/main", null), r);
        assertTrue(r.hasRepo());
    }

    @Test
    void detachedHeadWithoutUpstream() throws Exception {
        assertEquals(new GitSync.Repo(true, "/depot", null, null, null),
                fake("\"symbolic-ref --quiet --short HEAD\") echo main; exit 1;;",
                        "\"rev-parse --abbrev-ref --symbolic-full-name @{u}\") echo origin/main; exit 128;;")
                        .detect(saves()));
    }

    @Test
    void gitDisappearingDuringTheDetection() throws Exception {
        GitSync.Repo r = fake("\"rev-parse --show-toplevel\") rm \"$0\"; echo /depot;;").detect(saves());
        assertFalse(r.gitFound());
        assertEquals("/depot", r.repo());
        assertNull(r.branch());
        assertNull(r.upstream());
        // message de Java (« Cannot run program … »)
        assertFalse(r.error().isBlank());
    }

    @Test
    void theDetectionIsCachedThirtySecondsPerFolder() throws Exception {
        long[] clock = {1_000_000};
        GitSync g = new GitSync(fakeGit(log(), FLOW).toString(), settings) {
            @Override
            long now() {
                return clock[0];
            }
        };
        Path other = Files.createDirectories(tmp.resolve("autre"));
        GitSync.Repo first = g.detectCached(saves());
        assertEquals(new GitSync.Repo(true, "/depot", "main", "origin/main", null), first);
        int perDetection = calls().size();

        clock[0] += 29_999;
        assertSame(first, g.detectCached(saves()));
        assertEquals(perDetection, calls().size());

        clock[0] += 1;
        assertEquals(first, g.detectCached(saves()));
        assertEquals(2 * perDetection, calls().size());

        assertEquals(first, g.detectCached(other));
        assertEquals(3 * perDetection, calls().size());

        // un commit vide le cache
        g.commitAndPush(other, BackupRun.MANUAL, null);
        int afterCommit = calls().size();
        g.detectCached(other);
        assertEquals(afterCommit + perDetection, calls().size());
    }

    @Test
    void commitsAndPushes() throws Exception {
        assertEquals(new GitSync.Result(GitSync.PUSHED, "abc1234", null),
                fake().commitAndPush(saves(), BackupRun.DAILY, "Copie {trigger}"));
        List<String> calls = calls();
        assertTrue(calls.contains("commit --quiet -m Copie Daily -m D2R Save Manager (DAILY) -- ."), calls.toString());
        assertTrue(calls.contains("push --quiet"), calls.toString());
    }

    @Test
    void nothingToCommitNorToPush() throws Exception {
        assertEquals(new GitSync.Result(GitSync.NOTHING, null, null),
                fake("\"diff --cached --quiet -- .\") exit 0;;", "\"rev-list --count @{u}..HEAD\") echo 0;;")
                        .commitAndPush(saves(), BackupRun.MANUAL, null));
        assertFalse(calls().stream().anyMatch(c -> c.startsWith("commit") || c.startsWith("push")), calls().toString());
    }

    @Test
    void aCommitAlreadyOnTheUpstreamIsNotPushed() throws Exception {
        assertEquals(new GitSync.Result(GitSync.COMMITTED, "abc1234", null),
                fake("\"rev-list --count @{u}..HEAD\") echo 0;;").commitAndPush(saves(), BackupRun.MANUAL, null));
        assertFalse(calls().contains("push --quiet"));
    }

    @Test
    void withoutUpstreamTheCommitIsNotPushed() throws Exception {
        String noUpstream = "\"rev-parse --abbrev-ref --symbolic-full-name @{u}\") exit 128;;";
        assertEquals(new GitSync.Result(GitSync.COMMITTED, "abc1234", "No upstream branch: not pushed"),
                fake(noUpstream).commitAndPush(saves(), BackupRun.MANUAL, null));
        assertEquals(new GitSync.Result(GitSync.NOTHING, null, null),
                fake(noUpstream, "\"diff --cached --quiet -- .\") exit 0;;").commitAndPush(saves(), "MANUAL", null));
        assertFalse(calls().stream().anyMatch(c -> c.startsWith("rev-list") || c.startsWith("push")));
    }

    @Test
    void commitsLeftByAFailedPushArePushed() throws Exception {
        assertEquals(new GitSync.Result(GitSync.PUSHED, null, null),
                fake("\"diff --cached --quiet -- .\") exit 0;;").commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    @Test
    void pushesWhenTheCountFails() throws Exception {
        assertEquals(new GitSync.Result(GitSync.PUSHED, null, null),
                fake("\"diff --cached --quiet -- .\") exit 0;;", "\"rev-list --count @{u}..HEAD\") echo 0; exit 128;;")
                        .commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    @Test
    void aCommitWithoutHashIsStillPushed() throws Exception {
        assertEquals(new GitSync.Result(GitSync.PUSHED, null, null),
                fake("\"rev-parse --short HEAD\") echo abc1234; exit 128;;")
                        .commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    @Test
    void failuresStopAtTheFailingCommand() throws Exception {
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git add : fatal: index.lock exists"),
                fake("\"add --all -- .\") echo ' fatal: index.lock exists '; exit 128;;")
                        .commitAndPush(saves(), BackupRun.MANUAL, null));
        assertFalse(calls().stream().anyMatch(c -> c.startsWith("diff")));
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git add : code 3"),
                fake("\"add --all -- .\") exit 3;;").commitAndPush(saves(), BackupRun.MANUAL, null));
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git diff : boom"),
                fake("\"diff --cached --quiet -- .\") echo boom; exit 2;;").commitAndPush(saves(), "MANUAL", null));
        Files.delete(log());
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git commit : refus"),
                fake("\"commit \"*) echo refus; exit 1;;").commitAndPush(saves(), BackupRun.MANUAL, null));
        assertFalse(calls().stream().anyMatch(c -> c.startsWith("rev-parse --short")));
        assertEquals(new GitSync.Result(GitSync.ERROR, "abc1234", "git push : Permission denied (publickey)."),
                fake("\"push --quiet\") echo 'Permission denied (publickey).'; exit 128;;")
                        .commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    @Test
    void gitDisappearingDuringTheCommit() throws Exception {
        GitSync.Result r = fake("\"add --all -- .\") rm \"$0\";;").commitAndPush(saves(), BackupRun.MANUAL, null);
        assertEquals(GitSync.ERROR, r.status());
        assertNull(r.commit());
        assertNotNull(r.message());
    }

    @Test
    void triggerLabelsFollowTheInterfaceLanguage() {
        assertEquals(List.of("Startup", "Game launched", "During the game", "Game closed", "Daily", "Manual", "AUTRE"),
                Stream.of(BackupRun.STARTUP, BackupRun.GAME_START, BackupRun.GAME, BackupRun.GAME_STOP,
                        BackupRun.DAILY, BackupRun.MANUAL, "AUTRE").map(GitSync::triggerLabel).toList());
        Language.setCurrent(Language.FR);
        assertEquals(List.of("Démarrage", "Jeu lancé", "Pendant le jeu", "Jeu fermé", "Quotidienne", "Manuelle"),
                Stream.of(BackupRun.STARTUP, BackupRun.GAME_START, BackupRun.GAME, BackupRun.GAME_STOP,
                        BackupRun.DAILY, BackupRun.MANUAL).map(GitSync::triggerLabel).toList());
    }

    @Test
    void gitReadsNothingFromTheConsole() throws Exception {
        GitSync g = fake("\"add --all -- .\") cat > /dev/null;;");
        g.timeoutSeconds = 2;
        assertEquals(GitSync.PUSHED, g.commitAndPush(saves(), BackupRun.MANUAL, null).status());
    }

    @Test
    void aPushWithoutAnswerIsStoppedWithItsChildren() throws Exception {
        Path late = tmp.resolve("trop-tard");
        GitSync g = fake("\"push --quiet\") sh -c 'sleep 2; touch \"" + late + "\"';;");
        g.pushTimeoutSeconds = 1;
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git push: no answer after 1 s"),
                g.commitAndPush(saves(), BackupRun.MANUAL, null));
        // le processus fils de git (ssh, par exemple) est arrêté lui aussi
        Thread.sleep(3000);
        assertFalse(Files.exists(late));
    }

    @Test
    void anInterruptedCallStopsGitAndKeepsTheInterruption() throws Exception {
        GitSync g = fake("\"push --quiet\") exec sleep 30;;");
        g.pushTimeoutSeconds = 60;
        Path saves = saves();
        AtomicReference<GitSync.Result> result = new AtomicReference<>();
        AtomicBoolean interrupted = new AtomicBoolean();
        Thread t = new Thread(() -> {
            result.set(g.commitAndPush(saves, BackupRun.MANUAL, null));
            interrupted.set(Thread.currentThread().isInterrupted());
        });
        t.start();
        long deadline = System.currentTimeMillis() + 10_000;
        while (!calls().contains("push --quiet") && System.currentTimeMillis() < deadline) {
            Thread.sleep(20);
        }
        t.interrupt();
        t.join(10_000);
        assertEquals(new GitSync.Result(GitSync.ERROR, null, "git push interrompu"), result.get());
        assertTrue(interrupted.get());
    }

    @Test
    void anOutputKeptOpenByAChildIsAbandoned() throws Exception {
        GitSync g = fake("\"push --quiet\") echo perdu; sleep 3 & exit 1;;");
        g.outputSeconds = 1;
        assertEquals(new GitSync.Result(GitSync.ERROR, "abc1234", "git push : code 1"),
                g.commitAndPush(saves(), BackupRun.MANUAL, null));
    }

    /**
     * Faux git : un script qui note ses arguments (une ligne par appel) dans {@code log}, saute les options globales
     * ({@code -c …}, {@code -C …}) puis exécute {@code cases}, le corps d'un {@code case "$*" in … esac} sur la
     * commande sans ces options ({@code "push --quiet")}, par défaut : rien, code 0).
     */
    private Path fakeGit(Path log, String cases) throws IOException {
        Path script = tmp.resolve("fake-git-" + System.nanoTime());
        Files.writeString(script, "#!/bin/sh\n"
                + "printf '%s\\n' \"$*\" >> '" + log + "'\n"
                + "while [ \"$1\" = -c ] || [ \"$1\" = -C ]; do shift 2; done\n"
                + "case \"$*\" in\n" + cases + "\nesac\n");
        Files.setPosixFilePermissions(script, PosixFilePermissions.fromString("rwx------"));
        return script;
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
