package d2r.savemanager.backup;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Component;

import d2r.savemanager.gamedata.Language;

/**
 * Commit et push du dossier des sauvegardes quand il est dans un dépôt git, avec la commande {@code git} de la
 * machine (ses identifiants, sa configuration, ses clés SSH). Seul ce dossier est concerné : {@code git add} et
 * {@code git commit} sont limités à lui ({@code -- .}), même s'il n'est qu'une partie du dépôt. Le push n'a lieu que si
 * la branche courante suit une branche distante ; un push qui a échoué est retenté à la copie suivante.
 */
@Component
public class GitSync {

    private static final Logger LOG = LoggerFactory.getLogger(GitSync.class);
    private static final DateTimeFormatter DATE = DateTimeFormatter.ofPattern("dd/MM/yyyy");
    private static final DateTimeFormatter TIME = DateTimeFormatter.ofPattern("HH:mm:ss");
    private static final long TIMEOUT_SECONDS = 60;
    private static final long PUSH_TIMEOUT_SECONDS = 180;
    private static final int MAX_OUTPUT = 8000;

    /** Résultats d'un commit / push, enregistrés dans {@code backup_run.gitStatus}. */
    public static final String NOTHING = "NOTHING";
    public static final String COMMITTED = "COMMITTED";
    public static final String PUSHED = "PUSHED";
    public static final String ERROR = "ERROR";

    /**
     * Dépôt qui contient un dossier.
     *
     * @param gitFound vrai si la commande git a répondu
     * @param repo     racine du dépôt, ou null si le dossier n'est pas dans un dépôt
     * @param branch   branche courante (null : HEAD détachée ou dépôt vide)
     * @param upstream branche distante suivie (ex. {@code origin/main}), ou null : pas de push
     * @param error    message si git est introuvable ou a échoué
     */
    public record Repo(boolean gitFound, String repo, String branch, String upstream, String error) {

        public boolean hasRepo() {
            return repo != null;
        }
    }

    /** Résultat d'un commit / push : {@code status} vaut NOTHING, COMMITTED, PUSHED ou ERROR. */
    public record Result(String status, String commit, String message) {
    }

    /** durée de validité de la détection affichée dans l'onglet (interrogé toutes les 5 s) */
    private static final long CACHE_MS = 30_000;
    private volatile Path cachedDir;
    private volatile Repo cached;
    private volatile long cachedAt;

    /** Comme {@link #detect}, gardé 30 s pour le même dossier. */
    public Repo detectCached(Path dir) {
        long now = System.currentTimeMillis();
        Repo r = cached;
        if (r != null && dir.equals(cachedDir) && now - cachedAt < CACHE_MS) {
            return r;
        }
        r = detect(dir);
        cachedDir = dir;
        cached = r;
        cachedAt = now;
        return r;
    }

    /** Détecte le dépôt git qui contient {@code dir} (sans rien y écrire). */
    public Repo detect(Path dir) {
        if (!Files.isDirectory(dir)) {
            return new Repo(true, null, null, null, null);
        }
        Run top;
        try {
            top = git(dir, TIMEOUT_SECONDS, "rev-parse", "--show-toplevel");
        } catch (IOException e) {
            return new Repo(false, null, null, null, Language.tr("git command not found", "commande git introuvable"));
        }
        if (top.code != 0) {
            // « not a git repository » : cas normal, pas une erreur
            String out = top.output.toLowerCase();
            boolean notRepo = out.contains("not a git repository");
            return new Repo(true, null, null, null, notRepo ? null : top.output.strip());
        }
        try {
            Run branch = git(dir, TIMEOUT_SECONDS, "symbolic-ref", "--quiet", "--short", "HEAD");
            Run upstream = git(dir, TIMEOUT_SECONDS, "rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}");
            return new Repo(true, top.output.strip(), branch.code == 0 ? branch.output.strip() : null,
                    upstream.code == 0 ? upstream.output.strip() : null, null);
        } catch (IOException e) {
            return new Repo(false, top.output.strip(), null, null, e.getMessage());
        }
    }

    /**
     * Commit des modifications de {@code dir} (fichiers ajoutés, modifiés, supprimés), puis push si la branche suit une
     * branche distante et a des commits à envoyer (y compris ceux d'un push précédent qui a échoué).
     */
    public Result commitAndPush(Path dir, String trigger, String messageTemplate) {
        Repo repo = detect(dir);
        cached = null;
        if (!repo.gitFound()) {
            return new Result(ERROR, null, repo.error());
        }
        if (!repo.hasRepo()) {
            return new Result(ERROR, null, repo.error() != null ? repo.error()
                    : Language.tr("The saves folder is not in a git repository",
                            "Le dossier des sauvegardes n'est pas dans un dépôt git"));
        }
        try {
            String commit = null;
            Run add = git(dir, TIMEOUT_SECONDS, "add", "--all", "--", ".");
            if (add.code != 0) {
                return fail("git add", add);
            }
            Run staged = git(dir, TIMEOUT_SECONDS, "diff", "--cached", "--quiet", "--", ".");
            if (staged.code == 1) {
                String message = message(messageTemplate, LocalDateTime.now(), trigger);
                // « -- . » : seul le dossier des sauvegardes est commité, même si d'autres fichiers du dépôt sont indexés
                Run c = git(dir, TIMEOUT_SECONDS, "commit", "--quiet", "-m", message,
                        "-m", "D2R Save Manager (" + trigger + ")", "--", ".");
                if (c.code != 0) {
                    return fail("git commit", c);
                }
                Run head = git(dir, TIMEOUT_SECONDS, "rev-parse", "--short", "HEAD");
                commit = head.code == 0 ? head.output.strip() : null;
            } else if (staged.code != 0) {
                return fail("git diff", staged);
            }
            if (repo.upstream() == null) {
                return new Result(commit == null ? NOTHING : COMMITTED, commit, commit == null ? null
                        : Language.tr("No upstream branch: not pushed", "Pas de branche distante : pas de push"));
            }
            Run ahead = git(dir, TIMEOUT_SECONDS, "rev-list", "--count", "@{u}..HEAD");
            if (ahead.code == 0 && "0".equals(ahead.output.strip())) {
                return new Result(commit == null ? NOTHING : COMMITTED, commit, null);
            }
            Run push = git(dir, PUSH_TIMEOUT_SECONDS, "push", "--quiet");
            if (push.code != 0) {
                Result r = fail("git push", push);
                return new Result(ERROR, commit, r.message());
            }
            return new Result(PUSHED, commit, null);
        } catch (IOException e) {
            return new Result(ERROR, null, e.getMessage());
        }
    }

    /**
     * Message de commit : {@code {date}} (07/12/2026), {@code {time}} (22:00:00) et {@code {trigger}} (déclencheur, dans
     * la langue de l'interface) sont remplacés ; un modèle vide donne le message par défaut.
     */
    public static String message(String template, LocalDateTime when, String trigger) {
        String t = template == null || template.isBlank() ? d2r.savemanager.config.AppSettings.DEFAULT_GIT_MESSAGE
                : template.trim();
        return t.replace("{date}", when.format(DATE)).replace("{time}", when.format(TIME))
                .replace("{trigger}", triggerLabel(trigger));
    }

    /** libellé du déclencheur, comme dans l'historique de l'onglet */
    static String triggerLabel(String trigger) {
        return switch (trigger) {
            case BackupRun.STARTUP -> Language.tr("Startup", "Démarrage");
            case BackupRun.GAME_START -> Language.tr("Game launched", "Jeu lancé");
            case BackupRun.GAME -> Language.tr("During the game", "Pendant le jeu");
            case BackupRun.GAME_STOP -> Language.tr("Game closed", "Jeu fermé");
            case BackupRun.DAILY -> Language.tr("Daily", "Quotidienne");
            case BackupRun.MANUAL -> Language.tr("Manual", "Manuelle");
            default -> trigger;
        };
    }

    private static Result fail(String what, Run run) {
        String out = run.output.strip();
        LOG.warn("{} a échoué ({}) : {}", what, run.code, out);
        return new Result(ERROR, null, what + " : " + (out.isEmpty() ? "code " + run.code : out));
    }

    /** sortie d'une commande git (sortie standard et erreurs mêlées) et son code de retour */
    private record Run(int code, String output) {
    }

    /**
     * Lance {@code git -C dir …} sans terminal : jamais de question (identifiants, phrase de passe), arrêt au bout du
     * délai. IOException : git introuvable ou délai dépassé.
     */
    private static Run git(Path dir, long timeoutSeconds, String... args) throws IOException {
        List<String> cmd = new ArrayList<>(List.of("git", "-C", dir.toString()));
        cmd.addAll(List.of(args));
        ProcessBuilder pb = new ProcessBuilder(cmd).redirectErrorStream(true);
        pb.environment().put("GIT_TERMINAL_PROMPT", "0");
        pb.environment().put("LC_ALL", "C");
        Process p = pb.start();
        p.getOutputStream().close();
        CompletableFuture<String> output = CompletableFuture.supplyAsync(() -> read(p.getInputStream()));
        try {
            if (!p.waitFor(timeoutSeconds, TimeUnit.SECONDS)) {
                p.descendants().forEach(ph -> ph.destroyForcibly());
                p.destroyForcibly();
                throw new IOException(Language.tr("git " + args[0] + ": no answer after " + timeoutSeconds + " s",
                        "git " + args[0] + " : pas de réponse en " + timeoutSeconds + " s"));
            }
            return new Run(p.exitValue(), output.get(5, TimeUnit.SECONDS));
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            p.destroyForcibly();
            throw new IOException("git " + args[0] + " interrompu");
        } catch (java.util.concurrent.ExecutionException | java.util.concurrent.TimeoutException e) {
            return new Run(p.exitValue(), "");
        }
    }

    private static String read(InputStream in) {
        try (in) {
            byte[] bytes = in.readNBytes(MAX_OUTPUT);
            in.transferTo(java.io.OutputStream.nullOutputStream());
            return new String(bytes, StandardCharsets.UTF_8);
        } catch (IOException e) {
            return "";
        }
    }
}
