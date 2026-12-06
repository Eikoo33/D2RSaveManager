package d2r.savemanager.config;

import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.web.servlet.config.annotation.CorsRegistry;
import org.springframework.web.servlet.config.annotation.WebMvcConfigurer;

import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;

@Configuration
public class GameDataConfig implements WebMvcConfigurer {

    @Bean
    public GameData gameData() {
        return new GameData();
    }

    @Bean
    public D2sParser d2sParser(GameData data) {
        return new D2sParser(data);
    }

    @Bean
    public D2iParser d2iParser(GameData data) {
        return new D2iParser(data);
    }

    @Bean
    public ItemDescriber itemDescriber(GameData data) {
        return new ItemDescriber(data);
    }

    /** Le front de développement (Vite) tourne sur un autre port. */
    @Override
    public void addCorsMappings(CorsRegistry registry) {
        registry.addMapping("/api/**")
                .allowedOriginPatterns("http://localhost:*", "http://127.0.0.1:*")
                .allowedMethods("GET", "POST", "PUT", "PATCH", "DELETE");
    }
}
