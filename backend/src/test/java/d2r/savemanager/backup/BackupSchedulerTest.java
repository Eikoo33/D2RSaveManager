package d2r.savemanager.backup;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import java.nio.file.Path;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.slf4j.LoggerFactory;
import org.springframework.core.task.TaskRejectedException;

import ch.qos.logback.classic.Level;
import ch.qos.logback.classic.Logger;
import ch.qos.logback.classic.spi.ILoggingEvent;
import ch.qos.logback.core.read.ListAppender;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.GameProcess;

/** Déclencheurs des copies : démarrage, jeu (lancement, intervalle, fermeture) et copie quotidienne. */
class BackupSchedulerTest {

    private static final ZoneId ZONE = ZoneId.systemDefault();
    private static final Duration WAIT = Duration.ofSeconds(5);

    @TempDir
    Path tmp;

    private final ListAppender<ILoggingEvent> log = new ListAppender<>();
    private final TestClock clock = new TestClock(local(2026, 6, 15, 10, 0, 0));
    private final FakeGame game = new FakeGame();
    private AppSettings settings;
    private FakeService service;
    private BackupScheduler scheduler;

    @BeforeEach
    void attachLog() {
        log.start();
        logger().addAppender(log);
    }

    /** le constructeur d'AppSettings passe la langue courante en français */
    @AfterEach
    void tearDown() {
        if (scheduler != null) {
            scheduler.stop();
        }
        logger().detachAppender(log);
        Language.setCurrent(Language.EN);
    }

    private static Logger logger() {
        return (Logger) LoggerFactory.getLogger(BackupScheduler.class);
    }

    private static Instant local(int year, int month, int day, int hour, int minute, int second) {
        return ZonedDateTime.of(year, month, day, hour, minute, second, 0, ZONE).toInstant();
    }

    /** ordonnanceur sur des réglages posés au constructeur, avec l'horloge du test */
    private BackupScheduler create(boolean enabled, boolean onStartup, int gameInterval, String dailyTime) {
        settings = new AppSettings(tmp.resolve("saves").toString(), "fr", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, enabled, tmp.resolve("backups").toString(), onStartup, gameInterval, dailyTime,
                false, "");
        service = new FakeService(settings);
        scheduler = new BackupScheduler(settings, service, game);
        scheduler.scheduler.setClock(clock);
        return scheduler;
    }

    /** attend (au plus {@link #WAIT}) que la condition soit vraie */
    private static void await(BooleanSupplier condition) throws InterruptedException {
        long deadline = System.nanoTime() + WAIT.toNanos();
        while (!condition.getAsBoolean()) {
            if (System.nanoTime() > deadline) {
                fail("délai dépassé");
            }
            Thread.sleep(1);
        }
    }

    /** attend que l'ordonnanceur (un seul thread) ait exécuté tout ce qui était dû avant {@code delay} */
    private void drain(Duration delay) throws Exception {
        scheduler.scheduler.schedule(() -> { }, clock.instant().plus(delay)).get(WAIT.toMillis(), TimeUnit.MILLISECONDS);
    }

    private boolean logged(Level level, String message) {
        return log.list.stream().anyMatch(e -> e.getLevel() == level && e.getFormattedMessage().equals(message));
    }

    // --- démarrage et arrêt ---

    @Test
    void demarrage_copieSurUnThreadDeLOrdonnanceurEtProgrammeLaQuotidienne() throws Exception {
        create(true, true, 30, "22:00").start();

        await(() -> service.triggers.contains(BackupRun.STARTUP));
        assertEquals(List.of(BackupRun.STARTUP), service.triggers);
        assertTrue(service.threads.get(0).startsWith("backup-"), service.threads.get(0));
        assertEquals(local(2026, 6, 15, 22, 0, 0), scheduler.nextDailyAt());
    }

    @Test
    void demarrage_sansCopieSiLOptionEstDecochee() throws Exception {
        create(true, false, 30, "22:00").start();

        drain(Duration.ZERO);
        assertEquals(List.of(), service.triggers);
    }

    @Test
    void demarrage_sansCopieNiQuotidienneSiLaCopieEstInactive() throws Exception {
        create(false, true, 30, "22:00").start();

        drain(Duration.ZERO);
        assertEquals(List.of(), service.triggers);
        assertNull(scheduler.nextDailyAt());
    }

    @Test
    void arret_lOrdonnanceurRefuseEnsuiteLesTaches() {
        create(true, false, 30, "22:00").stop();

        assertThrows(TaskRejectedException.class, scheduler::rescheduleDaily);
    }

    // --- copie quotidienne ---

    @Test
    void quotidienne_prochaineCopieLeJourMemeOuLeLendemain() {
        create(true, false, 30, "22:00").rescheduleDaily();
        assertEquals(local(2026, 6, 15, 22, 0, 0), scheduler.nextDailyAt());

        clock.now = local(2026, 6, 15, 23, 0, 0);
        scheduler.rescheduleDaily();
        assertEquals(local(2026, 6, 16, 22, 0, 0), scheduler.nextDailyAt());
    }

    @Test
    void quotidienne_aucuneSansHeureOuSiLaCopieEstDesactivee() {
        create(true, false, 30, "").rescheduleDaily();
        assertNull(scheduler.nextDailyAt());

        settings.updateBackup(null, null, null, null, "22:00", null, null, null);
        scheduler.rescheduleDaily();
        assertEquals(local(2026, 6, 15, 22, 0, 0), scheduler.nextDailyAt());

        settings.updateBackup(false, null, null, null, null, null, null, null);
        scheduler.rescheduleDaily();
        assertNull(scheduler.nextDailyAt());
    }

    @Test
    void quotidienne_copieALHeureDiteEtProchaineDateRecalculee() throws Exception {
        clock.now = local(2026, 6, 15, 23, 59, 59).plusMillis(900);
        create(true, false, 30, "00:00");
        // la copie dure : l'horloge a passé minuit quand elle se termine
        service.onRun = trigger -> clock.now = local(2026, 6, 16, 0, 0, 1);

        scheduler.rescheduleDaily();
        assertEquals(local(2026, 6, 16, 0, 0, 0), scheduler.nextDailyAt());

        await(() -> local(2026, 6, 17, 0, 0, 0).equals(scheduler.nextDailyAt()));
        assertEquals(List.of(BackupRun.DAILY), service.triggers);
        assertTrue(service.threads.get(0).startsWith("backup-"), service.threads.get(0));
    }

    @Test
    void quotidienne_reprogrammerAnnuleLaPlanificationPrecedente() throws Exception {
        clock.now = local(2026, 6, 15, 23, 59, 59).plusMillis(900);
        create(true, false, 30, "00:00");
        // le thread de l'ordonnanceur est retenu : la copie de minuit ne peut pas partir avant la reprogrammation
        CountDownLatch release = new CountDownLatch(1);
        scheduler.scheduler.execute(() -> {
            try {
                release.await(WAIT.toMillis(), TimeUnit.MILLISECONDS);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        });
        scheduler.rescheduleDaily();

        settings.updateBackup(null, null, null, null, "12:00", null, null, null);
        scheduler.rescheduleDaily();
        release.countDown();

        assertEquals(local(2026, 6, 16, 12, 0, 0), scheduler.nextDailyAt());
        drain(Duration.ofMillis(200));
        assertEquals(List.of(), service.triggers);
    }

    // --- copies liées au jeu ---

    @Test
    void jeu_lancementPuisIntervallePuisFermeture() {
        Instant t0 = clock.now;
        create(true, false, 30, "22:00");
        assertNull(scheduler.nextGameAt());

        game.running = true;
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START), service.triggers);
        assertEquals(t0.plus(Duration.ofMinutes(30)), scheduler.nextGameAt());

        clock.now = t0.plus(Duration.ofMinutes(30)).minusMillis(1);
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START), service.triggers);

        clock.now = t0.plus(Duration.ofMinutes(30));
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START, BackupRun.GAME), service.triggers);
        assertEquals(t0.plus(Duration.ofMinutes(60)), scheduler.nextGameAt());

        game.running = false;
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START, BackupRun.GAME, BackupRun.GAME_STOP), service.triggers);
        assertNull(scheduler.nextGameAt());

        scheduler.gameCheck();
        assertEquals(3, service.triggers.size());
    }

    @Test
    void jeu_intervalleNulOuCopieInactive_rienEtRemiseAZero() {
        create(true, false, 30, "22:00");
        game.running = true;
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START), service.triggers);

        // intervalle nul : plus de prochaine copie, le jeu n'est plus interrogé
        settings.updateBackup(null, null, null, 0, null, null, null, null);
        assertNull(scheduler.nextGameAt());
        int checks = game.checks;
        scheduler.gameCheck();
        assertEquals(checks, game.checks);
        assertEquals(List.of(BackupRun.GAME_START), service.triggers);

        // l'état a été remis à zéro : le jeu, toujours lancé, est vu comme un nouveau lancement
        settings.updateBackup(null, null, null, 30, null, null, null, null);
        assertNull(scheduler.nextGameAt());
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START, BackupRun.GAME_START), service.triggers);

        settings.updateBackup(false, null, null, null, null, null, null, null);
        assertNull(scheduler.nextGameAt());
        scheduler.gameCheck();
        assertEquals(2, service.triggers.size());

        settings.updateBackup(true, null, null, null, null, null, null, null);
        scheduler.gameCheck();
        assertEquals(List.of(BackupRun.GAME_START, BackupRun.GAME_START, BackupRun.GAME_START), service.triggers);
    }

    @Test
    void jeu_copieDesactiveeEntreTempsPasDeCopie() {
        create(true, false, 30, "22:00");
        game.running = true;
        game.onCheck = () -> settings.updateBackup(false, null, null, null, null, null, null, null);

        scheduler.gameCheck();

        assertEquals(List.of(), service.triggers);
    }

    @Test
    void jeu_echecDeLaCopieLogueSansInterrompre() {
        create(true, false, 30, "22:00");
        service.onRun = trigger -> {
            throw new IllegalStateException("disque plein");
        };
        game.running = true;

        scheduler.gameCheck();

        assertTrue(logged(Level.ERROR, "Échec de la copie des sauvegardes (GAME_START) : disque plein"), log.list.toString());
        assertEquals(clock.now.plus(Duration.ofMinutes(30)), scheduler.nextGameAt());
    }

    @Test
    void jeu_echecDeLaDetectionLogueSansInterrompre() {
        create(true, false, 30, "22:00");
        game.onCheck = () -> {
            throw new IllegalStateException("tasklist introuvable");
        };

        scheduler.gameCheck();

        assertTrue(logged(Level.WARN, "Échec de la vérification du jeu pour les copies : tasklist introuvable"),
                log.list.toString());
        assertEquals(List.of(), service.triggers);
    }

    // --- faux ---

    /** horloge réglable par le test, dans le fuseau du système (comme les expressions cron) */
    private static final class TestClock extends Clock {
        volatile Instant now;

        TestClock(Instant now) {
            this.now = now;
        }

        @Override
        public ZoneId getZone() {
            return ZONE;
        }

        @Override
        public Clock withZone(ZoneId zone) {
            throw new UnsupportedOperationException();
        }

        @Override
        public Instant instant() {
            return now;
        }
    }

    /** jeu factice : état posé par le test, action facultative à chaque interrogation */
    private static final class FakeGame extends GameProcess {
        volatile boolean running;
        volatile Runnable onCheck = () -> { };
        int checks;

        @Override
        public boolean isRunning() {
            checks++;
            onCheck.run();
            return running;
        }
    }

    /** service factice : note les déclencheurs reçus et le thread qui l'appelle */
    private static final class FakeService extends BackupService {
        final List<String> triggers = new CopyOnWriteArrayList<>();
        final List<String> threads = new CopyOnWriteArrayList<>();
        volatile Consumer<String> onRun = trigger -> { };

        FakeService(AppSettings settings) {
            super(settings, null, null);
        }

        @Override
        public BackupRun run(String trigger) {
            onRun.accept(trigger);
            threads.add(Thread.currentThread().getName());
            triggers.add(trigger);
            return null;
        }
    }
}
