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
        List<DescribedItem> socketed,
        /** set de l'objet (index de sets.txt) et son identifiant dans setitems.txt, null hors objets de set */
        String setKey,
        Integer setItemId,
        /** identifiant de l'unique dans uniqueitems.txt, null hors objets uniques */
        Integer uniqueId,
        /** taille dans l'inventaire, en cases (largeur × hauteur), toujours renseignée (celle de la base) */
        Integer invWidth,
        Integer invHeight,
        /** variante d'image de l'objet (charmes, anneaux, amulettes, joyaux), null si l'objet n'en a pas */
        Integer graphic) {

    /** Copie avec une autre quantité (piles de l'onglet matériaux du coffre partagé). */
    public DescribedItem withQuantity(Integer newQuantity) {
        return new DescribedItem(name, baseName, code, category, categoryLabel, quality, qualityLabel, tier, runeword,
                ethereal, identified, itemLevel, levelReq, defense, durability, maxDurability, newQuantity, sockets,
                properties, setBonuses, socketed, setKey, setItemId, uniqueId, invWidth, invHeight, graphic);
    }
}
