/**
 * Text without accents nor other diacritics, in lower case, each curly apostrophe as a straight one, each no-break
 * space as a space. It is `normalize` of the backend (`d2r-core` `search.rs`).
 */
export const plainText = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
    .replaceAll('’', "'")
    .replaceAll('\u00A0', ' ')

/**
 * Text brought to the form compared by the filters (`nameFilter`, items of a sheet): `plainText`, with each ligature as
 * its two letters. The spaces are kept. No sort uses it. The item search of the backend makes the same replacements
 * (`normalize` and `word_list` of `d2r-core` `search.rs`).
 */
export const normalizeSearchText = (s: string): string =>
  plainText(s).replaceAll('œ', 'oe').replaceAll('æ', 'ae')

/** words (letters and digits) of a text, brought to the form of `normalizeSearchText`, separated by one space */
const wordList = (s: string): string =>
  normalizeSearchText(s)
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()

/**
 * Filter by name (characters, collection wall): tells whether a name holds the text typed. The text is cut like the one
 * of the item search of the backend (`word_list` and `parse_query` of `d2r-core` `search.rs`). Each part between two
 * spaces must be in the name, in any order. The words of one part, such as `l'oeil`, must follow each other. Unlike the
 * item search, a part is found in the middle of a word too. A text without words keeps every name.
 */
export function nameFilter(text: string): (name: string) => boolean {
  const parts = normalizeSearchText(text).split(/\s+/).map(wordList)
  return (name) => {
    const words = wordList(name)
    return parts.every((part) => words.includes(part))
  }
}
