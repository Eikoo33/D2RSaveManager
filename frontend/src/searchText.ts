/**
 * Text brought to the form compared by the filters (characters, items of a sheet, collection wall): without accents nor
 * other diacritics, in lower case, each ligature as its two letters. The spaces are kept. No sort uses it.
 */
export const normalizeSearchText = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
    .replaceAll('œ', 'oe')
    .replaceAll('æ', 'ae')
