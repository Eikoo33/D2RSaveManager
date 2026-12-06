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
 */
@Component
public class ScanScheduler {

    private static final Logger LOG = LoggerFactory.getLogger(ScanScheduler.class);

    private final AppSettings settings;
    private final SaveLibrary library;
    private final ThreadPoolTaskScheduler scheduler = new ThreadPoolTaskScheduler();
    private ScheduledFuture<?> task;
    private volatile Instant nextRun;

    public ScanScheduler(AppSettings settings, SaveLibrary library) {
        this.settings = settings;
        this.library = library;
        scheduler.setPoolSize(1);
        scheduler.setThreadNamePrefix("scan-");
        scheduler.initialize();
    }

    @EventListener(ApplicationReadyEvent.class)
    public void start() {
        scheduler.execute(() -> run(ScanResult.STARTUP));
        reschedule();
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
        nextRun = Instant.now().plus(interval);
        task = scheduler.scheduleWithFixedDelay(() -> {
            run(ScanResult.SCHEDULED);
            nextRun = Instant.now().plus(interval);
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
