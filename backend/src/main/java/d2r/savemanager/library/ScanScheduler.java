package d2r.savemanager.library;

import java.time.Duration;
import java.time.Instant;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.context.event.ApplicationReadyEvent;
import org.springframework.context.event.EventListener;
import org.springframework.scheduling.concurrent.ThreadPoolTaskScheduler;
import org.springframework.stereotype.Component;

import d2r.savemanager.config.AppSettings;
import jakarta.annotation.PreDestroy;

/**
 * Scan des sauvegardes au démarrage puis à intervalle régulier (réglage {@code scanIntervalMinutes},
 * 0 = désactivé). L'intervalle peut être changé à chaud depuis l'écran des réglages.
 *
 * <p>Pendant que le jeu tourne, un scan en continu vérifie les sauvegardes toutes les {@code liveScanSeconds}
 * secondes (réglage, 2 par défaut, 0 = désactivé) : une sauvegarde écrite par le jeu est prise en compte aussitôt.
 * Seule la date et la taille des fichiers sont lues tant que rien ne change. Ce délai peut aussi être changé à chaud.
 */
@Component
public class ScanScheduler {

    private static final Logger LOG = LoggerFactory.getLogger(ScanScheduler.class);

    private final AppSettings settings;
    private final SaveLibrary library;
    private final GameProcess game;
    private ScheduledFuture<?> liveTask;
    private int liveSeconds;
    /** vrai pendant que le scan en continu est actif (jeu lancé) */
    private volatile boolean live;
    /** package-private : les tests y posent leur horloge */
    final ThreadPoolTaskScheduler scheduler = new ThreadPoolTaskScheduler();
    private ScheduledFuture<?> task;
    private volatile Instant nextRun;

    public ScanScheduler(AppSettings settings, SaveLibrary library, GameProcess game) {
        this.settings = settings;
        this.library = library;
        this.game = game;
        // deux fils : le scan en continu ne reste pas bloqué derrière un scan périodique
        scheduler.setPoolSize(2);
        scheduler.setThreadNamePrefix("scan-");
        scheduler.initialize();
    }

    @EventListener(ApplicationReadyEvent.class)
    public void start() {
        scheduler.execute(() -> run(ScanResult.STARTUP));
        reschedule();
        rescheduleLive();
    }

    /** (Re)programme le scan en continu selon le réglage courant. */
    public synchronized void rescheduleLive() {
        if (liveTask != null) {
            liveTask.cancel(false);
            liveTask = null;
        }
        liveSeconds = settings.liveScanSeconds();
        if (liveSeconds <= 0) {
            live = false;
            LOG.info("Scan en continu désactivé");
            return;
        }
        Duration every = Duration.ofSeconds(liveSeconds);
        liveTask = scheduler.scheduleWithFixedDelay(this::liveCheck, scheduler.getClock().instant().plus(every), every);
    }

    /** Scan en continu : seulement si le jeu tourne, et seulement si une sauvegarde a changé. */
    void liveCheck() {
        try {
            boolean running = game.isRunning();
            if (running != live) {
                live = running;
                LOG.info(running ? "Jeu lancé : scan en continu des sauvegardes (toutes les {} s)"
                        : "Jeu fermé : retour au scan périodique", liveSeconds);
            }
            if (running) {
                library.refreshIfChanged(ScanResult.LIVE);
            }
        } catch (RuntimeException e) {
            LOG.warn("Échec du scan en continu : {}", e.getMessage());
        }
    }

    /** Vrai pendant que le scan en continu est actif (jeu lancé). */
    public boolean isLive() {
        return live;
    }

    /** (Re)programme le scan périodique selon le réglage courant. */
    public synchronized void reschedule() {
        if (task != null) {
            task.cancel(false);
            task = null;
        }
        int minutes = settings.scanIntervalMinutes();
        if (minutes <= 0) {
            nextRun = null;
            LOG.info("Scan automatique désactivé");
            return;
        }
        Duration interval = Duration.ofMinutes(minutes);
        nextRun = scheduler.getClock().instant().plus(interval);
        task = scheduler.scheduleWithFixedDelay(() -> {
            run(ScanResult.SCHEDULED);
            nextRun = scheduler.getClock().instant().plus(interval);
        }, nextRun, interval);
        LOG.info("Scan automatique toutes les {} min", minutes);
    }

    private void run(String trigger) {
        try {
            library.refresh(trigger);
        } catch (RuntimeException e) {
            LOG.error("Échec du scan {} : {}", trigger, e.getMessage(), e);
        }
    }

    /** Date du prochain scan automatique, ou null s'il est désactivé. */
    public Instant nextRun() {
        return nextRun;
    }

    @PreDestroy
    public void stop() {
        scheduler.shutdown();
    }
}
