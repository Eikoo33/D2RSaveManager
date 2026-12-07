package d2r.savemanager.backup;

import java.time.Instant;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.GeneratedValue;
import jakarta.persistence.GenerationType;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

/** Historique des copies de sauvegardes : un enregistrement par copie, qu'elle ait copié des fichiers ou non. */
@Entity
@Table(name = "backup_run", indexes = @Index(name = "ix_backup_run_started", columnList = "startedAt"))
public class BackupRun {

    /** Déclencheurs possibles d'une copie. */
    public static final String STARTUP = "STARTUP";
    public static final String GAME_START = "GAME_START";
    public static final String GAME = "GAME";
    public static final String GAME_STOP = "GAME_STOP";
    public static final String DAILY = "DAILY";
    public static final String MANUAL = "MANUAL";

    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    @Column(nullable = false)
    private Instant startedAt;

    private long durationMs;

    /** STARTUP, GAME_START, GAME, GAME_STOP, DAILY ou MANUAL */
    @Column(nullable = false, length = 20)
    private String triggerType;

    /** dossier des sauvegardes copié */
    @Column(length = 1000)
    private String sourceDir;

    /** dossier daté qui a reçu la copie (…/AAAAMMJJ) */
    @Column(length = 1000)
    private String targetDir;

    /** vrai si le dossier daté a été créé par cette copie */
    private boolean createdFolder;

    private int copiedFiles;
    private int unchangedFiles;
    private long copiedBytes;
    private int failedFiles;

    /** chemins relatifs des fichiers copiés, séparés par des retours à la ligne (tronqués) */
    @Column(length = 4000)
    private String copiedNames;

    /** erreur qui a empêché la copie, ou première erreur sur un fichier */
    @Column(length = 1000)
    private String error;

    /** commit / push git après la copie : NOTHING, COMMITTED, PUSHED, ERROR, ou null (option désactivée) */
    @Column(length = 20)
    private String gitStatus;

    /** commit créé par cette copie (hash court), ou null */
    @Column(length = 40)
    private String gitCommit;

    /** erreur git, ou remarque (pas de branche distante) */
    @Column(length = 1000)
    private String gitMessage;

    protected BackupRun() {
    }

    BackupRun(Instant startedAt, String triggerType, String sourceDir, String targetDir) {
        this.startedAt = startedAt;
        this.triggerType = triggerType;
        this.sourceDir = sourceDir;
        this.targetDir = targetDir;
    }

    void finish(long durationMs, boolean createdFolder, int copied, int unchanged, long bytes, int failed,
                String copiedNames, String error) {
        this.durationMs = durationMs;
        this.createdFolder = createdFolder;
        this.copiedFiles = copied;
        this.unchangedFiles = unchanged;
        this.copiedBytes = bytes;
        this.failedFiles = failed;
        this.copiedNames = copiedNames;
        this.error = tronque(error);
    }

    void git(GitSync.Result r) {
        this.gitStatus = r.status();
        this.gitCommit = r.commit();
        this.gitMessage = tronque(r.message());
    }

    /** limite un texte à la taille de sa colonne (1000 caractères) */
    private static String tronque(String s) {
        return s == null ? null : s.substring(0, Math.min(s.length(), 1000));
    }

    public Long getId() { return id; }
    public Instant getStartedAt() { return startedAt; }
    public long getDurationMs() { return durationMs; }
    public String getTriggerType() { return triggerType; }
    public String getSourceDir() { return sourceDir; }
    public String getTargetDir() { return targetDir; }
    public boolean isCreatedFolder() { return createdFolder; }
    public int getCopiedFiles() { return copiedFiles; }
    public int getUnchangedFiles() { return unchangedFiles; }
    public long getCopiedBytes() { return copiedBytes; }
    public int getFailedFiles() { return failedFiles; }
    public String getCopiedNames() { return copiedNames; }
    public String getError() { return error; }
    public String getGitStatus() { return gitStatus; }
    public String getGitCommit() { return gitCommit; }
    public String getGitMessage() { return gitMessage; }
}
