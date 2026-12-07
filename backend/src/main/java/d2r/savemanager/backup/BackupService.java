package d2r.savemanager.backup;

import java.io.IOException;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.FileVisitResult;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.SimpleFileVisitor;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.time.Instant;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.stereotype.Service;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/**
 * Copie le dossier des sauvegardes (sous-dossiers d'archive compris, dossiers cachés comme {@code .git} exclus) dans {@code <dossier cible>/AAAAMMJJ}, à la date
 * du jour. Si ce dossier existe déjà, seuls les fichiers nouveaux ou modifiés (taille ou date différente) sont copiés :
 * plusieurs copies dans la journée mettent à jour le même dossier. Rien n'est jamais supprimé, ni dans les sauvegardes
 * ni dans les copies. Chaque copie est historisée dans {@code backup_run}. Avec l'option git (et la copie automatique
 * activée), le dossier des sauvegardes est ensuite commité et poussé s'il est dans un dépôt git (voir {@link GitSync}).
 */
@Service
public class BackupService {

    private static final Logger LOG = LoggerFactory.getLogger(BackupService.class);
    private static final DateTimeFormatter DAY = DateTimeFormatter.BASIC_ISO_DATE;
    private static final int HISTORY = 500;
    private static final int NAMES_MAX = 3900;
    /** écart de date toléré : certains systèmes de fichiers arrondissent à la seconde */
    private static final long MTIME_TOLERANCE_MS = 1000;
    private static final String TMP_SUFFIX = ".d2rtmp";

    private final AppSettings settings;
    private final BackupRunRepository runs;
    private final GitSync git;
    private volatile boolean running;
    private volatile Instant lastRunAt;
    /** déplacement atomique du fichier temporaire sur la copie (les tests simulent un système qui ne le permet pas) */
    Mover atomicMove = (tmp, dest) -> Files.move(tmp, dest, StandardCopyOption.REPLACE_EXISTING,
            StandardCopyOption.ATOMIC_MOVE);

    /** Déplacement d'un fichier. */
    interface Mover {
        void move(Path from, Path to) throws IOException;
    }

    public BackupService(AppSettings settings, BackupRunRepository runs, GitSync git) {
        this.settings = settings;
        this.runs = runs;
        this.git = git;
    }

    /** Vrai pendant une copie. */
    public boolean isRunning() {
        return running;
    }

    /** Date de la dernière copie depuis le démarrage, ou null. */
    public Instant lastRunAt() {
        return lastRunAt;
    }

    /** Une page de l'historique des copies, de la plus récente à la plus ancienne. */
    public Page<BackupRun> history(int page, int size) {
        return runs.findAll(PageRequest.of(page, size, Sort.by(Sort.Direction.DESC, "id")));
    }

    /** Dernière copie enregistrée, ou null. */
    public BackupRun last() {
        return runs.findTopByOrderByIdDesc().orElse(null);
    }

    /**
     * Copie les sauvegardes. Les erreurs sont enregistrées dans l'historique ; une erreur de configuration (pas de
     * dossier cible) lève une {@link IllegalArgumentException}.
     */
    public synchronized BackupRun run(String trigger) {
        String dir = settings.backup().dir();
        if (dir.isBlank()) {
            throw new IllegalArgumentException(Language.tr("No backup folder configured",
                    "Aucun dossier de copie n'est configuré"));
        }
        Path source = settings.savesDir().toAbsolutePath().normalize();
        Path target = AppSettings.localPath(dir).toAbsolutePath().normalize().resolve(LocalDate.now().format(DAY));
        BackupRun run = new BackupRun(Instant.now(), trigger, source.toString(), target.toString());
        long t0 = System.nanoTime();
        running = true;
        try {
            Copy copy = new Copy(source, target, atomicMove);
            String error = null;
            boolean created = false;
            try {
                if (!Files.isDirectory(source)) {
                    throw new IOException(Language.tr("Saves folder not found: " + source,
                            "Dossier des sauvegardes introuvable : " + source));
                }
                if (target.startsWith(source)) {
                    throw new IOException(Language.tr("The backup folder is inside the saves folder",
                            "Le dossier des copies est dans le dossier des sauvegardes"));
                }
                created = !Files.isDirectory(target);
                Files.createDirectories(target);
                Files.walkFileTree(source, copy);
                error = copy.firstError;
            } catch (IOException | RuntimeException e) {
                error = message(e);
            }
            // commit / push : seulement si la copie automatique est activée (case de l'onglet) ; faits même si le
            // dossier des copies est inaccessible
            AppSettings.Backup b = settings.backup();
            if (b.gitActive() && Files.isDirectory(source)) {
                GitSync.Result g = git.commitAndPush(source, trigger, b.gitMessage());
                run.git(g);
                if (GitSync.ERROR.equals(g.status())) {
                    LOG.warn("Git ({}) : {}", trigger, g.message());
                } else {
                    LOG.info("Git ({}) : {}{}", trigger, g.status(), g.commit() == null ? "" : " " + g.commit());
                }
            }
            run.finish((System.nanoTime() - t0) / 1_000_000, created, copy.copied, copy.unchanged, copy.bytes,
                    copy.failed, copy.names.isEmpty() ? null : copy.names.toString(), error);
            if (error != null) {
                LOG.warn("Copie des sauvegardes ({}) vers {} : {}", trigger, target, error);
            } else {
                LOG.info("Copie des sauvegardes ({}) vers {} : {} fichier(s) copié(s), {} inchangé(s)", trigger, target,
                        copy.copied, copy.unchanged);
            }
            BackupRun saved = runs.save(run);
            if (saved.getId() != null && saved.getId() > HISTORY) {
                runs.deleteUpTo(saved.getId() - HISTORY);
            }
            lastRunAt = run.getStartedAt();
            return saved;
        } finally {
            running = false;
        }
    }

    /** message d'une exception, ou son nom si elle n'en a pas */
    static String message(Exception e) {
        return e.getMessage() == null ? e.toString() : e.getMessage();
    }

    /** Parcours du dossier des sauvegardes : copie de ce qui manque ou a changé. */
    private static final class Copy extends SimpleFileVisitor<Path> {
        private final Path source;
        private final Path target;
        private final Mover atomicMove;
        int copied;
        int unchanged;
        int failed;
        long bytes;
        String firstError;
        final StringBuilder names = new StringBuilder();
        /** liste des noms coupée (« … ») : plus rien n'y est ajouté */
        private boolean namesFull;

        Copy(Path source, Path target, Mover atomicMove) {
            this.source = source;
            this.target = target;
            this.atomicMove = atomicMove;
        }

        @Override
        public FileVisitResult preVisitDirectory(Path dir, BasicFileAttributes attrs) throws IOException {
            // dossiers cachés (.git…) : ignorés, comme par le scan
            if (!dir.equals(source) && dir.getFileName().toString().startsWith(".")) {
                return FileVisitResult.SKIP_SUBTREE;
            }
            Files.createDirectories(target.resolve(source.relativize(dir).toString()));
            return FileVisitResult.CONTINUE;
        }

        @Override
        public FileVisitResult visitFile(Path file, BasicFileAttributes attrs) {
            if (!attrs.isRegularFile()) {
                return FileVisitResult.CONTINUE;
            }
            String rel = source.relativize(file).toString();
            Path dest = target.resolve(rel);
            // copie dans un fichier temporaire puis remplacement : une copie interrompue ne laisse pas de fichier tronqué
            Path tmp = dest.resolveSibling(dest.getFileName() + TMP_SUFFIX);
            try {
                if (Files.isRegularFile(dest)) {
                    BasicFileAttributes d = Files.readAttributes(dest, BasicFileAttributes.class);
                    if (d.size() == attrs.size() && Math.abs(d.lastModifiedTime().toMillis()
                            - attrs.lastModifiedTime().toMillis()) < MTIME_TOLERANCE_MS) {
                        unchanged++;
                        return FileVisitResult.CONTINUE;
                    }
                }
                Files.copy(file, tmp, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.COPY_ATTRIBUTES);
                try {
                    atomicMove.move(tmp, dest);
                } catch (AtomicMoveNotSupportedException e) {
                    Files.move(tmp, dest, StandardCopyOption.REPLACE_EXISTING);
                }
                copied++;
                bytes += attrs.size();
                if (!namesFull) {
                    names.append(names.isEmpty() ? "" : "\n").append(rel.replace('\\', '/'));
                    if (names.length() >= NAMES_MAX) {
                        names.append("\n…");
                        namesFull = true;
                    }
                }
            } catch (IOException | RuntimeException e) {
                fail(rel, message(e) + removeTemporary(rel, tmp));
            }
            return FileVisitResult.CONTINUE;
        }

        @Override
        public FileVisitResult visitFileFailed(Path file, IOException e) {
            fail(source.relativize(file).toString(), message(e));
            return FileVisitResult.CONTINUE;
        }

        private void fail(String rel, String reason) {
            failed++;
            if (firstError == null) {
                firstError = rel + " : " + reason;
            }
        }

        /** après un échec, ne laisse pas de fichier temporaire ; renvoie ce qu'il faut ajouter à la raison */
        private static String removeTemporary(String rel, Path tmp) {
            try {
                Files.deleteIfExists(tmp);
                return "";
            } catch (IOException e) {
                return Language.tr("; temporary file not deleted: ", " ; fichier temporaire non supprimé : ") + rel
                        + TMP_SUFFIX + " (" + message(e) + ")";
            }
        }
    }
}
