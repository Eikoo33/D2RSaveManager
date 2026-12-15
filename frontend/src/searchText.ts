/**
 * Texte ramené à la forme comparée par les filtres (personnages, objets d'une fiche, classes) : sans accents ni
 * autres signes diacritiques, en minuscules. Les espaces sont gardés.
 */
export const normalizeSearchText = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
