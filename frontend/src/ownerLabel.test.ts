import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteLastSeen, ItemRecord, Status } from './api'
import { locationLabel, ownerLabel, recordPlace } from './ownerLabel'
import { store } from './store'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})
afterEach(() => {
  store.status = null
})

describe("nom d'un propriétaire dans les listes", () => {
  it("donne le nom seul d'un propriétaire actif", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: '', archived: false })).toBe('Sorcia')
  })

  it("ajoute le dossier d'archive d'un propriétaire archivé", () => {
    expect(ownerLabel({ name: 'Sorcia', folder: 'saison-1', archived: true })).toBe('Sorcia (saison-1)')
  })
})

describe("nom d'un emplacement, d'après sa clé", () => {
  it('nomme les groupes de la fiche', () => {
    const keys = ['inventory', 'stash', 'cube', 'belt', 'mercenary', 'corpse', 'golem', 'cursor', 'other']
    expect(keys.map((k) => locationLabel(k, 0))).toEqual([
      'Inventory',
      'Personal stash',
      'Horadric Cube',
      'Belt',
      'Mercenary',
      'Corpse',
      'Iron Golem',
      'Cursor',
      'Other',
    ])
  })

  it("nomme les onglets d'un coffre partagé", () => {
    const keys = ['stash-tab-1', 'stash-tab-12', 'stash-runes', 'stash-gems', 'stash-materials']
    expect(keys.map((k) => locationLabel(k, 0))).toEqual(['Tab 1', 'Tab 12', 'Runes', 'Gems', 'Materials'])
  })

  it("nomme l'emplacement d'équipement par son numéro", () => {
    expect([1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((x) => locationLabel('equipped', x))).toEqual([
      'Equipment — Head',
      'Equipment — Amulet',
      'Equipment — Body armor',
      'Equipment — Right hand',
      'Equipment — Left hand',
      'Equipment — Right ring',
      'Equipment — Left ring',
      'Equipment — Belt',
      'Equipment — Boots',
      'Equipment — Gloves',
    ])
  })

  it("nomme le jeu d'armes secondaire", () => {
    expect([11, 12].map((x) => locationLabel('equipped', x))).toEqual([
      'Equipment — Right hand (Weapon set 2)',
      'Equipment — Left hand (Weapon set 2)',
    ])
  })

  it("se contente de l'équipement pour un numéro hors du jeu (fichier abîmé)", () => {
    expect([0, 13].map((x) => locationLabel('equipped', x))).toEqual(['Equipment', 'Equipment'])
  })
})

describe("place d'un objet lu", () => {
  const rec = (over: Partial<ItemRecord>) =>
    ({ ownerName: 'Lydia', folder: '', archived: false, location: 'inventory', x: 0, ...over }) as ItemRecord

  it('donne le propriétaire puis la place', () => {
    expect(recordPlace(rec({}))).toBe('Lydia · Inventory')
  })

  it("nomme le dossier d'archive d'un propriétaire archivé", () => {
    expect(recordPlace(rec({ folder: 'Archive', archived: true }))).toBe('Lydia (Archive) · Inventory')
  })

  it('donne le même texte pour le dernier endroit où un favori a été vu', () => {
    const seen: FavouriteLastSeen = {
      ownerType: 'character',
      ownerId: 'Season 1/Lydia',
      ownerName: 'Lydia',
      folder: 'Season 1',
      archived: true,
      location: 'equipped',
      x: 10,
      y: 0,
    }
    expect(recordPlace(seen)).toBe('Lydia (Season 1) · Equipment — Gloves')
  })
})
