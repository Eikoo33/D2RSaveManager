package d2r.savemanager.library;

/** Reçoit le résultat de chaque scan (par exemple pour l'enregistrer en base). */
public interface ScanListener {

    void onScan(ScanResult result);
}
