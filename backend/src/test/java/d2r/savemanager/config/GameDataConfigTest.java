package d2r.savemanager.config;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;

import java.io.IOException;
import java.io.InputStream;
import java.util.List;
import java.util.Map;

import org.junit.jupiter.api.Test;
import org.springframework.web.cors.CorsConfiguration;
import org.springframework.web.servlet.config.annotation.CorsRegistry;

import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.ParsedCharacter;
import d2r.savemanager.parser.ParsedItem;

/** Beans de GameDataConfig appelés directement, sans contexte Spring. */
class GameDataConfigTest {

    private static final GameDataConfig CONFIG = new GameDataConfig();
    private static final GameData DATA = CONFIG.gameData();

    private static byte[] reference(String name) throws IOException {
        try (InputStream in = GameDataConfigTest.class.getResourceAsStream("/saves/" + name)) {
            return in.readAllBytes();
        }
    }

    @Test
    void gameDataIsLoaded() {
        assertEquals("rune", DATA.item("r30").category());
    }

    @Test
    void parsersAndDescriberUseTheGivenGameData() throws IOException {
        ParsedCharacter lydia = CONFIG.d2sParser(DATA).parse(reference("Lydia.d2s"));
        assertEquals("Lydia", lydia.name);
        assertFalse(CONFIG.d2iParser(DATA).parse(reference("ModernSharedStashSoftCoreV2.d2i")).isEmpty());
        ParsedItem first = lydia.items.get(0);
        assertEquals(first.code, CONFIG.itemDescriber(DATA).describe(first, Language.EN, lydia.level).code());
    }

    @Test
    void theApiAcceptsTheLocalDevelopmentFront() {
        ExposedCorsRegistry registry = new ExposedCorsRegistry();
        CONFIG.addCorsMappings(registry);

        Map<String, CorsConfiguration> configs = registry.configurations();
        assertEquals(List.of("/api/**"), List.copyOf(configs.keySet()));
        CorsConfiguration api = configs.get("/api/**");
        assertEquals("http://localhost:5173", api.checkOrigin("http://localhost:5173"));
        assertEquals("http://127.0.0.1:5193", api.checkOrigin("http://127.0.0.1:5193"));
        assertNull(api.checkOrigin("http://example.com"));
        assertEquals(List.of("GET", "POST", "PUT", "PATCH", "DELETE"), api.getAllowedMethods());
    }

    /** CorsRegistry dont les correspondances déclarées sont lisibles par le test. */
    private static final class ExposedCorsRegistry extends CorsRegistry {
        Map<String, CorsConfiguration> configurations() {
            return getCorsConfigurations();
        }
    }
}
