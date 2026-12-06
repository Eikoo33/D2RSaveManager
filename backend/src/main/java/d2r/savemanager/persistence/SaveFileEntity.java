package d2r.savemanager.persistence;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Table;

import d2r.savemanager.library.OwnerSource;

/**
 * Fichier de sauvegarde enregistré en base (un personnage .d2s ou un coffre partagé .d2i) et sa signature
 * (date, taille…) : un scan ne réécrit que les fichiers dont la signature a changé.
 */
@Entity
@Table(name = "save_file")
public class SaveFileEntity {

    /** identifiant du personnage ou du coffre ("dossier/nom" ou "dossier/fichier"). */
    @Id
    @Column(length = 200)
    private String ownerId;

    /** character ou stash. */
    @Column(nullable = false, length = 20)
    private String ownerType;

    @Column(length = 1000)
    private String path;

    private long modified;
    @Column(name = "file_size")
    private long size;

    @Column(length = 100)
    private String signature;

    /** lecture impossible : message d'erreur. */
    @Column(length = 2000)
    private String error;

    private int itemCount;

    /** scan qui a écrit ce fichier en base. */
    private long scanId;

    protected SaveFileEntity() {
    }

    public static SaveFileEntity of(OwnerSource s, long scanId) {
        SaveFileEntity e = new SaveFileEntity();
        e.ownerId = s.ownerId();
        e.ownerType = s.ownerType();
        e.path = Texts.truncate(s.file(), 1000);
        e.modified = s.modified();
        e.size = s.size();
        e.signature = Texts.truncate(s.signature(), 100);
        e.error = s.parsed() instanceof String msg ? Texts.truncate(msg, 2000) : null;
        e.itemCount = s.items().size();
        e.scanId = scanId;
        return e;
    }

    public String getOwnerId() { return ownerId; }
    public String getSignature() { return signature; }
}
