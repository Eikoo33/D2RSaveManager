package d2r.savemanager.persistence;

final class Texts {

    private Texts() {
    }

    static String truncate(String s, int max) {
        return s == null || s.length() <= max ? s : s.substring(0, max);
    }
}
