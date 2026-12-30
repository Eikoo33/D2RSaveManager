/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemSkillLine, MercenaryAura, SkillCell, SkillTree, SourceLine, Status } from '../../../api'
import { store } from '../../../store'
import fireBall from '../../../assets/skills/fireball.png'
import holyFreeze from '../../../assets/skills/holyfreeze.png'
import BackButton from '../../common/BackButton.vue'
import SkillDetails from './SkillDetails.vue'

type W = VueWrapper<InstanceType<typeof SkillDetails>>

const base = (value: number): SourceLine => ({ kind: 'base', name: null, pieces: null, itemId: null, value })
const item = (name: string, value: number): SourceLine => ({ kind: 'item', name, pieces: null, itemId: null, value })

/** skill of a tree; `over` replaces the given fields */
const cell = (over: Partial<SkillCell> = {}): SkillCell => ({
  id: 36,
  name: 'Fire Bolt',
  icon: 'nosuchskill',
  row: 1,
  column: 2,
  requiredLevel: 1,
  requires: [],
  base: 0,
  levels: [0, 0],
  sources: [[], []],
  element: null,
  ...over,
})

const FIRE_BOLT = cell({ base: 20, levels: [20, 20], sources: [[base(20)], [base(20)]] })
const WARMTH = cell({ id: 37, name: 'Warmth', row: 2, column: 3, requiredLevel: 6 })
const FIRE_BALL = cell({
  id: 47,
  name: 'Fire Ball',
  icon: 'fireball',
  row: 3,
  column: 2,
  requiredLevel: 12,
  requires: [36, 37],
  base: 20,
  element: 'fire',
  levels: [23, 21],
  sources: [
    [base(20), item('Harlequin Crest', 2), item('Spirit', 1)],
    [base(20), item('Harlequin Crest', 1)],
  ],
})
const FIRE: SkillTree = { name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, FIRE_BALL] }
const TELEPORT: ItemSkillLine = {
  id: 54,
  name: 'Teleport',
  icon: 'teleport',
  aura: false,
  levels: [1, 0],
  sources: [[item('Enigma', 1)], []],
  element: null,
}

const details = (skill: SkillCell | ItemSkillLine = FIRE_BALL, tree: SkillTree | null = FIRE, weaponSet = 0): W =>
  mount(SkillDetails, { props: { skill, tree, weaponSet } })
/** rows of the table: label then value */
const rows = (w: W) => w.findAll('table.facts tr').map((r) => [r.get('th').text(), r.get('td').text()])

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('detail of a skill', () => {
  it('shows the enlarged icon, the name of the skill and its tree', () => {
    const w = details()
    expect(w.get('img.skill-icon').attributes()).toMatchObject({ src: fireBall, alt: 'Fire Ball' })
    expect(w.get('h4').text()).toBe('Fire Ball')
    expect(w.get('.origin').text()).toBe('Fire Spells')
  })
  it('without an image, writes the name in the frame of the icon', () => {
    const w = details(FIRE_BOLT)
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('.skill-icon.no-image').text()).toBe('Fire Bolt')
  })

  it('of a tree: required level, prerequisites, points invested then level of each weapon set', () => {
    expect(rows(details())).toEqual([
      ['Type', 'Fire'],
      ['Required level', '12'],
      ['Prerequisites', 'Fire Bolt, Warmth'],
      ['Points invested', '20'],
      ['Level, weapon set I', '23'],
      ['Level, weapon set II', '21'],
    ])
  })

  it('type: the element of the damage on the first line, in the colour of the game', () => {
    const ELEMENTS = [
      ['fire', 'Fire'],
      ['cold', 'Cold'],
      ['lightning', 'Lightning'],
      ['poison', 'Poison'],
      ['magic', 'Magic'],
    ] as const
    for (const [element, text] of ELEMENTS) {
      const td = details({ ...TELEPORT, element }, null).get('table.facts tr td')
      expect([td.text(), td.classes()]).toEqual([text, ['damage', element]])
    }
  })
  it('without an element, no line of type', () => {
    expect(rows(details(FIRE_BOLT)).map((r) => r[0])).not.toContain('Type')
  })

  it('without prerequisites, no line of them', () => {
    expect(rows(details(FIRE_BOLT)).map((r) => r[0])).not.toContain('Prerequisites')
  })

  it('given by the items: says so in place of the tree, with its levels only', () => {
    const w = details(TELEPORT, null)
    expect(w.get('.origin').text()).toBe('Given by items')
    expect(rows(w)).toEqual([
      ['Level, weapon set I', '1'],
      ['Level, weapon set II', '0'],
    ])
  })

  it('aura of an item: says so in place of the tree, in the language of the interface, without points invested', () => {
    const aura: ItemSkillLine = { ...TELEPORT, aura: true, levels: [3, 0], sources: [[item('Faith', 3)], []] }
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const w = details(aura, null)
    expect(w.get('.origin').text()).toBe('Aura given by an item')
    expect(rows(w)).toEqual([
      ['Level, weapon set I', '3'],
      ['Level, weapon set II', '0'],
    ])
    expect(w.get('.composition').getComponent({ name: 'StatSources' }).props('lines')).toEqual(aura.sources[0])
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(details(aura, null).get('.origin').text()).toBe('Aura donnée par un objet')
  })

  it('marks the line of the weapon set shown', () => {
    const shown = (w: W) => w.findAll('table.facts tr.level').map((r) => r.classes().includes('shown'))
    expect(shown(details())).toEqual([true, false])
    expect(shown(details(FIRE_BALL, FIRE, 1))).toEqual([false, true])
  })
  it('details the composition of the level of the weapon set shown', () => {
    const w = details(FIRE_BALL, FIRE, 1)
    expect(w.get('.composition h5').text()).toBe('Level composition, weapon set II')
    expect(w.get('.composition').getComponent({ name: 'StatSources' }).props()).toMatchObject({
      lines: FIRE_BALL.sources[1],
      total: 21,
    })
    expect(w.get('.composition').text()).toContain('Harlequin Crest')
  })

  it('without a level in the weapon set shown, no composition', () => {
    expect(details(TELEPORT, null, 1).find('.composition').exists()).toBe(false)
    expect(details(WARMTH).find('.composition').exists()).toBe(false)
  })

  it('goes back to the summary with the same word as a quest', async () => {
    const w = details()
    expect(w.getComponent(BackButton).text()).toBe('Summary')
    await w.get('button.back').trigger('click')
    expect(w.emitted('back')).toEqual([[]])
  })

  it('composition: item name as a button that asks to show the item; base and complete set as text', async () => {
    const shako: SourceLine = { ...item('Harlequin Crest', 2), itemId: 'shako' }
    const tal: SourceLine = { ...item('Tal Rasha’s Adjudication', 1), kind: 'ownSetBonus', itemId: 'amu' }
    const set: SourceLine = { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3, itemId: null, value: 1 }
    const w = details({ ...FIRE_BALL, levels: [24, 21], sources: [[base(20), shako, tal, set], []] })
    const links = w.findAll('.composition button.link')
    expect(links.map((b) => [b.text(), b.attributes('type')])).toEqual([
      ['Harlequin Crest', 'button'],
      ['Tal Rasha’s Adjudication (set bonus)', 'button'],
    ])
    await links[1].trigger('click')
    await links[0].trigger('click')
    expect(w.emitted('pick')).toEqual([['amu'], ['shako']])
  })

  it('in French', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = details()
    expect(w.getComponent(BackButton).text()).toBe('Résumé')
    expect(rows(w)[0]).toEqual(['Type', 'Feu'])
    expect(rows(w).map((r) => r[0])).toEqual([
      'Type',
      'Niveau requis',
      'Prérequis',
      'Points investis',
      "Niveau, jeu d'armes I",
      "Niveau, jeu d'armes II",
    ])
    expect(w.get('.composition h5').text()).toBe("Composition du niveau, jeu d'armes I")
    expect(details(TELEPORT, null).get('.origin').text()).toBe('Donnée par les objets')
  })
  it('labels in the language of the interface (fr), texts of the game in the one of the items (en)', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const tal: SourceLine = { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3, itemId: null, value: 1 }
    const w = details({ ...FIRE_BALL, sources: [[base(20), tal], []] })
    expect(w.getComponent(BackButton).text()).toBe('Résumé')
    expect(w.get('.origin').text()).toBe('Fire Spells')
    expect(rows(w)).toEqual([
      ['Type', 'Fire'],
      ['Niveau requis', '12'],
      ['Prérequis', 'Fire Bolt, Warmth'],
      ['Points investis', '20'],
      ["Niveau, jeu d'armes I", '23'],
      ["Niveau, jeu d'armes II", '21'],
    ])
    expect(w.get('.composition h5').text()).toBe("Composition du niveau, jeu d'armes I")
    expect(w.get('.composition').text()).toContain('Tal Rasha’s Wrappings (3 pieces)')
    expect(details(TELEPORT, null).get('.origin').text()).toBe('Donnée par les objets')
  })
  it('labels in the language of the interface (en), texts of the game in the one of the items (fr)', () => {
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const tal: SourceLine = { kind: 'setBonus', name: 'Garde-robe de Tal Rasha', pieces: 3, itemId: null, value: 1 }
    const w = details({ ...FIRE_BALL, sources: [[base(20), tal], []] })
    expect(w.getComponent(BackButton).text()).toBe('Summary')
    expect(rows(w)).toEqual([
      ['Type', 'Feu'],
      ['Required level', '12'],
      ['Prerequisites', 'Fire Bolt, Warmth'],
      ['Points invested', '20'],
      ['Level, weapon set I', '23'],
      ['Level, weapon set II', '21'],
    ])
    expect(w.get('.composition h5').text()).toBe('Level composition, weapon set I')
    expect(w.get('.composition').text()).toContain('Garde-robe de Tal Rasha (3 pièces)')
    expect(details(TELEPORT, null).get('.origin').text()).toBe('Given by items')
  })
})

describe('detail of an aura of the items of the mercenary', () => {
  /** Holy Freeze 12 + 3: two items of the mercenary, their levels added up */
  const HOLY_FREEZE: MercenaryAura = {
    skill: 'Holy Freeze',
    name: 'Holy Freeze',
    element: 'cold',
    level: 15,
    sources: [
      { ...item('Doom', 12), itemId: 'doom' },
      { ...item('Shield', 3), itemId: 'shield' },
    ],
  }
  const aura = (a: MercenaryAura = HOLY_FREEZE): W => mount(SkillDetails, { props: { skill: a } })

  it('shows its icon, its name and "aura given by an item"', () => {
    const w = aura()
    expect(w.get('img.skill-icon').attributes()).toMatchObject({ src: holyFreeze, alt: 'Holy Freeze' })
    expect(w.get('h4').text()).toBe('Holy Freeze')
    expect(w.get('.origin').text()).toBe('Aura given by an item')
  })

  it('its type then its only level, without a weapon set nor a line of a tree', () => {
    expect(rows(aura())).toEqual([
      ['Type', 'Cold'],
      ['Level', '15'],
    ])
    expect(aura().find('tr.shown').exists()).toBe(false)
    expect(rows(aura({ ...HOLY_FREEZE, element: null }))).toEqual([['Level', '15']])
  })

  it('the composition of its level, clickable item names', async () => {
    const w = aura()
    expect(w.get('.composition h5').text()).toBe('Level composition')
    expect(w.get('.composition').getComponent({ name: 'StatSources' }).props()).toMatchObject({
      lines: HOLY_FREEZE.sources,
      total: 15,
    })
    await w.findAll('.composition button.link')[1].trigger('click')
    expect(w.emitted('pick')).toEqual([['shield']])
  })

  it('"Close" emits back', async () => {
    const w = aura()
    expect(w.findComponent(BackButton).exists()).toBe(false)
    expect(w.get('button.back').text()).toBe('Close')
    await w.get('button.back').trigger('click')
    expect(w.emitted('back')).toEqual([[]])
  })

  it('in French, the name of the game in the language of the items', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = aura()
    expect(w.get('.origin').text()).toBe('Aura donnée par un objet')
    expect(rows(w)).toEqual([
      ['Type', 'Cold'],
      ['Niveau', '15'],
    ])
    expect(w.get('.composition h5').text()).toBe('Composition du niveau')
  })
})
