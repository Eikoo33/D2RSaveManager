import { describe, expect, it } from 'vitest'
import { normalizeSearchText } from './searchText'

describe('normalised search text', () => {
  it('puts in lower case', () => {
    expect(normalizeSearchText('Harlequin CREST')).toBe('harlequin crest')
  })

  it('removes the accents and the other diacritics', () => {
    expect(normalizeSearchText('Épée de Maître, Ça où ñ')).toBe('epee de maitre, ca ou n')
  })

  it('keeps the spaces, the digits and the punctuation', () => {
    expect(normalizeSearchText('  +2 à  Sorcière ')).toBe('  +2 a  sorciere ')
  })
})
