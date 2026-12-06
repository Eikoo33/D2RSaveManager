package d2r.savemanager.library;

import java.util.List;

import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.parser.ParsedItem;

/**
 * Tout ce qu'un scan a tiré d'un fichier de sauvegarde (un personnage .d2s ou un coffre partagé .d2i), pour
 * l'enregistrement en base : la fiche, la lecture brute et chaque objet, y compris ceux que l'API ne liste pas.
 *
 * @param ownerType "character" ou "stash"
 * @param ownerId   identifiant du personnage ou du coffre ("dossier/nom" ou "dossier/fichier")
 * @param file      chemin du fichier lu
 * @param modified  date de modification du fichier (ms)
 * @param size      taille du fichier (octets)
 * @param signature change dès que le fichier (ou, pour un personnage, la liste de ses fichiers) change
 * @param level     niveau du personnage (99 pour un coffre), utilisé pour décrire les objets sertis
 * @param character fiche du personnage (null pour un coffre)
 * @param stash     fiche du coffre (null pour un personnage)
 * @param parsed    lecture brute : {@code ParsedCharacter}, liste de {@code D2iParser.StashTab}, ou l'erreur
 * @param items     objets du fichier, dans l'ordre de lecture
 */
public record OwnerSource(String ownerType, String ownerId, String file, long modified, long size, String signature,
                          int level, CharacterInfo character, StashInfo stash, Object parsed,
                          List<SourceItem> items) {

    /**
     * Objet lu dans le fichier.
     *
     * @param record objet décrit, tel que l'API le sert
     * @param raw    objet brut décodé (stats, affixes, objets sertis…)
     * @param listed false pour un objet que l'API ne liste pas (potion, pile vide de l'onglet matériaux)
     */
    public record SourceItem(ItemRecord record, ParsedItem raw, boolean listed) {
    }
}
