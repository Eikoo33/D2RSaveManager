package d2r.savemanager.persistence;

import java.time.Instant;

import org.hibernate.annotations.ColumnDefault;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.GeneratedValue;
import jakarta.persistence.GenerationType;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

/** Historique des scans : un enregistrement par scan, que les données aient changé ou non. */
@Entity
@Table(name = "scan_run", indexes = @Index(name = "ix_scan_run_started", columnList = "startedAt"))
public class ScanRun {

    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    @Column(nullable = false)
    private Instant startedAt;

    private long durationMs;

    /** STARTUP, SCHEDULED, MANUAL ou CHANGE (déplacement, réglages…). */
    @Column(nullable = false, length = 20)
    private String triggerType;

    @Column(length = 1000)
    private String savesDir;

    @Column(length = 5)
    private String language;

    /** langue des objets (noms et propriétés enregistrés). */
    @Column(length = 5)
    private String itemLanguage;

    /** version de l'application (date et taille de ses classes) : une nouvelle version réécrit toute la base. */
    @Column(length = 64)
    private String build;

    /** fichiers réécrits en base par ce scan (ajoutés ou modifiés) et retirés. */
    @ColumnDefault("0")
    private int writtenFiles;
    @ColumnDefault("0")
    private int removedFiles;

    /** Empreinte des fichiers .d2s / .d2i (même valeur que la révision de /api/status). */
    @Column(length = 32)
    private String fingerprint;

    /** true si les données en base ont été remplacées par ce scan. */
    private boolean changed;

    /** sauvegardes relues sur disque, et reprises du cache d'analyse (inchangées) */
    @ColumnDefault("0")
    private int reparsedFiles;
    @ColumnDefault("0")
    private int cachedFiles;

    /** vrai si toute la base a été réécrite (autre dossier, autre langue, nouvelle version de l'application) */
    @ColumnDefault("false")
    private boolean fullRewrite;

    /**
     * détail, une ligne par fichier : {@code NEW|MODIFIED|REWRITTEN|REMOVED|ERROR <tab> identifiant [<tab> message]}
     * (tronqué, dernière ligne « … »)
     */
    @Column(length = 4000)
    private String details;

    private int characterCount;
    private int stashCount;
    private int itemCount;
    private int errorCount;

    protected ScanRun() {
    }

    public ScanRun(Instant startedAt, long durationMs, String triggerType, String savesDir, String language,
                   String itemLanguage, String build, String fingerprint, int characterCount, int stashCount,
                   int itemCount, int errorCount) {
        this.itemLanguage = itemLanguage;
        this.build = build;
        this.startedAt = startedAt;
        this.durationMs = durationMs;
        this.triggerType = triggerType;
        this.savesDir = savesDir;
        this.language = language;
        this.fingerprint = fingerprint;
        this.characterCount = characterCount;
        this.stashCount = stashCount;
        this.itemCount = itemCount;
        this.errorCount = errorCount;
    }

    public Long getId() { return id; }
    public Instant getStartedAt() { return startedAt; }
    public long getDurationMs() { return durationMs; }
    public String getTriggerType() { return triggerType; }
    public String getSavesDir() { return savesDir; }
    public String getLanguage() { return language; }
    public String getFingerprint() { return fingerprint; }
    public boolean isChanged() { return changed; }
    public String getItemLanguage() { return itemLanguage; }
    public String getBuild() { return build; }
    public int getWrittenFiles() { return writtenFiles; }
    public int getRemovedFiles() { return removedFiles; }
    public int getReparsedFiles() { return reparsedFiles; }
    public int getCachedFiles() { return cachedFiles; }
    public boolean isFullRewrite() { return fullRewrite; }
    public String getDetails() { return details; }

    /** fichiers relus / repris du cache, réécriture complète, détail par fichier */
    public void detail(int reparsed, int cached, boolean full, String details) {
        this.reparsedFiles = reparsed;
        this.cachedFiles = cached;
        this.fullRewrite = full;
        this.details = details;
    }

    /** résultat de l'écriture : changed si au moins un fichier a été ajouté, modifié ou retiré. */
    public void written(int written, int removed) {
        this.writtenFiles = written;
        this.removedFiles = removed;
        this.changed = written + removed > 0;
    }
    public int getCharacterCount() { return characterCount; }
    public int getStashCount() { return stashCount; }
    public int getItemCount() { return itemCount; }
    public int getErrorCount() { return errorCount; }
}
