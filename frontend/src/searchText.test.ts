/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { nameFilter, normalizeSearchText } from './searchText'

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

describe('filter by name', () => {
  const NAMES = ['L’Œil d’Etlich', 'Harlequin Crest', 'Mule-12']
  const found = (text: string) => NAMES.filter(nameFilter(text))

  it('wants every part of the text, in any order', () => {
    expect(found('crest harle')).toEqual(['Harlequin Crest'])
    expect(found('crest etlich')).toEqual([])
  })

  it('wants the words of one part one after the other', () => {
    expect(found("oeil d'etlich")).toEqual(['L’Œil d’Etlich'])
    expect(found("d'oeil")).toEqual([])
  })

  it('finds a part in the middle of a word, unlike the item search', () => {
    expect(['quin', 'eil', 'ule-1'].map(found)).toEqual([['Harlequin Crest'], ['L’Œil d’Etlich'], ['Mule-12']])
  })

  it('does not find words written as one, like the item search', () => {
    expect(['loeil', 'mule12'].map(found)).toEqual([[], []])
  })

  it('keeps every name without a word in the text', () => {
    expect(['', '  ', "'", ' - '].map(found)).toEqual([NAMES, NAMES, NAMES, NAMES])
  })
})
