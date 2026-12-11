import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, Status } from '../api'
import { itemTypeIcon } from '../itemTypeIcons'
import { store } from '../store'
import { clearPicks, togglePick } from '../selection'
import EquipmentDoll, { type DollSlot } from './EquipmentDoll.vue'

/** objet équipé à l'emplacement `x` du jeu */
function equipped(id: string, x: number, over: Partial<DescribedItem> = {}): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'unique',
    runeword: false,
    ethereal: false,
    invWidth: 1,
    invHeight: 3,
    ...over,
  } as DescribedItem
  return { id, x, y: 0, location: 'equipped', item } as ItemRecord
}

const SLOTS: DollSlot[] = [
  { key: 'head', locations: [1], x: 3, y: 0, w: 2, h: 2 },
  { key: 'rhand', locations: [4, 11], x: 0, y: 1, w: 2, h: 4 },
  { key: 'neck', locations: [2], x: 5, y: 1, w: 1, h: 1 },
]

const doll = (items: ItemRecord[], extra: { weaponSet?: number; selectedId?: string } = {}) =>
  mount(EquipmentDoll, { props: { items, slots: SLOTS, cols: 8, rows: 7, ...extra } })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("poupée d'équipement", () => {
  it('dessine chaque emplacement à sa place, vide avec son nom en infobulle', () => {
    const w = doll([])
    expect(w.get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(w.findAll('.slot').map((s) => [s.attributes('style'), s.attributes('title')])).toEqual([
      ['grid-column: 4 / span 2; grid-row: 1 / span 2;', 'Head'],
      ['grid-column: 1 / span 2; grid-row: 2 / span 4;', 'Right hand'],
      ['grid-column: 6 / span 1; grid-row: 2 / span 1;', 'Amulet'],
    ])
    expect(w.find('button').exists()).toBe(false)
  })

  it('nomme les emplacements vides en français', () => {
    store.status = { language: 'fr' } as Status
    expect(doll([]).findAll('.slot').map((s) => s.attributes('title'))).toEqual(['Tête', 'Main droite', 'Amulette'])
  })

  it("montre l'objet équipé avec son nom, sa qualité, son image, et le choisit au clic", async () => {
    const helm = equipped('h', 1, {
      code: 'zzz',
      category: 'helm',
      quality: 'set',
      ethereal: true,
      invWidth: 2,
      invHeight: 2,
    })
    const w = doll([helm], { selectedId: 'h' })
    const slot = w.findAll('.slot')[0]
    expect(slot.attributes('title')).toBeUndefined()
    const tile = slot.get('button.tile')
    expect(tile.attributes('title')).toBe('Objet h')
    expect(tile.classes()).toEqual(['tile', 'q-set', 'sel', 'eth'])
    // taille d'inventaire égale à l'emplacement : toute la place
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
    expect(tile.find('img').exists()).toBe(false)
    const helmIcon = itemTypeIcon('zzz', 'helm')
    const paths = tile.findAll('svg path').map((p) => p.attributes('d'))
    expect(paths).toEqual(helmIcon.kind === 'svg' ? helmIcon.paths : [])
    await tile.trigger('click')
    expect(w.emitted('select')).toEqual([[helm]])
  })

  it("garde la taille d'inventaire d'une arme plus petite que l'emplacement des mains, centrée", () => {
    const w = doll([equipped('a', 4)])
    const tile = w.findAll('.slot')[1].get('button.tile')
    expect(tile.classes()).toEqual(['tile', 'q-unique'])
    expect(tile.attributes('style')).toBe(
      'width: calc((100% - 3px) / 2 * 1 + 0px); height: calc((100% - 9px) / 4 * 3 + 6px);',
    )
    expect(tile.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
  })

  it("remplit l'emplacement pour un objet de taille inconnue ou trop grand", () => {
    const amulet = equipped('n', 2, { invWidth: null, invHeight: 5 })
    const tile = doll([amulet]).findAll('.slot')[2].get('button.tile')
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
  })

  it("montre les armes du jeu d'armes choisi ; un emplacement sans second jeu garde son objet", () => {
    const items = [equipped('a', 4), equipped('b', 11, { runeword: true }), equipped('h', 1)]
    const titles = (ws?: number) =>
      doll(items, ws === undefined ? {} : { weaponSet: ws })
        .findAll('button.tile')
        .map((b) => b.attributes('title'))
    expect(titles()).toEqual(['Objet h', 'Objet a'])
    expect(titles(0)).toEqual(['Objet h', 'Objet a'])
    expect(titles(1)).toEqual(['Objet h', 'Objet b'])
    expect(doll(items, { weaponSet: 1 }).findAll('button.tile')[1].classes()).toContain('q-runeword')
  })
})

describe("objets choisis pour un déplacement, sur la poupée", () => {
  afterEach(clearPicks)

  it("marque l'objet équipé choisi, et lui seul", async () => {
    const head = equipped('h', 1)
    const weapon = equipped('a', 4)
    const w = doll([head, weapon])
    expect(w.findAll('.tile.picked')).toHaveLength(0)

    togglePick({ ...head, ownerId: '/Azula' })
    await w.vm.$nextTick()

    expect(w.findAll('.tile.picked').map((t) => t.attributes('title'))).toEqual(['Objet h'])
  })
})
