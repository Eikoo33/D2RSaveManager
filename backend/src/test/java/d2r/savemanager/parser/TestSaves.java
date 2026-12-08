package d2r.savemanager.parser;

/** Accès de test, depuis les autres paquets, aux fabriques de sauvegardes de {@link D2sParserTest}. */
public final class TestSaves {

    private TestSaves() {
    }

    /** personnage .d2s minimal (version 105) dont l'inventaire ne contient qu'un objet compact, en (x, y) */
    public static byte[] characterWithCompactItem(String code, int x, int y) {
        D2sParserTest.D2s d2s = new D2sParserTest.D2s();
        d2s.items = ItemBits.list(new ItemBits().flags(ParsedItem.COMPACT | ParsedItem.IDENTIFIED).format3(0)
                .stored(0, 0, x, y, 0).code(code).bool(false) // pas de données de royaume
                .bool(false) // pas de taille de pile
                .bytes());
        return d2s.bytes();
    }
}
