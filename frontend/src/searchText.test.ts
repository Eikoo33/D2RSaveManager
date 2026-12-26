import { describe, expect, it } from 'vitest'
import { normalizeSearchText } from './searchText'

describe('normalised search text', () => {
  it('puts in lower case', () => {
    expect(normalizeSearchText('Harlequin CREST')).toBe('harlequin crest')
  })

  it('removes the accents and the other diacritics', () => {
    expect(normalizeSearchText('Épée de Maître, Ça où ñ')).toBe('epee de maitre, ca ou n')
  })

  it('writes a ligature as its two letters, whatever its case', () => {
    expect(normalizeSearchText('Œil, cœur, Ægis, nævus')).toBe('oeil, coeur, aegis, naevus')
  })

  it('writes a curly apostrophe as a straight one', () => {
    expect(normalizeSearchText('L’Arc d’Ondal')).toBe("l'arc d'ondal")
  })

  it('writes a no-break space as a space', () => {
    expect(normalizeSearchText('Sceau\u00A0: Rancœur')).toBe('sceau : rancoeur')
  })

  it('keeps the spaces, the digits and the punctuation', () => {
    expect(normalizeSearchText('  +2 à  Sorcière ')).toBe('  +2 a  sorciere ')
  })
})
