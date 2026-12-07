package d2r.savemanager.backup;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.lang.reflect.Field;
import java.lang.reflect.Proxy;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.nio.file.attribute.PosixFilePermissions;
import java.time.Instant;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.function.Function;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.slf4j.LoggerFactory;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageImpl;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;

import ch.qos.logback.classic.Level;
import ch.qos.logback.classic.Logger;
import ch.qos.logback.classic.spi.ILoggingEvent;
import ch.qos.logback.core.read.ListAppender;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/** Copie des sauvegardes : dossier daté, copie des seuls fichiers nouveaux ou modifiés, rien de supprimé. */
class BackupServiceTest {

    @TempDir
    Path tmp;

    private final ListAppender<ILoggingEvent> log = new ListAppender<>();
    /** appels reçus par le dépôt factice */
    private final List<Long> deletedUpTo = new ArrayList<>();
    private final List<Object> pageRequests = new ArrayList<>();
    /** ce que renvoient findAll(Pageable) et findTopByOrderByIdDesc */
    private Page<BackupRun> page;
    private Optional<BackupRun> top = Optional.empty();
    /** appelé par save avant de renvoyer l'entité (id posé, état du service noté…) */
    private Function<BackupRun, BackupRun> onSave = r -> r;
    private int saveCalls;

    @BeforeEach
    void attachLog() {
        log.start();
        logger().addAppender(log);
    }

    /** le constructeur d'AppSettings passe la langue courante en français */
    @AfterEach
    void tearDown() {
        logger().detachAppender(log);
        Language.setCurrent(Language.EN);
    }

    private static Logger logger() {
        return (Logger) LoggerFactory.getLogger(BackupService.class);
    }

    private AppSettings settings(Path saves) {
        return new AppSettings(saves.toString(), "fr", "en", tmp.resolve("settings.json").toString(), 10,
                "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
    }

    /** réglages posés au constructeur (sans contrôle du dossier cible), copie automatique et git activés */
    private AppSettings settingsWithGit(Path saves, Path backups) {
        return new AppSettings(saves.toString(), "fr", "en", tmp.resolve("settings.json").toString(), 10,
                "^(Mule|Toto)", 2, true, backups.toString(), true, 30, "22:00", true, "Copie {trigger}");
    }

    /** dépôt factice : save passe par {@link #onSave}, deleteUpTo, findAll et findTopByOrderByIdDesc sont notés */
    private BackupRunRepository repo() {
        return (BackupRunRepository) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[] {BackupRunRepository.class}, (proxy, method, args) -> switch (method.getName()) {
                    case "save" -> {
                        saveCalls++;
                        yield onSave.apply((BackupRun) args[0]);
                    }
                    case "deleteUpTo" -> {
                        deletedUpTo.add((Long) args[0]);
                        yield 0;
                    }
                    case "findAll" -> {
                        pageRequests.add(args[0]);
                        yield page;
                    }
                    case "findTopByOrderByIdDesc" -> top;
                    default -> throw new UnsupportedOperationException(method.getName());
                });
    }

    /** GitSync factice : renvoie un résultat connu et note ses arguments */
    private static final class FakeGit extends GitSync {
        private final GitSync.Result result;
        final List<String> calls = new ArrayList<>();

        FakeGit(AppSettings settings, GitSync.Result result) {
            super("", settings);
            this.result = result;
        }

        @Override
        public Result commitAndPush(Path dir, String trigger, String messageTemplate) {
            calls.add(dir + "|" + trigger + "|" + messageTemplate);
            return result;
        }
    }

    private static Path day(Path backups) {
        return backups.resolve(LocalDate.now().format(DateTimeFormatter.BASIC_ISO_DATE));
    }

    private static void setId(BackupRun run, long id) {
        try {
            Field f = BackupRun.class.getDeclaredField("id");
            f.setAccessible(true);
            f.set(run, id);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    private List<String> messages(Level level) {
        return log.list.stream().filter(e -> e.getLevel() == level).map(ILoggingEvent::getFormattedMessage).toList();
    }

    @Test
    void copiesOnlyNewOrModifiedFiles() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Files.createDirectories(saves.resolve("Archive"));
        Files.writeString(saves.resolve("Archive/MuleA.d2s"), "mule");
        Files.createDirectories(saves.resolve(".git"));
        Files.writeString(saves.resolve(".git/HEAD"), "ref");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));

        Path day = day(backups);
        BackupRun first = service.run(BackupRun.MANUAL);
        assertNull(first.getError());
        assertTrue(first.isCreatedFolder());
        assertEquals(2, first.getCopiedFiles());
        assertEquals(6, first.getCopiedBytes());
        assertEquals(0, first.getFailedFiles());
        // durée en millisecondes : positive et petite
        assertTrue(first.getDurationMs() >= 0 && first.getDurationMs() < 60_000, "durée : " + first.getDurationMs());
        assertEquals("v1", Files.readString(day.resolve("Azula.d2s")));
        assertEquals("mule", Files.readString(day.resolve("Archive/MuleA.d2s")));
        assertFalse(Files.exists(day.resolve(".git")));
        assertTrue(messages(Level.INFO).contains("Copie des sauvegardes (MANUAL) vers " + day
                + " : 2 fichier(s) copié(s), 0 inchangé(s)"));
        assertTrue(messages(Level.WARN).isEmpty());

        BackupRun second = service.run(BackupRun.MANUAL);
        assertFalse(second.isCreatedFolder());
        assertEquals(0, second.getCopiedFiles());
        assertEquals(2, second.getUnchangedFiles());
        assertEquals(0, second.getCopiedBytes());
        // rien de copié : pas de liste de noms
        assertNull(second.getCopiedNames());

        Files.writeString(saves.resolve("Azula.d2s"), "v2 plus long");
        Files.setLastModifiedTime(saves.resolve("Azula.d2s"), FileTime.fromMillis(System.currentTimeMillis() + 5000));
        Files.delete(saves.resolve("Archive/MuleA.d2s"));
        BackupRun third = service.run(BackupRun.GAME);
        assertEquals(1, third.getCopiedFiles());
        assertEquals("Azula.d2s", third.getCopiedNames());
        assertArrayEquals("v2 plus long".getBytes(), Files.readAllBytes(day.resolve("Azula.d2s")));
        // un fichier disparu des sauvegardes reste dans la copie
        assertTrue(Files.exists(day.resolve("Archive/MuleA.d2s")));
        // git inactif : pas de statut git
        assertNull(third.getGitStatus());
    }

    @Test
    void windowsPathUnderWsl() {
        // hors de Windows (WSL), un chemin Windows désigne le lecteur monté sous /mnt
        if (System.getProperty("os.name").toLowerCase().contains("win")) {
            return;
        }
        assertEquals(Path.of("/mnt/f/OneDrive/D2_Save_ALL/RotW"), AppSettings.localPath("F:\\OneDrive\\D2_Save_ALL\\RotW"));
        assertEquals(Path.of("/mnt/d/Saves"), AppSettings.localPath(" d:/Saves "));
        assertEquals(Path.of("/mnt/c"), AppSettings.localPath("C:"));
        assertEquals(Path.of("/tmp/x"), AppSettings.localPath("/tmp/x"));
    }

    @Test
    void rejectsTargetInsideSaves() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = settings(saves);
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(true, saves.resolve("copies").toString(), null, null, null, null,
                        null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(true, "", null, null, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(null, null, null, null, "25:00", null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(null, null, null, null, null, null, "deux\nlignes", null));
        settings.updateBackup(false, "", null, 0, "", true, "  Copie du {date}  ", null);
        assertFalse(settings.backup().active());
        assertNull(settings.backup().daily());
        assertEquals("Copie du {date}", settings.backup().gitMessage());
        // git suit la case de la copie automatique
        assertFalse(settings.backup().gitActive());
        settings.updateBackup(null, null, null, null, null, null, "", null);
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, settings.backup().gitMessage());
    }

    @Test
    void runWithoutTargetFolderIsRefused() {
        // dossier des sauvegardes absent : si le refus manquait (mutant), la copie s'arrêterait sur « introuvable »
        // au lieu de créer AAAAMMJJ dans le dossier courant (un dossier cible vide est lu comme le dossier courant)
        Path saves = tmp.resolve("absent");
        AppSettings settings = settings(saves);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        IllegalArgumentException e = assertThrows(IllegalArgumentException.class,
                () -> service.run(BackupRun.MANUAL));
        assertEquals("Aucun dossier de copie n'est configuré", e.getMessage());
        // dossier blanc : même refus
        AppSettings blank = new AppSettings(saves.toString(), "fr", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "   ", true, 30, "22:00", false, "");
        BackupService other = new BackupService(blank, repo(), new GitSync("", blank));
        assertThrows(IllegalArgumentException.class, () -> other.run(BackupRun.MANUAL));
        assertEquals(0, saveCalls);
        assertNull(service.lastRunAt());
    }

    @Test
    void missingSavesFolderIsRecordedWithoutGit() {
        Path saves = tmp.resolve("absent");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settingsWithGit(saves, backups);
        FakeGit git = new FakeGit(settings, new GitSync.Result(GitSync.PUSHED, "abc1234", "ok"));
        BackupService service = new BackupService(settings, repo(), git);

        BackupRun run = service.run(BackupRun.DAILY);
        Path source = saves.toAbsolutePath().normalize();
        assertEquals("Dossier des sauvegardes introuvable : " + source, run.getError());
        assertEquals(1, saveCalls);
        assertFalse(Files.exists(backups));
        // pas de dossier des sauvegardes : pas de commit
        assertTrue(git.calls.isEmpty());
        assertNull(run.getGitStatus());
        assertEquals(List.of("Copie des sauvegardes (DAILY) vers " + day(backups) + " : " + run.getError()),
                messages(Level.WARN));
        assertTrue(messages(Level.INFO).isEmpty());
    }

    @Test
    void targetInsideSavesIsRecordedAndGitStillRuns() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path backups = saves.resolve("copies");
        AppSettings settings = settingsWithGit(saves, backups);
        FakeGit git = new FakeGit(settings, new GitSync.Result(GitSync.PUSHED, "abc1234", "poussé"));
        BackupService service = new BackupService(settings, repo(), git);

        BackupRun run = service.run(BackupRun.GAME);
        assertEquals("Le dossier des copies est dans le dossier des sauvegardes", run.getError());
        assertFalse(Files.exists(backups));
        // le commit est fait même si la copie a échoué
        assertEquals(List.of(saves.toAbsolutePath().normalize() + "|GAME|Copie {trigger}"), git.calls);
        assertEquals(GitSync.PUSHED, run.getGitStatus());
        assertEquals("abc1234", run.getGitCommit());
        assertEquals("poussé", run.getGitMessage());
        assertEquals(List.of("Git (GAME) : PUSHED abc1234"), messages(Level.INFO));
    }

    @Test
    void gitResultIsRecordedAndLogged() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Path backups = tmp.resolve("backups");
        AppSettings settings = settingsWithGit(saves, backups);

        BackupRun nothing = new BackupService(settings, repo(),
                new FakeGit(settings, new GitSync.Result(GitSync.NOTHING, null, "rien"))).run(BackupRun.MANUAL);
        assertEquals(GitSync.NOTHING, nothing.getGitStatus());
        assertNull(nothing.getGitCommit());
        assertTrue(messages(Level.INFO).contains("Git (MANUAL) : NOTHING"));
        assertTrue(messages(Level.WARN).isEmpty());

        log.list.clear();
        BackupRun failed = new BackupService(settings, repo(),
                new FakeGit(settings, new GitSync.Result(GitSync.ERROR, null, "push refusé"))).run(BackupRun.MANUAL);
        assertEquals(GitSync.ERROR, failed.getGitStatus());
        assertEquals("push refusé", failed.getGitMessage());
        // une erreur git ne fait pas échouer la copie
        assertNull(failed.getError());
        assertEquals(List.of("Git (MANUAL) : push refusé"), messages(Level.WARN));
        assertFalse(messages(Level.INFO).stream().anyMatch(m -> m.startsWith("Git")));
    }

    @Test
    void runningStateAndLastRun() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = settings(saves);
        settings.updateBackup(true, tmp.resolve("backups").toString(), null, null, null, null, null, null);
        List<Boolean> runningDuringSave = new ArrayList<>();
        BackupService[] service = new BackupService[1];
        onSave = r -> {
            runningDuringSave.add(service[0].isRunning());
            return r;
        };
        service[0] = new BackupService(settings, repo(), new GitSync("", settings));
        assertFalse(service[0].isRunning());
        assertNull(service[0].lastRunAt());

        Instant before = Instant.now();
        BackupRun run = service[0].run(BackupRun.STARTUP);
        assertEquals(List.of(true), runningDuringSave);
        assertFalse(service[0].isRunning());
        assertNotNull(run.getStartedAt());
        assertFalse(run.getStartedAt().isBefore(before));
        assertEquals(run.getStartedAt(), service[0].lastRunAt());
    }

    @Test
    void historyAndLastComeFromRepository() {
        AppSettings settings = settings(tmp.resolve("saves"));
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        BackupRun known = new BackupRun(Instant.EPOCH, BackupRun.MANUAL, "a", "b");
        page = new PageImpl<>(List.of(known));

        assertSame(page, service.history(2, 25));
        // de la plus récente à la plus ancienne
        assertEquals(List.of(PageRequest.of(2, 25, Sort.by(Sort.Direction.DESC, "id"))), pageRequests);

        assertNull(service.last());
        top = Optional.of(known);
        assertSame(known, service.last());
    }

    @Test
    void keepsOnlyTheLast500Runs() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = settings(saves);
        settings.updateBackup(true, tmp.resolve("backups").toString(), null, null, null, null, null, null);
        long[] nextId = {500};
        onSave = r -> {
            setId(r, nextId[0]++);
            return r;
        };
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));

        assertEquals(500L, service.run(BackupRun.MANUAL).getId());
        assertTrue(deletedUpTo.isEmpty());
        assertEquals(501L, service.run(BackupRun.MANUAL).getId());
        assertEquals(List.of(1L), deletedUpTo);
    }

    @Test
    void modificationDateToleranceIsUnderOneSecond() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Path file = Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        service.run(BackupRun.MANUAL);
        Path copy = day(backups).resolve("Azula.d2s");
        long source = Files.getLastModifiedTime(file).toMillis();

        Files.setLastModifiedTime(copy, FileTime.fromMillis(source + 999));
        BackupRun within = service.run(BackupRun.MANUAL);
        assertEquals(1, within.getUnchangedFiles());
        assertEquals(0, within.getCopiedFiles());

        Files.setLastModifiedTime(copy, FileTime.fromMillis(source - 1000));
        BackupRun beyond = service.run(BackupRun.MANUAL);
        assertEquals(0, beyond.getUnchangedFiles());
        assertEquals(1, beyond.getCopiedFiles());
        // la copie reprend la date de la sauvegarde
        assertEquals(source, Files.getLastModifiedTime(copy).toMillis());
    }

    @Test
    void copiedNamesAreCutAround3900Characters() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        // 47 noms de 82 caractères séparés par un saut de ligne : exactement 3900 caractères
        for (int i = 0; i < 48; i++) {
            Files.writeString(saves.resolve(String.format("%02d", i) + "x".repeat(80)), "");
        }
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);

        BackupRun run = new BackupService(settings, repo(), new GitSync("", settings)).run(BackupRun.MANUAL);
        assertEquals(48, run.getCopiedFiles());
        String names = run.getCopiedNames();
        assertTrue(names.endsWith("\n…"), names.substring(names.length() - 20));
        assertEquals(3900 + 2, names.length());
        assertEquals(47 + 1, names.split("\n").length);
    }

    @Test
    void symbolicLinksAreIgnored() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Path outside = Files.writeString(tmp.resolve("ailleurs.d2s"), "lien");
        try {
            Files.createSymbolicLink(saves.resolve("Lien.d2s"), outside);
        } catch (UnsupportedOperationException | IOException e) {
            assumeTrue(false, "liens symboliques indisponibles");
        }
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);

        BackupRun run = new BackupService(settings, repo(), new GitSync("", settings)).run(BackupRun.MANUAL);
        assertNull(run.getError());
        assertEquals(0, run.getCopiedFiles());
        assertEquals(0, run.getUnchangedFiles());
        assertFalse(Files.exists(day(backups).resolve("Lien.d2s"), java.nio.file.LinkOption.NOFOLLOW_LINKS));
    }

    @Test
    void failedCopiesAreCountedWithFirstErrorOnly() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("A.d2s"), "a");
        Files.writeString(saves.resolve("B.d2s"), "b");
        Files.writeString(saves.resolve("C.d2s"), "c");
        Path backups = tmp.resolve("backups");
        // à la place de A.d2s et B.d2s dans la copie : un dossier non vide, que la copie ne peut pas remplacer
        Files.createDirectories(day(backups).resolve("A.d2s/x"));
        Files.createDirectories(day(backups).resolve("B.d2s/x"));
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);

        BackupRun run = new BackupService(settings, repo(), new GitSync("", settings)).run(BackupRun.MANUAL);
        assertEquals(2, run.getFailedFiles());
        assertEquals(1, run.getCopiedFiles());
        assertEquals("C.d2s", run.getCopiedNames());
        assertEquals("c", Files.readString(day(backups).resolve("C.d2s")));
        // seule la première erreur est gardée : « <fichier> : <message> »
        String error = run.getError();
        assertTrue(error.startsWith("A.d2s : ") || error.startsWith("B.d2s : "), error);
        assertFalse(error.contains("B.d2s : ") && error.contains("A.d2s : "), error);
        assertFalse(error.contains("Exception"), error);
        assertEquals(List.of("Copie des sauvegardes (MANUAL) vers " + day(backups) + " : " + error),
                messages(Level.WARN));
        // pas de fichier temporaire laissé dans la copie
        assertFalse(Files.exists(day(backups).resolve("A.d2s.d2rtmp")));
        assertFalse(Files.exists(day(backups).resolve("B.d2s.d2rtmp")));
    }

    @Test
    void failedPlainMoveRemovesTemporaryFile() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path backups = tmp.resolve("backups");
        // la copie ne peut pas remplacer un dossier non vide, même sans déplacement atomique
        Files.createDirectories(day(backups).resolve("Azula.d2s/x"));
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        service.atomicMove = (from, to) -> {
            throw new AtomicMoveNotSupportedException(from.toString(), to.toString(), "pas de déplacement atomique");
        };

        BackupRun run = service.run(BackupRun.MANUAL);
        assertEquals(1, run.getFailedFiles());
        // temporaire supprimé : la raison n'en dit rien de plus
        assertEquals("Azula.d2s : " + day(backups).resolve("Azula.d2s"), run.getError());
        assertFalse(Files.exists(day(backups).resolve("Azula.d2s.d2rtmp")));
    }

    @Test
    void undeletableTemporaryFileIsAddedToTheError() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        Path temporary = day(backups).resolve("Azula.d2s.d2rtmp");
        // le déplacement échoue et laisse à la place du temporaire un dossier non vide, impossible à supprimer
        service.atomicMove = (from, to) -> {
            Files.delete(from);
            Files.createDirectories(from.resolve("x"));
            throw new IOException("déplacement refusé");
        };

        BackupRun run = service.run(BackupRun.MANUAL);
        assertEquals(1, run.getFailedFiles());
        assertEquals(0, run.getCopiedFiles());
        // l'erreur d'origine est gardée, l'échec de la suppression s'y ajoute
        assertEquals("Azula.d2s : déplacement refusé ; fichier temporaire non supprimé : Azula.d2s.d2rtmp ("
                + temporary + ")", run.getError());
        assertTrue(Files.isDirectory(temporary));
    }

    @Test
    void unreadableFolderIsCountedAsFailure() throws Exception {
        assumeTrue(tmp.getFileSystem().supportedFileAttributeViews().contains("posix"));
        assumeTrue(!"root".equals(System.getProperty("user.name")));
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path locked = Files.createDirectories(saves.resolve("Verrou"));
        Files.writeString(locked.resolve("Mule.d2s"), "m");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        Files.setPosixFilePermissions(locked, PosixFilePermissions.fromString("---------"));
        try {
            BackupRun run = new BackupService(settings, repo(), new GitSync("", settings)).run(BackupRun.MANUAL);
            assertEquals(1, run.getFailedFiles());
            assertEquals(1, run.getCopiedFiles());
            assertEquals("Verrou : " + locked, run.getError());
        } finally {
            // rend les droits pour que @TempDir puisse tout supprimer
            Files.setPosixFilePermissions(locked, PosixFilePermissions.fromString("rwx------"));
        }
    }

    @Test
    void fallsBackToPlainMoveWhenAtomicMoveIsNotSupported() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        BackupService service = new BackupService(settings, repo(), new GitSync("", settings));
        // système de fichiers sans déplacement atomique
        service.atomicMove = (from, to) -> {
            throw new AtomicMoveNotSupportedException(from.toString(), to.toString(), "pas de déplacement atomique");
        };

        BackupRun run = service.run(BackupRun.MANUAL);
        assertNull(run.getError());
        assertEquals(1, run.getCopiedFiles());
        assertEquals("v1", Files.readString(day(backups).resolve("Azula.d2s")));
        assertFalse(Files.exists(day(backups).resolve("Azula.d2s.d2rtmp")));
    }

    @Test
    void errorMessageFallsBackToExceptionName() {
        assertEquals("disque plein", BackupService.message(new IOException("disque plein")));
        assertEquals("java.lang.IllegalStateException", BackupService.message(new IllegalStateException()));
    }
}
