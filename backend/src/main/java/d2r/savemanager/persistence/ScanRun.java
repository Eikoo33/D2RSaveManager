package d2r.savemanager.persistence;

import java.time.Instant;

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

    /** Empreinte des fichiers .d2s / .d2i (même valeur que la révision de /api/status). */
    @Column(length = 32)
    private String fingerprint;

    /** true si les données en base ont été remplacées par ce scan. */
    private boolean changed;

    private int characterCount;
    private int stashCount;
    private int itemCount;
    private int errorCount;

    protected ScanRun() {
    }

    public ScanRun(Instant startedAt, long durationMs, String triggerType, String savesDir, String language,
                   String fingerprint, boolean changed, int characterCount, int stashCount, int itemCount,
                   int errorCount) {
        this.startedAt = startedAt;
        this.durationMs = durationMs;
        this.triggerType = triggerType;
        this.savesDir = savesDir;
        this.language = language;
        this.fingerprint = fingerprint;
        this.changed = changed;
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
    public int getCharacterCount() { return characterCount; }
    public int getStashCount() { return stashCount; }
    public int getItemCount() { return itemCount; }
    public int getErrorCount() { return errorCount; }
}
