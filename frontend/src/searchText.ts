/**
 * Text brought to the form compared by the filters (characters, items of a sheet, collection wall): without accents nor
 * other diacritics, in lower case, each curly apostrophe as a straight one, each no-break space as a space, each
 * ligature as its two letters. The spaces are kept. No sort uses it. The item search of the backend makes the same
 * replacements (`normalize` and `word_list` of `d2r-core` `search.rs`).
 */
export const normalizeSearchText = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
    .replaceAll('’', "'")
    .replaceAll('\u00A0', ' ')
    .replaceAll('œ', 'oe')
    .replaceAll('æ', 'ae')
