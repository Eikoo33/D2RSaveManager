import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ReferenceItem, Status } from '../api'
import { itemTypeIcon } from '../itemTypeIcons'
import { PARTLY_DESCRIBED, referenceItem, SET_WEAPON, TWO_DAMAGES, UNIQUE_ARMOUR } from '../referenceItem.fixture'
import { store } from '../store'
import ReferenceItemText from './ReferenceItemText.vue'

const show = (item: ReferenceItem) => mount(ReferenceItemText, { props: { item } })

/** texts of the lines of the base */
const lines = (item: ReferenceItem) =>
  show(item)
    .findAll('.line')
    .map((l) => l.text())

beforeEach(() => {
  // the interface in French, the items in English: the text follows the language of the items
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

describe('text of a reference item', () => {
  it.each([
    [UNIQUE_ARMOUR, "Arkaine's Valor", 'Balrog Skin', 'q-unique', 'Unique · Body armor · Elite'],
    [SET_WEAPON, "Immortal King's Stone Crusher", 'Ogre Maul', 'q-set', 'Set · Weapons · Elite'],
    [referenceItem(), 'Bloodletter', 'Gladius', 'q-unique', 'Unique · Weapons'],
  ])('starts with the name and the base in the colour of the quality, then what it is (%#)', (...args) => {
    const [item, name, base, quality, meta] = args
    const w = show(item)
    expect([w.get('.name').text(), w.get('.name').classes()]).toEqual([name, ['name', quality]])
    expect([w.get('.base').text(), w.get('.base').classes()]).toEqual([base, ['base', quality]])
    expect(w.get('.meta').text()).toBe(meta)
  })

  it('shows the picture of the item at the scale of its inventory size, before its name', () => {
    const picture = show(UNIQUE_ARMOUR).get('.tooltip > :first-child')
    expect(picture.classes()).toEqual(['picture', 'q-unique'])
    expect(picture.attributes('style')).toBe('width: 56px; height: 84px;')
    expect(picture.get('img').attributes('src')).toMatch(/\.png$/)
  })

  it('draws the pictogram of the category when the item has no picture', () => {
    const icon = itemTypeIcon('zzz', 'weap')
    // Bloodletter has a picture of its own, whatever its base
    const paths = show(referenceItem({ uniqueId: null })).findAll('.picture svg path')
    expect(paths.map((p) => p.attributes('d'))).toEqual(icon.kind === 'svg' ? icon.paths : [])
  })

  it.each<[string, Partial<ReferenceItem>, string]>([
    ['the defense of the base', { defense: { min: 410, max: 517 } }, 'Defense: 410-517'],
    ['a defense that does not vary', { defense: { min: 5, max: 5 } }, 'Defense: 5'],
    ['the damage in one hand', { oneHandDamage: { min: 25, max: 65 } }, 'One-Hand Damage: 25 to 65'],
    ['the damage in two hands', { twoHandDamage: { min: 58, max: 115 } }, 'Two-Hand Damage: 58 to 115'],
    ['the durability', { maxDurability: 60 }, 'Durability: 60 of 60'],
    ['the class', { requiredClass: { id: 2, name: 'Necromancer' } }, '(Necromancer Only)'],
    ['the dexterity', { dexterityReq: 110 }, 'Required Dexterity: 110'],
    ['the strength', { strengthReq: 189 }, 'Required Strength: 189'],
    ['the level', { levelReq: 81 }, 'Required Level: 81'],
    ['the sockets, a fixed number', { sockets: { min: 2, max: 2 } }, 'Sockets: 2'],
    ['the sockets, a range', { sockets: { min: 1, max: 3 } }, 'Sockets: 1-3'],
    ['the ethereal state', { ethereal: true }, 'Ethereal (Cannot be Repaired)'],
  ])('gives %s on a line of its own', (_what, over, line) => {
    expect(lines(referenceItem(over))).toEqual([line])
  })

  it('keeps the order of the game, and writes nothing for what the item does not have', () => {
    expect(lines(TWO_DAMAGES)).toEqual([
      'One-Hand Damage: 25 to 65',
      'Two-Hand Damage: 58 to 115',
      'Required Dexterity: 110',
      'Required Strength: 189',
      'Required Level: 81',
    ])
    expect(lines(referenceItem())).toEqual([])
  })

  it('writes the properties in their order, and marks the ones whose value varies', () => {
    const properties = show(UNIQUE_ARMOUR).findAll('.props > div')
    expect(properties.map((p) => [p.text(), p.classes('variable')])).toEqual([
      ['+(1-2) to All Skills', true],
      ['+30% Faster Hit Recovery', false],
      ['+(150-180)% Enhanced Defense', true],
      ['+0.5 to Vitality per level', false],
      ['Physical Damage Received Reduced by (10-15)', true],
    ])
    expect(show(referenceItem()).find('.props').exists()).toBe(false)
  })

  it('writes the set bonuses under what they ask for, in the order of the backend', () => {
    const groups = show(SET_WEAPON).findAll('.set')
    expect(groups.map((g) => g.findAll('div').map((line) => line.text()))).toEqual([
      ['2 pieces', 'Adds 211-397 Fire Damage'],
      ['3 pieces', 'Adds 7-477 Lightning Damage'],
      ['2 pieces', '+50 to Attack Rating'],
      ['3 pieces', '+75 to Attack Rating'],
      ['Full set', '+3 to Barbarian Skill Levels', '+150 to Life', 'All Resistances +50'],
    ])
    expect(groups.map((g) => g.findAll('.set-title').length)).toEqual([1, 1, 1, 1, 1])
    expect(show(referenceItem()).find('.set').exists()).toBe(false)
  })

  it('gives a plain title to the bonuses that come without a number of pieces', () => {
    const item = referenceItem({ setBonuses: [{ full: false, lines: ['+22 to Mana'] }] })
    expect(show(item).get('.set-title').text()).toBe('Set bonuses')
  })

  it.each([
    ['en', PARTLY_DESCRIBED, '1 property could not be described.'],
    ['en', referenceItem({ undescribed: 3 }), '3 properties could not be described.'],
    ['fr', PARTLY_DESCRIBED, "1 propriété n'a pas pu être décrite."],
    ['fr', referenceItem({ undescribed: 3 }), "3 propriétés n'ont pas pu être décrites."],
  ])('ends with the number of properties that could not be described (%s, %#)', (itemLanguage, item, note) => {
    store.status = { language: itemLanguage === 'en' ? 'fr' : 'en', itemLanguage } as Status
    expect(show(item).get('.tooltip > :last-child').text()).toBe(note)
  })

  it('has no such note when every property is described', () => {
    expect(show(UNIQUE_ARMOUR).find('.undescribed').exists()).toBe(false)
  })

  it('writes its labels in the language of the items', () => {
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(lines({ ...TWO_DAMAGES, sockets: { min: 1, max: 3 } })).toEqual([
      'Dégâts à une main : 25 à 65',
      'Dégâts à deux mains : 58 à 115',
      'Dextérité requise : 110',
      'Force requise : 189',
      'Niveau requis : 81',
      'Châsses : 1-3',
    ])
    expect(show(SET_WEAPON).findAll('.set-title').map((title) => title.text())).toEqual([
      '2 pièces',
      '3 pièces',
      '2 pièces',
      '3 pièces',
      'Ensemble complet',
    ])
  })
})
