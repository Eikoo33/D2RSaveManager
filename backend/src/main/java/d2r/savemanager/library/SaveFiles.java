package d2r.savemanager.library;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import d2r.savemanager.gamedata.Language;

/**
 * Règles sur les fichiers et dossiers de sauvegarde.
 */
public final class SaveFiles {

    /** Extensions des fichiers propres à un personnage. Les filtres (.fltr) sont communs et ne bougent pas. */
    private static final Pattern CHARACTER_EXT = Pattern.compile("(?i)d2s|key|keyo|ctl|ctlo|map|ma\\d+");
    private static final Pattern INVALID_FOLDER = Pattern.compile("[<>:\"/\\\\|?*\\x00-\\x1F]");

    private SaveFiles() {
    }

    public static String baseName(Path file) {
        String name = file.getFileName().toString();
        int dot = name.lastIndexOf('.');
        return dot < 0 ? name : name.substring(0, dot);
    }

    public static String extension(Path file) {
        String name = file.getFileName().toString();
        int dot = name.lastIndexOf('.');
        return dot < 0 ? "" : name.substring(dot + 1);
    }

    /** Tous les fichiers du personnage {@code name} dans {@code folder}. */
    public static List<Path> characterFiles(Path folder, String name) throws IOException {
        List<Path> result = new ArrayList<>();
        try (Stream<Path> files = Files.list(folder)) {
            for (Path p : files.toList()) {
                if (Files.isRegularFile(p)
                        && baseName(p).equalsIgnoreCase(name)
                        && CHARACTER_EXT.matcher(extension(p)).matches()) {
                    result.add(p);
                }
            }
        }
        result.sort(null);
        return result;
    }

    public static boolean isArchiveFolder(Path dir) {
        String name = dir.getFileName().toString();
        if (name.startsWith(".")) {
            return false;
        }
        // un fichier de sauvegarde n'est pas un dossier : on évite un accès disque (lent sous WSL) pour chacun
        String ext = extension(dir).toLowerCase(java.util.Locale.ROOT);
        if (CHARACTER_EXT.matcher(ext).matches() || ext.equals("d2i") || ext.equals("fltr")) {
            return false;
        }
        return Files.isDirectory(dir);
    }

    /** Valide un nom de dossier d'archive (un seul niveau, compatible Windows). */
    public static String validateFolderName(String name) {
        if (name == null) {
            throw new IllegalArgumentException(Language.tr("Missing folder name", "Nom de dossier manquant"));
        }
        String n = name.trim();
        if (n.isEmpty()) {
            throw new IllegalArgumentException(Language.tr("Empty folder name", "Nom de dossier vide"));
        }
        // un nom qui commence par un point couvre aussi « .. »
        if (n.length() > 80 || INVALID_FOLDER.matcher(n).find() || n.startsWith(".") || n.endsWith(".")) {
            throw new IllegalArgumentException(Language.tr("Invalid folder name: “" + name + "”",
                    "Nom de dossier invalide : « " + name + " »"));
        }
        String upper = n.toUpperCase(Locale.ROOT);
        if (upper.matches("CON|PRN|AUX|NUL|COM\\d|LPT\\d")) {
            throw new IllegalArgumentException(Language.tr("Name reserved by Windows: “" + name + "”",
                    "Nom réservé par Windows : « " + name + " »"));
        }
        return n;
    }

    /** Résout un dossier : "" = racine (personnages actifs), sinon un sous-dossier direct. */
    public static Path resolveFolder(Path root, String folder) {
        if (folder == null || folder.isBlank()) {
            return root;
        }
        return root.resolve(validateFolderName(folder));
    }
}
