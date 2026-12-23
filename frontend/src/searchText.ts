/**
 * Text brought to the form compared by the filters (characters, items of a sheet, classes): without accents nor other
 * diacritics, in lower case. The spaces are kept.
 */
export const normalizeSearchText = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
