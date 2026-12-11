import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import {
  clearPicks,
  isPickable,
  isPicked,
  pickCount,
  pickedItems,
  prunePicks,
  togglePick,
  unpick,
} from './selection'

/** objet d'un propriétaire, à un emplacement */
const rec = (id: string, location = 'inventory', ownerId = '/Azula') => ({ id, location, ownerId }) as ItemRecord

beforeEach(clearPicks)

describe("objets qu'on peut choisir pour un déplacement", () => {
  it.each(['equipped', 'mercenary', 'inventory', 'stash', 'cube', 'stash-tab-1', 'stash-tab-12'])(
    'un objet de « %s » se choisit',
    (location) => {
      expect(isPickable(rec('a', location))).toBe(true)
    },
  )

  it.each(['belt', 'corpse', 'golem', 'cursor', 'other', 'stash-runes', 'stash-gems', 'stash-materials'])(
    'un objet de « %s » ne se choisit pas',
    (location) => {
      expect(isPickable(rec('a', location))).toBe(false)
    },
  )
})

describe('sélection des objets à déplacer', () => {
  it('choisit un objet, puis le retire au second appel', () => {
    togglePick(rec('/Azula#1'))
    expect(isPicked('/Azula#1')).toBe(true)
    expect(isPicked('/Azula#2')).toBe(false)
    expect(pickCount()).toBe(1)

    togglePick(rec('/Azula#1'))
    expect(isPicked('/Azula#1')).toBe(false)
    expect(pickCount()).toBe(0)
  })

  it('garde des objets de plusieurs propriétaires, et se vide en une fois', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))
    expect(pickCount()).toBe(2)

    clearPicks()
    expect(pickCount()).toBe(0)
    expect(isPicked('/Bob#4')).toBe(false)
  })
})

describe('objets choisis, pour les déplacer', () => {
  it("les rend dans l'ordre où ils ont été choisis, tels qu'ils ont été choisis", () => {
    const shako = rec('/Bob#4', 'stash', '/Bob')
    const ring = rec('/Azula#1')
    togglePick(shako)
    togglePick(ring)

    expect(pickedItems()).toEqual([shako, ring])
  })

  it('en retire un seul, sans toucher aux autres', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))

    unpick('/Azula#1')

    expect(isPicked('/Azula#1')).toBe(false)
    expect(pickedItems().map((r) => r.id)).toEqual(['/Azula#2'])
  })
})

describe('sélection après un rechargement', () => {
  it("se vide entièrement si un objet choisi du propriétaire rechargé a disparu", () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [rec('/Azula#1')])

    expect(pickCount()).toBe(0)
  })

  it('reste telle quelle si les objets choisis du propriétaire rechargé sont toujours là', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [rec('/Azula#1'), rec('/Azula#2')])

    expect(isPicked('/Azula#1')).toBe(true)
    expect(isPicked('/Bob#4')).toBe(true)
  })

  it("ne regarde que les objets choisis du propriétaire rechargé", () => {
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [])

    expect(isPicked('/Bob#4')).toBe(true)
  })
})
