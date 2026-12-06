package d2r.savemanager.parser;

public class SaveFormatException extends RuntimeException {

    public SaveFormatException(String message) {
        super(message);
    }

    public SaveFormatException(String message, Throwable cause) {
        super(message, cause);
    }
}
