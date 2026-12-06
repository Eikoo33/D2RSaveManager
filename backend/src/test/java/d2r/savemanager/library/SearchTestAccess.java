package d2r.savemanager.library;

import java.util.List;

/** Accès de test aux fonctions de recherche (package-private). */
public final class SearchTestAccess {

    private SearchTestAccess() {
    }

    public static String words(String s) {
        return SaveLibrary.words(s);
    }

    public static boolean matches(String text, String query) {
        List<List<String>> tokens = SaveLibrary.parseQuery(query);
        return SaveLibrary.matchesForTest(text, tokens);
    }
}
