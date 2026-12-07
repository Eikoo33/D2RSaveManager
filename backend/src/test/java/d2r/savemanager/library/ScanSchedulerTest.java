package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import java.nio.file.Path;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.util.List;
import java.util.Queue;
import java.util.concurrent.ConcurrentLinkedQueue;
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
import ch.qos.logback.core.AppenderBase;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/** Scans au démarrage, périodiques et en continu pendant que le jeu tourne, avec l'horloge du test. */
class ScanSchedulerTest {

    private static final Duration WAIT = Duration.ofSeconds(5);
    private static final Instant T0 = Instant.parse("2026-06-15T10:00:00Z");

    @TempDir
    Path tmp;

    private final LogCapture log = new LogCapture();
    private final TestClock clock = new TestClock(T0);
    private final FakeGame game = new FakeGame();
    private AppSettings settings;
    private FakeLibrary library;
    private ScanScheduler scheduler;

    @BeforeEach
    void attachLog() {
        log.start();
        logger().addAppender(log);
    }

    /** le constructeur d'AppSettings change la langue courante */
    @AfterEach
    void tearDown() {
        if (scheduler != null) {
            scheduler.stop();
        }
        logger().detachAppender(log);
        Language.setCurrent(Language.EN);
    }

    private static Logger logger() {
        return (Logger) LoggerFactory.getLogger(ScanScheduler.class);
    }

    /** ordonnanceur sur des réglages posés au constructeur, avec l'horloge du test */
    private ScanScheduler create(int intervalMinutes, int liveSeconds) {
        settings = new AppSettings(tmp.resolve("saves").toString(), "fr", "en", tmp.resolve("settings.json").toString(),
                intervalMinutes, "^(Mule|Toto)", liveSeconds, false, "", true, 30, "22:00", false, "");
        library = new FakeLibrary(settings);
        scheduler = new ScanScheduler(settings, library, game);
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

    /** retient les deux fils de l'ordonnanceur jusqu'au décompte du verrou rendu */
    private CountDownLatch holdThreads() throws InterruptedException {
        CountDownLatch release = new CountDownLatch(1);
        CountDownLatch started = new CountDownLatch(2);
        for (int i = 0; i < 2; i++) {
            scheduler.scheduler.execute(() -> {
                started.countDown();
                try {
                    release.await(WAIT.toMillis(), TimeUnit.MILLISECONDS);
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                }
            });
        }
        assertTrue(started.await(WAIT.toMillis(), TimeUnit.MILLISECONDS));
        return release;
    }

    /** attend que l'ordonnanceur ait exécuté ce qui était dû avant {@code delay} */
    private void drain(Duration delay) throws Exception {
        scheduler.scheduler.schedule(() -> { }, clock.instant().plus(delay)).get(WAIT.toMillis(), TimeUnit.MILLISECONDS);
    }

    private boolean logged(Level level, String message) {
        return log.list.stream().anyMatch(e -> e.getLevel() == level && e.getFormattedMessage().equals(message));
    }

    // --- démarrage et arrêt ---

    @Test
    void demarrage_scanSurUnFilDeLOrdonnanceurEtProchainScanProgramme() throws Exception {
        create(10, 2).start();

        await(() -> library.triggers.contains(ScanResult.STARTUP));
        assertEquals(List.of(ScanResult.STARTUP), library.triggers);
        assertTrue(library.threads.get(0).startsWith("scan-"), library.threads.get(0));
        assertEquals(T0.plus(Duration.ofMinutes(10)), scheduler.nextRun());
    }

    @Test
    void demarrage_echecDuScanJournaliseSansInterrompre() throws Exception {
        create(10, 2);
        library.onRefresh = trigger -> {
            throw new IllegalStateException("disque débranché");
        };

        scheduler.start();

        await(() -> logged(Level.ERROR, "Échec du scan STARTUP : disque débranché"));
        assertEquals(T0.plus(Duration.ofMinutes(10)), scheduler.nextRun());
    }

    @Test
    void arret_lOrdonnanceurRefuseEnsuiteLesTaches() {
        create(10, 2).stop();

        assertThrows(TaskRejectedException.class, scheduler::reschedule);
    }

    // --- scan périodique ---

    @Test
    void periodique_scanALEcheanceEtProchaineDateRecalculee() throws Exception {
        create(1, 0);
        // la planification lit l'horloge deux fois : échéance (T0 + 1 min), puis délai avant elle (nul)
        clock.nextReads(T0, T0.plus(Duration.ofMinutes(1)));

        scheduler.reschedule();

        // échéance T0 + 1 min, puis prochaine échéance une minute après le scan
        await(() -> T0.plus(Duration.ofMinutes(2)).equals(scheduler.nextRun()));
        assertEquals(List.of(ScanResult.SCHEDULED), library.triggers);
        assertTrue(library.threads.get(0).startsWith("scan-"), library.threads.get(0));
    }

    @Test
    void periodique_desactiveAZero() {
        create(0, 0).reschedule();

        assertNull(scheduler.nextRun());
        assertTrue(logged(Level.INFO, "Scan automatique désactivé"), log.list.toString());
    }

    @Test
    void periodique_reprogrammerAnnuleLaPlanificationPrecedente() throws Exception {
        create(1, 0);
        CountDownLatch release = holdThreads();
        clock.nextReads(T0, T0.plus(Duration.ofMinutes(1)));
        // échu tout de suite, mais les fils sont retenus
        scheduler.reschedule();

        settings.update(null, null, null, 0, null, null);
        scheduler.reschedule();
        release.countDown();

        assertNull(scheduler.nextRun());
        drain(Duration.ofMillis(200));
        assertEquals(List.of(), library.triggers);
    }

    // --- scan en continu ---

    @Test
    void continu_rienTantQueLeJeuNeTournePas() {
        create(10, 2);

        scheduler.liveCheck();

        assertFalse(scheduler.isLive());
        assertEquals(List.of(), library.liveTriggers);
    }

    @Test
    void continu_lancementPuisScansPuisFermeture() {
        create(10, 2);
        game.running = true;

        scheduler.liveCheck();
        assertTrue(scheduler.isLive());
        assertEquals(List.of(ScanResult.LIVE), library.liveTriggers);
        scheduler.liveCheck();
        assertEquals(List.of(ScanResult.LIVE, ScanResult.LIVE), library.liveTriggers);
        assertEquals(1, log.list.stream().filter(e -> e.getFormattedMessage().startsWith("Jeu lancé")).count());

        game.running = false;
        scheduler.liveCheck();
        assertFalse(scheduler.isLive());
        assertEquals(2, library.liveTriggers.size());
        assertTrue(logged(Level.INFO, "Jeu fermé : retour au scan périodique"), log.list.toString());
    }

    @Test
    void continu_delaiDuReglageDansLeJournal() {
        create(10, 2).rescheduleLive();
        game.running = true;

        scheduler.liveCheck();

        assertTrue(logged(Level.INFO, "Jeu lancé : scan en continu des sauvegardes (toutes les 2 s)"),
                log.list.toString());
    }

    @Test
    void continu_echecJournaliseSansInterrompre() {
        create(10, 2);
        game.onCheck = () -> {
            throw new IllegalStateException("tasklist introuvable");
        };

        scheduler.liveCheck();

        assertTrue(logged(Level.WARN, "Échec du scan en continu : tasklist introuvable"), log.list.toString());
        assertFalse(scheduler.isLive());
    }

    @Test
    void continu_verificationALEcheanceDuDelai() throws Exception {
        create(10, 2);
        game.running = true;
        clock.nextReads(T0, T0.plus(Duration.ofSeconds(2)));

        scheduler.rescheduleLive();

        await(() -> library.liveTriggers.contains(ScanResult.LIVE));
        assertTrue(scheduler.isLive());
    }

    @Test
    void continu_desactiveAZero() {
        create(10, 0).rescheduleLive();

        assertFalse(scheduler.isLive());
        assertTrue(logged(Level.INFO, "Scan en continu désactivé"), log.list.toString());
    }

    @Test
    void continu_desactiverEnCoursDeJeuRepasseAuScanPeriodique() {
        create(10, 2);
        game.running = true;
        scheduler.liveCheck();
        assertTrue(scheduler.isLive());

        settings.update(null, null, null, null, null, 0);
        scheduler.rescheduleLive();

        assertFalse(scheduler.isLive());
    }

    @Test
    void continu_reprogrammerAnnuleLaPlanificationPrecedente() throws Exception {
        create(10, 2);
        game.running = true;
        CountDownLatch release = holdThreads();
        clock.nextReads(T0, T0.plus(Duration.ofSeconds(2)));
        // échu tout de suite, mais les fils sont retenus
        scheduler.rescheduleLive();

        settings.update(null, null, null, null, null, 0);
        scheduler.rescheduleLive();
        release.countDown();

        drain(Duration.ofMillis(200));
        assertEquals(0, game.checks);
        assertEquals(List.of(), library.liveTriggers);
    }

    // --- faux ---

    /** journal capturé : les fils de l'ordonnanceur y écrivent pendant que le test le lit */
    private static final class LogCapture extends AppenderBase<ILoggingEvent> {
        final List<ILoggingEvent> list = new CopyOnWriteArrayList<>();

        @Override
        protected void append(ILoggingEvent event) {
            list.add(event);
        }
    }

    /** horloge réglable : rend d'abord les instants prévus par le test, lecture par lecture, puis le dernier */
    private static final class TestClock extends Clock {
        private final Queue<Instant> reads = new ConcurrentLinkedQueue<>();
        private volatile Instant now;

        TestClock(Instant now) {
            this.now = now;
        }

        void nextReads(Instant... instants) {
            reads.addAll(List.of(instants));
        }

        @Override
        public ZoneId getZone() {
            return ZoneId.of("UTC");
        }

        @Override
        public Clock withZone(ZoneId zone) {
            throw new UnsupportedOperationException();
        }

        @Override
        public Instant instant() {
            Instant next = reads.poll();
            if (next != null) {
                now = next;
            }
            return now;
        }
    }

    /** jeu factice : état posé par le test, action facultative à chaque interrogation */
    private static final class FakeGame extends GameProcess {
        volatile boolean running;
        volatile Runnable onCheck = () -> { };
        volatile int checks;

        @Override
        public boolean isRunning() {
            checks++;
            onCheck.run();
            return running;
        }
    }

    /** bibliothèque factice : note les scans demandés et le fil qui les demande */
    private static final class FakeLibrary extends SaveLibrary {
        final List<String> triggers = new CopyOnWriteArrayList<>();
        final List<String> liveTriggers = new CopyOnWriteArrayList<>();
        final List<String> threads = new CopyOnWriteArrayList<>();
        volatile Consumer<String> onRefresh = trigger -> { };

        FakeLibrary(AppSettings settings) {
            super(settings, null, null, null, null, List.of());
        }

        @Override
        public synchronized void refresh(String trigger) {
            onRefresh.accept(trigger);
            threads.add(Thread.currentThread().getName());
            triggers.add(trigger);
        }

        @Override
        public synchronized boolean refreshIfChanged(String trigger) {
            liveTriggers.add(trigger);
            return true;
        }
    }
}
