package d2r.savemanager.parser;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;

import d2r.savemanager.gamedata.GameData;

/** Sauvegardes de référence (copies de vraies sauvegardes, dans src/test/resources/saves/) et données du jeu. */
final class Fixtures {

    /** données du jeu : longues à charger, partagées par toutes les classes de test du paquet */
    static final GameData GAME_DATA = new GameData();

    private Fixtures() {
    }

    /** octets d'une sauvegarde de référence ; une copie neuve à chaque appel, que le test peut altérer */
    static byte[] save(String name) {
        try (InputStream in = Fixtures.class.getResourceAsStream("/saves/" + name)) {
            if (in == null) {
                throw new IllegalStateException("sauvegarde de test introuvable : " + name);
            }
            return in.readAllBytes();
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }
}
