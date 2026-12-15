import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { itemTypeIcon, recordIcon } from './itemTypeIcons'

describe("icône du type d'objet", () => {
  it("prend l'image réelle quand le projet en a une", () => {
    const icon = itemTypeIcon('hax', 'weap')
    expect(icon.kind).toBe('image')
    expect(icon.kind === 'image' && icon.src.endsWith('/bases/handaxe.png')).toBe(true)
  })

  it("tient compte de la variante et de l'unique de l'objet", () => {
    const icon = itemTypeIcon('cm3', 'char', { uniqueId: 400 })
    expect(icon.kind === 'image' && icon.src.endsWith('/charms/hellfiretorch.png')).toBe(true)
  })

  it("dessine le pictogramme de la catégorie d'un objet sans image", () => {
    expect(itemTypeIcon('zzz', 'ring')).toEqual({
      kind: 'svg',
      paths: ['M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M10 9.4 l2 -4.4 2 4.4'],
    })
  })

  it("montre la variante d'image d'un charme plutôt qu'un pictogramme", () => {
    const icon = itemTypeIcon('cm1', 'char', { graphic: 1 })
    expect(icon.kind === 'image' && icon.src.endsWith('/charms/smallcharm02.png')).toBe(true)
  })

  it('prend le parchemin des objets divers pour une catégorie inconnue', () => {
    expect(itemTypeIcon('zzz', 'inconnue')).toEqual(itemTypeIcon('zzz', 'misc'))
    expect(itemTypeIcon('zzz', 'misc')).toEqual({
      kind: 'svg',
      paths: ['M6 5 h11 a2 2 0 0 1 0 4 h-1 v10 h-10 a2 2 0 0 1 0 -4 h1 Z', 'M9 10 h4', 'M9 13 h4'],
    })
  })

  it("prend l'image réelle des objets cachés : tomes, parchemins, clés, carquois, potions de lancer, quête…", () => {
    const images = Object.fromEntries(
      ['tbk', 'isc', 'key', 'aqv', 'cqv', 'gpl', 'ops', 'ear', 'bks', 'tr1', 'xyz', 'j34', 'bbb', 'mss', 'qey'].map(
        (code) => {
          const icon = itemTypeIcon(code, 'misc')
          return [code, icon.kind === 'image' && icon.src.replace(/^.*\/bases\//, '')]
        },
      ),
    )
    expect(images).toEqual({
      tbk: 'tome-blue.png',
      isc: 'scroll-red.png',
      key: 'key.png',
      aqv: 'arrows.png',
      cqv: 'bolts.png',
      gpl: 'strangling2.png',
      ops: 'oil.png',
      ear: 'ear.png',
      bks: 'scroll.png',
      tr1: 'horadricscroll.png',
      xyz: 'questpotion.png',
      j34: 'jadefigurine.png',
      bbb: 'lamesenstome.png',
      mss: 'bluecharm.png',
      qey: 'eye.png',
    })
  })

  it('dessine le pictogramme de leur catégorie pour les objets cachés sans image du jeu', () => {
    for (const code of ['bkd', 'g34', 'luv', '0sc']) expect(itemTypeIcon(code, 'misc').kind).toBe('svg')
  })
})

describe("icône d'un objet lu", () => {
  const record = (item: object) => ({ id: 'c1:7', item }) as ItemRecord

  it("est celle de son code et de sa catégorie", () => {
    expect(recordIcon(record({ code: 'hax', category: 'weap' }))).toEqual(itemTypeIcon('hax', 'weap'))
  })

  it("tient compte de l'unique et de la variante de l'objet", () => {
    expect(recordIcon(record({ code: 'cm3', category: 'char', uniqueId: 400 }))).toEqual(
      itemTypeIcon('cm3', 'char', { uniqueId: 400 }),
    )
    expect(recordIcon(record({ code: 'cm1', category: 'char', graphic: 1 }))).toEqual(
      itemTypeIcon('cm1', 'char', { graphic: 1 }),
    )
    expect(recordIcon(record({ code: 'cm1', category: 'char', graphic: 1 }))).not.toEqual(itemTypeIcon('cm1', 'char'))
  })
})
