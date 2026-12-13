import { describe, expect, it } from 'vitest'
import { itemIcon, itemImage } from './itemIcons'

/** dossier et nom de fichier de l'image, sans le reste de l'URL */
const file = (url: string | undefined) => url?.split('/').slice(-2).join('/')

describe('icônes des runes, gemmes et matériaux', () => {
  it("donne l'image nommée par le code", () => {
    expect(file(itemIcon('r01'))).toBe('items/r01.png')
    expect(file(itemIcon('gpv'))).toBe('items/gpv.png')
  })

  it("n'en a pas pour une arme ou un code inconnu", () => {
    expect(itemIcon('hax')).toBeUndefined()
    expect(itemIcon('zzz')).toBeUndefined()
  })
})

describe("image réelle d'un objet", () => {
  it("prend l'icône d'une rune, même si un unique est indiqué", () => {
    expect(file(itemImage('r33', { uniqueId: 0 }))).toBe('items/r33.png')
  })

  it("prend l'image de la base d'une arme ou d'une potion, partagée entre plusieurs codes", () => {
    expect(file(itemImage('hax'))).toBe('bases/handaxe.png')
    expect(file(itemImage('lsd'))).toBe('bases/longsword.png')
    expect(file(itemImage('hp1'))).toBe('bases/minorhealing.png')
  })

  it("prête aux anciennes potions et aux potions complètes l'image d'une potion du jeu ; l'Elixir n'en a pas", () => {
    expect(file(itemImage('rps'))).toBe('bases/healing.png')
    expect(file(itemImage('bps'))).toBe('bases/mana.png')
    expect(file(itemImage('hpf'))).toBe('bases/superhealing.png')
    expect(file(itemImage('rpl'))).toBe('bases/superhealing.png')
    expect(file(itemImage('mpf'))).toBe('bases/supermana.png')
    expect(file(itemImage('bpl'))).toBe('bases/supermana.png')
    expect(itemImage('elx')).toBeUndefined()
  })

  it("n'a pas d'image pour un code inconnu", () => {
    expect(itemImage('zzz')).toBeUndefined()
    expect(itemImage('zzz', { uniqueId: 999, setItemId: 999 })).toBeUndefined()
  })

  it("prend l'image propre d'un unique ou d'une pièce de set, l'unique en priorité", () => {
    expect(file(itemImage('hax', { uniqueId: 0 }))).toBe('uniques/thegnasher.png')
    expect(file(itemImage('hax', { setItemId: 132 }))).toBe('uniques/banes_spire_graphic3.png')
    expect(file(itemImage('hax', { uniqueId: 0, setItemId: 132 }))).toBe('uniques/thegnasher.png')
  })

  it("garde l'image de la base pour un unique ou un set sans image propre", () => {
    expect(file(itemImage('hax', { uniqueId: 2 }))).toBe('bases/handaxe.png')
    expect(file(itemImage('hax', { setItemId: 0 }))).toBe('bases/handaxe.png')
    expect(file(itemImage('hax', { uniqueId: null, setItemId: null }))).toBe('bases/handaxe.png')
  })

  it('choisit la variante lue dans la sauvegarde pour un charme, un anneau, une amulette ou un joyau', () => {
    expect(file(itemImage('cm1'))).toBe('charms/smallcharm01.png')
    expect(file(itemImage('cm1', { graphic: 2 }))).toBe('charms/smallcharm03.png')
    expect(file(itemImage('cm2', { graphic: 1 }))).toBe('charms/mediumcharm02.png')
    expect(file(itemImage('cm3', { graphic: 0 }))).toBe('charms/largecharm03.png')
    expect(file(itemImage('cs2', { graphic: 2 }))).toBe('charms/largecharm01.png')
    expect(file(itemImage('rin', { graphic: 3 }))).toBe('jewelry/ring1.png')
    expect(file(itemImage('amu', { graphic: null }))).toBe('jewelry/amu1.png')
    expect(file(itemImage('jew', { graphic: 5 }))).toBe('jewelry/jewel06.png')
  })

  it('reprend les variantes au début au-delà de la dernière', () => {
    expect(file(itemImage('rin', { graphic: 5 }))).toBe('jewelry/ring3.png')
    expect(file(itemImage('amu', { graphic: 4 }))).toBe('jewelry/amu2.png')
  })

  it("prend l'image propre d'un charme ou d'une amulette unique plutôt que sa variante", () => {
    expect(file(itemImage('cm3', { uniqueId: 400, graphic: 1 }))).toBe('charms/hellfiretorch.png')
    expect(file(itemImage('amu', { uniqueId: 302, graphic: 0 }))).toBe('jewelry/amu2.png')
  })

  it('garde la variante pour un unique sans image propre dans les charmes et bijoux', () => {
    expect(file(itemImage('rin', { uniqueId: 0, graphic: 1 }))).toBe('jewelry/ring4.png')
    expect(file(itemImage('cm1', { setItemId: 132 }))).toBe('charms/smallcharm01.png')
  })
})
