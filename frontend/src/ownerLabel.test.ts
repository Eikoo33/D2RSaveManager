import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { ownerLabel, recordPlace } from './ownerLabel'

describe("nom d'un propriétaire dans les listes", () => {
  it("donne le nom seul d'un propriétaire actif", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: '', archived: false })).toBe('Sorcia')
  })

  it("ajoute le dossier d'archive d'un propriétaire archivé", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: 'saison-1', archived: true })).toBe('Sorcia (saison-1)')
  })
})

describe("place d'un objet lu", () => {
  const rec = (over: Partial<ItemRecord>) =>
    ({ ownerName: 'Lydia', folder: '', archived: false, locationLabel: 'Inventory', ...over }) as ItemRecord

  it('donne le propriétaire puis la place', () => {
    expect(recordPlace(rec({}))).toBe('Lydia · Inventory')
  })

  it("nomme le dossier d'archive d'un propriétaire archivé", () => {
    expect(recordPlace(rec({ folder: 'Archive', archived: true }))).toBe('Lydia (Archive) · Inventory')
  })
})
