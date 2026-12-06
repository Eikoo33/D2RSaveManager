package d2r.savemanager.describe;

import java.util.List;

/**
 * Objet décrit, prêt à être affiché ou recherché.
 */
public record DescribedItem(
        String name,
        String baseName,
        String code,
        String category,
        String categoryLabel,
        String quality,
        String qualityLabel,
        String tier,
        boolean runeword,
        boolean ethereal,
        boolean identified,
        int itemLevel,
        Integer levelReq,
        Integer defense,
        Integer durability,
        Integer maxDurability,
        Integer quantity,
        int sockets,
        List<String> properties,
        List<String> setBonuses,
        List<DescribedItem> socketed) {
}
