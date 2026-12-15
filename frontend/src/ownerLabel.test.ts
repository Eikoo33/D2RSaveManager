import { describe, expect, it } from 'vitest'
import { ownerLabel } from './ownerLabel'

describe("nom d'un propriétaire dans les listes", () => {
  it("donne le nom seul d'un propriétaire actif", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: '', archived: false })).toBe('Sorcia')
  })

  it("ajoute le dossier d'archive d'un propriétaire archivé", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: 'saison-1', archived: true })).toBe('Sorcia (saison-1)')
  })
})
