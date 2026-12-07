package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.io.Serializable;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.zip.CRC32;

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

    @Test
    void ignoresACacheFileThatIsNotACache() throws IOException {
        writeObject("une chaîne sérialisée");

        assertNull(new ParseCache(cacheFile()).get(tmp.resolve("Azula.d2s"), 100, 10));
    }

    @Test
    void ignoresACacheOfAnotherFormat() throws Exception {
        saveAzula();
        rewriteStored(1, 0);

        assertNull(new ParseCache(cacheFile()).get(tmp.resolve("Azula.d2s"), 100, 10));
    }

    @Test
    void ignoresACacheOfAnotherParserCode() throws Exception {
        saveAzula();
        rewriteStored(0, 1);

        assertNull(new ParseCache(cacheFile()).get(tmp.resolve("Azula.d2s"), 100, 10));
    }

    @Test
    void keepsChangesToSaveAfterAWriteFailure() throws IOException {
        // le dossier du cache est un fichier : l'enregistrement échoue, sans exception
        Files.writeString(tmp.resolve("data"), "pas un dossier");
        ParseCache cache = new ParseCache(cacheFile());
        cache.put(tmp.resolve("Azula.d2s"), 100, 10, "azula");
        cache.save();
        assertFalse(Files.exists(cacheFile()));

        // l'obstacle levé, le cache est enregistré au prochain appel
        Files.delete(tmp.resolve("data"));
        cache.save();
        assertEquals("azula", new ParseCache(cacheFile()).get(tmp.resolve("Azula.d2s"), 100, 10));
    }

    private void saveAzula() {
        ParseCache cache = new ParseCache(cacheFile());
        cache.put(tmp.resolve("Azula.d2s"), 100, 10, "azula");
        cache.save();
        assertEquals("azula", new ParseCache(cacheFile()).get(tmp.resolve("Azula.d2s"), 100, 10));
    }

    private void writeObject(Object o) throws IOException {
        Files.createDirectories(cacheFile().getParent());
        try (ObjectOutputStream out = new ObjectOutputStream(Files.newOutputStream(cacheFile()))) {
            out.writeObject(o);
        }
    }

    /** réécrit le cache enregistré en décalant son format et l'empreinte du code d'analyse */
    private void rewriteStored(int formatDelta, long stampDelta) throws Exception {
        Object stored;
        try (ObjectInputStream in = new ObjectInputStream(Files.newInputStream(cacheFile()))) {
            stored = in.readObject();
        }
        RecordComponent[] parts = stored.getClass().getRecordComponents();
        Object[] values = new Object[parts.length];
        Class<?>[] types = new Class<?>[parts.length];
        for (int i = 0; i < parts.length; i++) {
            Method accessor = parts[i].getAccessor();
            accessor.setAccessible(true);
            values[i] = accessor.invoke(stored);
            types[i] = parts[i].getType();
        }
        // Stored(int format, long codeStamp, HashMap entries)
        values[0] = (int) values[0] + formatDelta;
        values[1] = (long) values[1] + stampDelta;
        Constructor<?> constructor = stored.getClass().getDeclaredConstructor(types);
        constructor.setAccessible(true);
        writeObject((Serializable) constructor.newInstance(values));
        assertTrue(values[2] instanceof HashMap<?, ?> map && map.size() == 1);
    }

    // --- empreinte du code d'analyse ---

    @Test
    void codeStampIsTheChecksumOfTheParserClasses() {
        // neuf classes d'analyse, chacune lue ici comme deux octets « ab »
        CRC32 crc = new CRC32();
        for (int i = 0; i < 9; i++) {
            crc.update(new byte[] {'a', 'b'});
        }

        long stamp = ParseCache.codeStamp(name -> new ByteArrayInputStream(new byte[] {'a', 'b'}));

        assertEquals(crc.getValue() * 31 + 1, stamp);
    }

    @Test
    void codeStampOfTheRealClassesIsTheOneOfTheSavedCache() throws Exception {
        saveAzula();
        Object stored;
        try (ObjectInputStream in = new ObjectInputStream(Files.newInputStream(cacheFile()))) {
            stored = in.readObject();
        }
        Method stamp = stored.getClass().getRecordComponents()[1].getAccessor();
        stamp.setAccessible(true);

        assertEquals(stamp.invoke(stored), ParseCache.codeStamp(
                name -> ParseCache.class.getResourceAsStream("/d2r/savemanager/parser/" + name + ".class")));
    }

    @Test
    void codeStampFailsOnAMissingParserClass() {
        // une classe renommée sans mettre à jour la liste ne doit pas être ignorée en silence
        NullPointerException e = assertThrows(NullPointerException.class, () -> ParseCache.codeStamp(name -> null));

        assertEquals("Classe d'analyse introuvable : D2sParser", e.getMessage());
    }

    @Test
    void codeStampFailsOnAnUnreadableParserClass() {
        IOException failure = new IOException("lecture impossible");

        UncheckedIOException e = assertThrows(UncheckedIOException.class, () -> ParseCache.codeStamp(name -> new InputStream() {
            @Override
            public int read() throws IOException {
                throw failure;
            }
        }));

        assertEquals(failure, e.getCause());
    }
}
