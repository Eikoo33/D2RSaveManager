package d2r.savemanager.gamedata;

public enum Language {
    EN,
    FR;

    /** Langue courante de l'application (réglage utilisateur), utilisée pour les messages d'erreur. */
    private static volatile Language current = EN;

    public static Language parse(String value) {
        if (value == null) {
            return EN;
        }
        return value.toLowerCase().startsWith("fr") ? FR : EN;
    }

    public static Language current() {
        return current;
    }

    public static void setCurrent(Language language) {
        current = language == null ? EN : language;
    }

    /** Choisit le texte anglais ou français selon la langue courante. */
    public static String tr(String en, String fr) {
        return current == FR ? fr : en;
    }
}
