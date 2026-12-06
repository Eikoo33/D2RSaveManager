package d2r.savemanager.library;

/** Opération refusée car elle entrerait en conflit avec l'état actuel (fichier existant, jeu lancé…). */
public class ConflictException extends RuntimeException {

    private final String code;

    public ConflictException(String code, String message) {
        super(message);
        this.code = code;
    }

    public String code() {
        return code;
    }
}
