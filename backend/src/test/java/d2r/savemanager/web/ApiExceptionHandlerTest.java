package d2r.savemanager.web;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.util.List;
import java.util.Map;
import java.util.SequencedMap;

import org.junit.jupiter.api.Test;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;

import d2r.savemanager.library.ConflictException;
import d2r.savemanager.library.NotFoundException;

/**
 * Les erreurs arrivent au front sous la forme { code, message } avec le bon statut HTTP, toujours dans cet ordre :
 * le corps est une table ordonnée (Jackson sert ses clés dans l'ordre d'itération).
 */
class ApiExceptionHandlerTest {

    private final ApiExceptionHandler handler = new ApiExceptionHandler();

    private static void check(ResponseEntity<Map<String, String>> r, HttpStatus status, String code, String message) {
        assertEquals(status, r.getStatusCode());
        assertEquals(Map.of("code", code, "message", message), r.getBody());
        SequencedMap<?, ?> body = assertInstanceOf(SequencedMap.class, r.getBody(), "ordre des clés non garanti");
        assertEquals(List.of("code", "message"), List.copyOf(body.sequencedKeySet()));
    }

    @Test
    void notFound() {
        check(handler.notFound(new NotFoundException("Personnage introuvable")), HttpStatus.NOT_FOUND, "NOT_FOUND",
                "Personnage introuvable");
    }

    @Test
    void conflictKeepsItsCode() {
        check(handler.conflict(new ConflictException("GAME_RUNNING", "Le jeu est lancé")), HttpStatus.CONFLICT,
                "GAME_RUNNING", "Le jeu est lancé");
    }

    @Test
    void badRequest() {
        check(handler.badRequest(new IllegalArgumentException("Nom invalide")), HttpStatus.BAD_REQUEST, "BAD_REQUEST",
                "Nom invalide");
    }

    @Test
    void ioErrorAndMissingMessage() {
        check(handler.io(new UncheckedIOException("Disque plein", new IOException())),
                HttpStatus.INTERNAL_SERVER_ERROR, "IO_ERROR", "Disque plein");
        // un message absent devient une chaîne vide
        check(handler.badRequest(new IllegalArgumentException()), HttpStatus.BAD_REQUEST, "BAD_REQUEST", "");
    }
}
