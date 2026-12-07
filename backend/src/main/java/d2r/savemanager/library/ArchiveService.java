package d2r.savemanager.library;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.stream.Stream;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/**
 * Archivage des personnages : déplacement de tous leurs fichiers entre la racine des sauvegardes
 * (visible par le jeu) et des sous-dossiers (ignorés par le jeu). Aucun fichier n'est supprimé.
 */
@Service
public class ArchiveService {

    private static final Logger LOG = LoggerFactory.getLogger(ArchiveService.class);

    public record CharacterRef(String folder, String name) {
    }

    public record MoveResult(String name, String from, String to, List<String> files) {
    }

    private final AppSettings settings;
    private final SaveLibrary library;
    private final GameProcess game;

    public ArchiveService(AppSettings settings, SaveLibrary library, GameProcess game) {
        this.settings = settings;
        this.library = library;
        this.game = game;
    }

    private Path root() {
        Path root = settings.savesDir();
        if (!Files.isDirectory(root)) {
            throw new NotFoundException(Language.tr("Saves folder not found: ", "Dossier des sauvegardes introuvable : ") + root);
        }
        return root;
    }

    private void ensureGameStopped(boolean force) {
        if (!force && game.isRunning()) {
            throw new ConflictException("GAME_RUNNING",
                    Language.tr("Diablo II: Resurrected is running. Quit the game before moving characters "
                            + "(otherwise it may overwrite the files).",
                            "Diablo II: Resurrected est lancé. Quittez le jeu avant de déplacer des personnages "
                            + "(sinon il risque de réécrire les fichiers)."));
        }
    }

    /** Déplace un ou plusieurs personnages vers {@code target} ("" = personnages actifs). */
    public synchronized List<MoveResult> move(List<CharacterRef> characters, String target, boolean createTarget,
                                              boolean force) {
        ensureGameStopped(force);
        Path root = root();
        Path targetDir = SaveFiles.resolveFolder(root, target);
        if (!Files.isDirectory(targetDir)) {
            if (!createTarget) {
                throw new NotFoundException(Language.tr("Folder not found: ", "Dossier introuvable : ") + target);
            }
            try {
                Files.createDirectories(targetDir);
            } catch (IOException e) {
                throw new UncheckedIOException(Language.tr("Cannot create folder: ", "Création du dossier impossible : ") + targetDir, e);
            }
        }

        // vérifications préalables pour tous les personnages, avant tout déplacement
        List<List<Path>> plans = new ArrayList<>();
        for (CharacterRef ref : characters) {
            Path sourceDir = SaveFiles.resolveFolder(root, ref.folder());
            if (sourceDir.equals(targetDir)) {
                throw new ConflictException("SAME_FOLDER", ref.name() + Language.tr(" is already in this folder.", " est déjà dans ce dossier."));
            }
            List<Path> files;
            try {
                files = SaveFiles.characterFiles(sourceDir, ref.name());
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
            if (files.stream().noneMatch(p -> SaveFiles.extension(p).equalsIgnoreCase("d2s"))) {
                throw new NotFoundException(Language.tr("Character not found: ", "Personnage introuvable : ") + ref.name());
            }
            for (Path f : files) {
                if (Files.exists(targetDir.resolve(f.getFileName()))) {
                    throw new ConflictException("FILE_EXISTS", Language.tr(
                            "The target folder already contains " + f.getFileName() + ": move of " + ref.name()
                                    + " cancelled.",
                            "Le dossier cible contient déjà " + f.getFileName() + " : déplacement de " + ref.name()
                                    + " annulé."));
                }
            }
            if (targetDir.equals(root)) {
                checkNoActiveHomonym(root, ref.name());
            }
            plans.add(files);
        }

        List<MoveResult> results = new ArrayList<>();
        try {
            for (int i = 0; i < characters.size(); i++) {
                CharacterRef ref = characters.get(i);
                List<Path> files = plans.get(i);
                moveAll(files, targetDir);
                results.add(new MoveResult(ref.name(), ref.folder() == null ? "" : ref.folder(),
                        target == null ? "" : target, files.stream().map(p -> p.getFileName().toString()).toList()));
                LOG.info("{} : {} -> {}", ref.name(), label(ref.folder()), label(target));
            }
        } finally {
            library.invalidate();
        }
        return results;
    }

    private static void checkNoActiveHomonym(Path root, String name) {
        try (Stream<Path> files = Files.list(root)) {
            boolean exists = files.anyMatch(p -> SaveFiles.baseName(p).equalsIgnoreCase(name)
                    && SaveFiles.extension(p).equalsIgnoreCase("d2s"));
            if (exists) {
                throw new ConflictException("FILE_EXISTS", Language.tr("An active character is already named " + name + ".",
                        "Un personnage actif s'appelle déjà " + name + "."));
            }
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    /** Déplace un fichier ou un dossier ; les tests y simulent un disque qui refuse. */
    void moveFile(Path from, Path to) throws IOException {
        Files.move(from, to);
    }

    /** Déplace tous les fichiers ; en cas d'échec, remet en place ceux déjà déplacés. */
    private void moveAll(List<Path> files, Path targetDir) {
        List<Path[]> done = new ArrayList<>();
        try {
            for (Path f : files) {
                Path dest = targetDir.resolve(f.getFileName());
                moveFile(f, dest);
                done.add(new Path[] {f, dest});
            }
        } catch (IOException e) {
            for (int i = done.size() - 1; i >= 0; i--) {
                try {
                    moveFile(done.get(i)[1], done.get(i)[0]);
                } catch (IOException rollback) {
                    LOG.error("Annulation impossible pour {} : {}", done.get(i)[1], rollback.getMessage());
                }
            }
            throw new UncheckedIOException(Language.tr("Move interrupted (" + e.getMessage() + "), files put back",
                    "Déplacement interrompu (" + e.getMessage() + "), fichiers remis en place"), e);
        }
    }

    private static String label(String folder) {
        return folder == null || folder.isEmpty() ? "(actifs)" : folder;
    }

    // ------------------------------------------------------------------ dossiers

    public synchronized void createFolder(String name) {
        Path dir = root().resolve(SaveFiles.validateFolderName(name));
        if (Files.exists(dir)) {
            throw new ConflictException("FOLDER_EXISTS", Language.tr("Folder “" + name + "” already exists.",
                    "Le dossier « " + name + " » existe déjà."));
        }
        try {
            Files.createDirectory(dir);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        } finally {
            library.invalidate();
        }
    }

    public synchronized void renameFolder(String name, String newName, boolean force) {
        ensureGameStopped(force);
        Path root = root();
        Path dir = root.resolve(SaveFiles.validateFolderName(name));
        Path target = root.resolve(SaveFiles.validateFolderName(newName));
        if (!Files.isDirectory(dir)) {
            throw new NotFoundException(Language.tr("Folder not found: ", "Dossier introuvable : ") + name);
        }
        boolean caseOnly = dir.getFileName().toString().toLowerCase(Locale.ROOT)
                .equals(target.getFileName().toString().toLowerCase(Locale.ROOT));
        if (Files.exists(target) && !caseOnly) {
            throw new ConflictException("FOLDER_EXISTS", Language.tr("Folder “" + newName + "” already exists.",
                    "Le dossier « " + newName + " » existe déjà."));
        }
        try {
            if (caseOnly) {
                Path tmp = root.resolve(".rename-" + System.nanoTime());
                moveFile(dir, tmp);
                moveFile(tmp, target);
            } else {
                moveFile(dir, target);
            }
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        } finally {
            library.invalidate();
        }
    }

    public synchronized void deleteFolder(String name) {
        Path dir = root().resolve(SaveFiles.validateFolderName(name));
        if (!Files.isDirectory(dir)) {
            throw new NotFoundException(Language.tr("Folder not found: ", "Dossier introuvable : ") + name);
        }
        try (Stream<Path> content = Files.list(dir)) {
            if (content.findAny().isPresent()) {
                throw new ConflictException("FOLDER_NOT_EMPTY",
                        Language.tr("Folder “" + name + "” is not empty: only empty folders can be deleted.",
                                "Le dossier « " + name + " » n'est pas vide : seuls les dossiers vides peuvent être supprimés."));
            }
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
        try {
            Files.delete(dir);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        } finally {
            library.invalidate();
        }
    }
}
