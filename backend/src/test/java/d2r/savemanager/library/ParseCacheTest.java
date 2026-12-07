package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/** Cache des sauvegardes analysées : réutilisation tant que date et taille n'ont pas changé, persistance. */
class ParseCacheTest {

    @TempDir
    Path tmp;

    private Path cacheFile() {
        return tmp.resolve("data/parse-cache.bin");
    }

    @Test
    void reusesAnEntryOnlyIfDateAndSizeAreUnchanged() {
        ParseCache cache = new ParseCache(cacheFile());
        Path file = tmp.resolve("Azula.d2s");
        assertNull(cache.get(file, 100, 10));
        assertFalse(cache.known(file));
        cache.put(file, 100, 10, "analyse");
        assertEquals("analyse", cache.get(file, 100, 10));
        assertNull(cache.get(file, 101, 10));
        assertNull(cache.get(file, 100, 11));
        // modifié : déjà connu, mais à relire
        assertTrue(cache.known(file));
    }

    @Test
    void findsAMovedFileByNameDateAndSize() {
        ParseCache cache = new ParseCache(cacheFile());
        cache.put(tmp.resolve("Azula.d2s"), 100, 10, "azula");
        assertEquals("azula", cache.get(tmp.resolve("Mules/Azula.d2s"), 100, 10));
        // autre nom, ou même nom avec une autre taille : pas repris
        assertNull(cache.get(tmp.resolve("Mules/Ella.d2s"), 100, 10));
        assertNull(cache.get(tmp.resolve("Autre/Azula.d2s"), 100, 99));
    }

    @Test
    void savesAndReloadsWithoutErrors() {
        ParseCache cache = new ParseCache(cacheFile());
        cache.put(tmp.resolve("Azula.d2s"), 100, 10, "azula");
        cache.put(tmp.resolve("Casse.d2s"), 200, 20, new IllegalStateException("illisible"));
        cache.save();
        assertTrue(Files.isRegularFile(cacheFile()));

        ParseCache reloaded = new ParseCache(cacheFile());
        assertEquals("azula", reloaded.get(tmp.resolve("Azula.d2s"), 100, 10));
        // une erreur d'analyse n'est pas enregistrée : le fichier sera relu
        assertNull(reloaded.get(tmp.resolve("Casse.d2s"), 200, 20));
    }

    @Test
    void forgetsFilesNotSeenDuringAScan() {
        ParseCache cache = new ParseCache(cacheFile());
        cache.beginScan();
        assertTrue(cache.isColdScan());
        cache.put(tmp.resolve("Azula.d2s"), 1, 1, "a");
        cache.put(tmp.resolve("Ella.d2s"), 1, 1, "e");
        cache.endScan();

        cache.beginScan();
        assertFalse(cache.isColdScan());
        cache.get(tmp.resolve("Azula.d2s"), 1, 1);
        cache.endScan();
        assertTrue(cache.known(tmp.resolve("Azula.d2s")));
        assertFalse(cache.known(tmp.resolve("Ella.d2s")));
    }

    @Test
    void countsHitsAndReads() {
        ParseCache cache = new ParseCache(cacheFile());
        cache.put(tmp.resolve("Azula.d2s"), 1, 1, "a");
        cache.get(tmp.resolve("Azula.d2s"), 1, 1);
        cache.get(tmp.resolve("Azula.d2s"), 1, 1);
        assertArrayEquals(new int[] {2, 1}, cache.takeStats());
        assertArrayEquals(new int[] {0, 0}, cache.takeStats());
    }

    @Test
    void ignoresAnUnreadableCacheFile() throws IOException {
        Files.createDirectories(cacheFile().getParent());
        Files.writeString(cacheFile(), "pas un cache");
        ParseCache cache = new ParseCache(cacheFile());
        assertNull(cache.get(tmp.resolve("Azula.d2s"), 1, 1));
        cache.beginScan();
        assertTrue(cache.isColdScan());
    }
}
