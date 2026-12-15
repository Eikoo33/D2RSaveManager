import { describe, expect, it } from 'vitest'
import { normalizeSearchText } from './searchText'

describe('texte de recherche normalisé', () => {
  it('met en minuscules', () => {
    expect(normalizeSearchText('Harlequin CREST')).toBe('harlequin crest')
  })

  it('retire les accents et les autres signes diacritiques', () => {
    expect(normalizeSearchText('Épée de Maître, Ça où ñ')).toBe('epee de maitre, ca ou n')
  })

  it('garde les espaces, les chiffres et la ponctuation', () => {
    expect(normalizeSearchText('  +2 à  Sorcière ')).toBe('  +2 a  sorciere ')
  })
})
