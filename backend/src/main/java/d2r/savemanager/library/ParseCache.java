package d2r.savemanager.library;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.io.Serializable;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Function;
import java.util.zip.CRC32;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Cache des fichiers de sauvegarde analysés, conservé sur disque entre deux lancements.
 *
 * <p>Une entrée est réutilisée tant que la date et la taille du fichier n'ont pas changé : au démarrage, seules les
 * sauvegardes modifiées depuis le dernier lancement sont relues. Un fichier déplacé (archivage) garde sa date et sa
 * taille ; il est retrouvé par son nom sans être relu.
 *
 * <p>Le cache est ignoré si le code d'analyse a changé (empreinte des classes du paquet {@code parser}) ou si
 * {@link #FORMAT} est incrémenté, à faire quand les tables du jeu qui servent à l'analyse changent.
 */
final class ParseCache {

    private static final Logger LOG = LoggerFactory.getLogger(ParseCache.class);
    /** à incrémenter pour invalider tous les caches existants */
    private static final int FORMAT = 1;

    private record Entry(long modified, long size, Object value) implements Serializable {
    }

    private record Stored(int format, long codeStamp, HashMap<String, Entry> entries) implements Serializable {
    }

    private final Path file;
    private final long codeStamp = codeStamp(
            name -> ParseCache.class.getResourceAsStream("/d2r/savemanager/parser/" + name + ".class"));
    private final Map<String, Entry> entries = new ConcurrentHashMap<>();
    private volatile boolean loaded;
    private volatile boolean dirty;
    private volatile boolean coldScan;
    private int hits;
    private int reads;
    /** fichiers vus pendant le scan en cours : les autres n'existent plus et sont oubliés à la fin */
    private final java.util.Set<String> seen = ConcurrentHashMap.newKeySet();

    ParseCache(Path file) {
        this.file = file;
    }

    /** Valeur en cache pour ce fichier, si sa date et sa taille n'ont pas changé ; sinon null. */
    Object get(Path path, long modified, long size) {
        loadOnce();
        seen.add(key(path));
        Entry e = entries.get(key(path));
        if (e == null) {
            // fichier déplacé : même nom, même date, même taille dans un autre dossier
            String name = path.getFileName().toString();
            for (Map.Entry<String, Entry> other : entries.entrySet()) {
                Entry o = other.getValue();
                if (o.modified() == modified && o.size() == size && Path.of(other.getKey()).getFileName().toString().equals(name)) {
                    e = o;
                    entries.put(key(path), o);
                    dirty = true;
                    break;
                }
            }
        }
        if (e != null && e.modified() == modified && e.size() == size) {
            hits++;
            return e.value();
        }
        return null;
    }

    /** Vrai si ce fichier était déjà en cache (avec une autre date ou taille : il a été modifié). */
    boolean known(Path path) {
        loadOnce();
        return entries.containsKey(key(path));
    }

    /** Vrai si le scan en cours a commencé avec un cache vide : premier lancement, ou cache supprimé ou périmé. */
    boolean isColdScan() {
        return coldScan;
    }

    void put(Path path, long modified, long size, Object value) {
        reads++;
        seen.add(key(path));
        entries.put(key(path), new Entry(modified, size, value));
        // une erreur d'analyse n'est pas enregistrée sur disque : le fichier sera relu au prochain lancement
        if (!(value instanceof Throwable)) {
            dirty = true;
        }
    }

    /** Début d'un scan complet du dossier des sauvegardes. */
    void beginScan() {
        loadOnce();
        seen.clear();
        coldScan = entries.isEmpty();
    }

    /** Fin du scan : oublie les fichiers qui n'ont pas été vus (supprimés ou déplacés), sans accès disque. */
    void endScan() {
        if (entries.keySet().removeIf(k -> !seen.contains(k))) {
            dirty = true;
        }
    }

    /** Statistiques du dernier scan (fichiers repris du cache, fichiers relus), remises à zéro. */
    synchronized int[] takeStats() {
        int[] s = {hits, reads};
        hits = 0;
        reads = 0;
        return s;
    }

    /** Enregistre le cache sur disque s'il a changé. */
    synchronized void save() {
        if (!dirty) {
            return;
        }
        HashMap<String, Entry> copy = new HashMap<>();
        entries.forEach((k, v) -> {
            if (!(v.value() instanceof Throwable)) {
                copy.put(k, v);
            }
        });
        try {
            Files.createDirectories(file.getParent());
            Path tmp = file.resolveSibling(file.getFileName() + ".tmp");
            try (ObjectOutputStream out = new ObjectOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
                out.writeObject(new Stored(FORMAT, codeStamp, copy));
            }
            Files.move(tmp, file, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
            dirty = false;
        } catch (IOException | RuntimeException e) {
            LOG.warn("Impossible d'enregistrer le cache des sauvegardes ({}) : {}", file, e.getMessage());
        }
    }

    private synchronized void loadOnce() {
        if (loaded) {
            return;
        }
        loaded = true;
        if (!Files.isRegularFile(file)) {
            return;
        }
        try (ObjectInputStream in = new ObjectInputStream(new BufferedInputStream(Files.newInputStream(file)))) {
            if (in.readObject() instanceof Stored s && s.format() == FORMAT && s.codeStamp() == codeStamp) {
                entries.putAll(s.entries());
                LOG.info("Cache des sauvegardes : {} fichiers repris de {}", s.entries().size(), file);
            } else {
                LOG.info("Cache des sauvegardes périmé (code d'analyse modifié) : toutes les sauvegardes seront relues");
            }
        } catch (IOException | ClassNotFoundException | RuntimeException e) {
            LOG.warn("Cache des sauvegardes illisible ({}), ignoré : {}", file, e.getMessage());
        }
    }

    private static String key(Path path) {
        return path.toAbsolutePath().normalize().toString();
    }

    /** classes d'analyse dont le code compte dans l'empreinte du cache */
    private static final String[] PARSER_CLASSES = {"D2sParser", "D2iParser", "D2iParser$StashTab", "ItemParser",
            "ParsedItem", "ParsedItem$Stat", "ParsedCharacter", "BitReader", "Huffman"};

    /**
     * Empreinte des classes d'analyse : un changement du code invalide le cache. {@code classFile} ouvre le fichier
     * {@code .class} d'une classe du paquet {@code parser}, par son nom ; package-private pour les tests.
     */
    static long codeStamp(Function<String, InputStream> classFile) {
        CRC32 crc = new CRC32();
        for (String name : PARSER_CLASSES) {
            // une classe renommée sans mettre à jour PARSER_CLASSES fait échouer le démarrage (et les tests)
            try (InputStream in = Objects.requireNonNull(classFile.apply(name), "Classe d'analyse introuvable : " + name)) {
                crc.update(in.readAllBytes());
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        }
        return crc.getValue() * 31 + FORMAT;
    }
}
