package d2r.savemanager.library;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.TimeUnit;

import org.springframework.stereotype.Component;

/**
 * Détecte si Diablo II: Resurrected est lancé (Windows natif ou WSL), pour éviter
 * de déplacer des fichiers que le jeu pourrait réécrire.
 */
@Component
public class GameProcess {

    private static final long CACHE_MS = 3000;

    /** système d'exploitation, {@code tasklist.exe} de Windows vu depuis WSL et délai de la commande : remplaçables en test */
    String osName = System.getProperty("os.name", "");
    Path wslTasklist = Path.of("/mnt/c/Windows/System32/tasklist.exe");
    Duration timeout = Duration.ofSeconds(5);

    private volatile long checkedAt;
    private volatile boolean running;

    public boolean isRunning() {
        long now = System.currentTimeMillis();
        if (now - checkedAt < CACHE_MS) {
            return running;
        }
        running = detect();
        checkedAt = System.currentTimeMillis();
        return running;
    }

    private boolean detect() {
        String os = osName.toLowerCase(Locale.ROOT);
        List<String> command;
        if (os.contains("win")) {
            command = List.of("tasklist", "/FI", "IMAGENAME eq D2R.exe", "/NH");
        } else if (Files.isRegularFile(wslTasklist)) {
            command = List.of(wslTasklist.toString(), "/FI", "IMAGENAME eq D2R.exe", "/NH");
        } else {
            return false;
        }
        try {
            Process p = new ProcessBuilder(command).redirectErrorStream(true).start();
            String out;
            try (InputStream in = p.getInputStream()) {
                out = new String(in.readAllBytes(), StandardCharsets.UTF_8);
            }
            if (!p.waitFor(timeout.toMillis(), TimeUnit.MILLISECONDS)) {
                p.destroyForcibly();
                return false;
            }
            return out.toLowerCase(Locale.ROOT).contains("d2r.exe");
        } catch (IOException e) {
            return false;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }
}
