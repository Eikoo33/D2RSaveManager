package d2r.savemanager.backup;

import java.time.Duration;
import java.time.Instant;
import java.time.LocalTime;
import java.time.ZonedDateTime;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.context.event.ApplicationReadyEvent;
import org.springframework.context.event.EventListener;
import org.springframework.scheduling.concurrent.ThreadPoolTaskScheduler;
import org.springframework.scheduling.support.CronExpression;
import org.springframework.scheduling.support.CronTrigger;
import org.springframework.stereotype.Component;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.config.AppSettings.Backup;
import d2r.savemanager.library.GameProcess;
import jakarta.annotation.PreDestroy;

/**
 * Déclenche les copies des sauvegardes ({@link BackupService}) selon les réglages :
 * <ul>
 * <li>au démarrage du backend ({@code backupOnStartup}) ;</li>
 * <li>pendant que le jeu tourne ({@code backupGameIntervalMinutes} &gt; 0) : au lancement du jeu, toutes les N minutes,
 * puis à sa fermeture ;</li>
 * <li>chaque jour à l'heure {@code backupDailyTime} (heure locale), que le jeu tourne ou non.</li>
 * </ul>
 * Rien n'est fait tant que la copie est désactivée ou sans dossier cible.
 */
@Component
public class BackupScheduler {

    private static final Logger LOG = LoggerFactory.getLogger(BackupScheduler.class);
    /** fréquence de la vérification « le jeu tourne-t-il ? » */
    private static final Duration GAME_CHECK = Duration.ofSeconds(15);

    private final AppSettings settings;
    private final BackupService service;
    private final GameProcess game;
    private final ThreadPoolTaskScheduler scheduler = new ThreadPoolTaskScheduler();
    private ScheduledFuture<?> daily;
    private volatile Instant nextDailyAt;
    /** jeu lancé lors de la dernière vérification */
    private volatile boolean gameWasRunning;
    /** dernière copie déclenchée par le jeu (lancement ou intervalle) */
    private volatile Instant lastGameBackup;

    public BackupScheduler(AppSettings settings, BackupService service, GameProcess game) {
        this.settings = settings;
        this.service = service;
        this.game = game;
        scheduler.setPoolSize(1);
        scheduler.setThreadNamePrefix("backup-");
        scheduler.initialize();
    }

    @EventListener(ApplicationReadyEvent.class)
    public void start() {
        Backup b = settings.backup();
        if (b.active() && b.onStartup()) {
            scheduler.execute(() -> run(BackupRun.STARTUP));
        }
        rescheduleDaily();
        scheduler.scheduleWithFixedDelay(this::gameCheck, Instant.now().plus(GAME_CHECK), GAME_CHECK);
    }

    /** Copies liées au jeu : lancement, intervalle, fermeture. */
    private void gameCheck() {
        try {
            Backup b = settings.backup();
            if (!b.active() || b.gameIntervalMinutes() <= 0) {
                // pas de copie liée au jeu : inutile d'interroger la liste des processus
                gameWasRunning = false;
                lastGameBackup = null;
                return;
            }
            boolean running = game.isRunning();
            boolean was = gameWasRunning;
            gameWasRunning = running;
            if (running && (!was || lastGameBackup == null)) {
                lastGameBackup = Instant.now();
                run(BackupRun.GAME_START);
            } else if (running && !Instant.now().isBefore(lastGameBackup.plus(Duration.ofMinutes(b.gameIntervalMinutes())))) {
                lastGameBackup = Instant.now();
                run(BackupRun.GAME);
            } else if (!running && was) {
                lastGameBackup = null;
                run(BackupRun.GAME_STOP);
            }
        } catch (RuntimeException e) {
            LOG.warn("Échec de la vérification du jeu pour les copies : {}", e.getMessage());
        }
    }

    /** (Re)programme la copie quotidienne selon le réglage courant. */
    public synchronized void rescheduleDaily() {
        if (daily != null) {
            daily.cancel(false);
            daily = null;
        }
        Backup b = settings.backup();
        LocalTime time = b.daily();
        if (!b.active() || time == null) {
            nextDailyAt = null;
            return;
        }
        String cron = "0 " + time.getMinute() + " " + time.getHour() + " * * *";
        daily = scheduler.schedule(() -> {
            run(BackupRun.DAILY);
            computeNextDaily(cron);
        }, new CronTrigger(cron));
        computeNextDaily(cron);
        LOG.info("Copie quotidienne des sauvegardes à {}", time);
    }

    private void computeNextDaily(String cron) {
        ZonedDateTime next = CronExpression.parse(cron).next(ZonedDateTime.now());
        nextDailyAt = next == null ? null : next.toInstant();
    }

    private void run(String trigger) {
        try {
            if (settings.backup().active()) {
                service.run(trigger);
            }
        } catch (RuntimeException e) {
            LOG.error("Échec de la copie des sauvegardes ({}) : {}", trigger, e.getMessage(), e);
        }
    }

    /** Date de la prochaine copie quotidienne, ou null. */
    public Instant nextDailyAt() {
        return nextDailyAt;
    }

    /** Date de la prochaine copie pendant le jeu, ou null si le jeu ne tourne pas. */
    public Instant nextGameAt() {
        Instant last = lastGameBackup;
        Backup b = settings.backup();
        if (!gameWasRunning || last == null || !b.active() || b.gameIntervalMinutes() <= 0) {
            return null;
        }
        return last.plus(Duration.ofMinutes(b.gameIntervalMinutes()));
    }

    @PreDestroy
    public void stop() {
        scheduler.shutdown();
    }
}
