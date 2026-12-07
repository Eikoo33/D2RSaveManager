package d2r.savemanager.gamedata;

/** Accès de test au constructeur de {@link CodecTables} : tables de décodage lues dans un dossier de ressources de test. */
public final class TestCodecTables {

    private TestCodecTables() {
    }

    /** {@code dir} : dossier de ressources contenant itemstatcost.txt, itemtypes.txt, weapons.txt, armor.txt et misc.txt */
    public static CodecTables load(String dir) {
        return new CodecTables(dir);
    }
}
