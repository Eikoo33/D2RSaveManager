/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import type { DamageLine, ItemRecord, SourceLine, Status } from '../../../api'
import { provideSourceTones } from '../../../charmTones'
import { skillLine } from '../../../statValues.fixture'
import { store } from '../../../store'
import StatSources from './StatSources.vue'

/** item record with only its identifier and what the tone reads */
const record = (id: string, category: string, uniqueId: number | null = null) =>
  ({ id, item: { category, uniqueId } }) as unknown as ItemRecord

const line = (over: Partial<SourceLine>): SourceLine => ({
  kind: 'item',
  name: null,
  pieces: null,
  itemId: null,
  value: 1,
  ...over,
})

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('StatSources', () => {
  it('colours the whole line of a charm source; the base and the other items keep their colour', () => {
    const lines = [
      line({ kind: 'base', value: 10 }),
      line({ name: 'Grand Charm', itemId: 'c' }),
      line({ name: 'Hellfire Torch', itemId: 't' }),
      line({ name: 'Annihilus', itemId: 'a' }),
      line({ name: 'Shako', itemId: 's' }),
    ]
    const Sheet = defineComponent(() => {
      provideSourceTones(
        ref([record('c', 'char'), record('t', 'char', 400), record('a', 'char', 381), record('s', 'helm')]),
      )
      return () => h(StatSources, { lines, total: 14 })
    })
    const rows = mount(Sheet).findAll('tbody tr')
    expect(rows.map((r) => r.classes().filter((c) => c.startsWith('tone-')))).toEqual([
      [],
      ['tone-charm'],
      ['tone-torch'],
      ['tone-annihilus'],
      [],
      [],
    ])
  })

  it('names the skill that gives a part of a value, with its level, in English and in French', () => {
    const lines = [line({ kind: 'base', value: 100 }), skillLine('Levitate', 5, 60)]
    const labels = () =>
      mount(StatSources, { props: { lines, total: 160, enhanced: 'attackRating' } })
        .findAll('tbody tr')
        .map((tr) => tr.findAll('th, td').map((c) => c.text()))
    expect(labels()[1]).toEqual(['Levitate (level 5)', '+60'])
    store.status = { language: 'fr' } as Status
    expect(labels()[1]).toEqual(['Levitate (niveau 5)', '+60'])
  })

  it('names a statistic in the language of the items, like its row, the other labels in the interface', () => {
    // a source of damage only
    const strength = { kind: 'strength', name: null, pieces: null, itemId: null, min: 1, max: 4 } as const
    const lines = [
      line({ kind: 'base' }),
      strength,
      line({ kind: 'dexterity' }),
      line({ kind: 'percent' }),
      line({ kind: 'ownSetBonus', name: 'Shako' }),
      skillLine('Levitate', 5, 60),
    ]
    const labels = () =>
      mount(StatSources, { props: { lines, total: 65, enhanced: 'defense' } })
        .findAll('tbody th')
        .map((th) => th.text())
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(labels()).toEqual([
      'Base',
      'Strength',
      'Dexterity',
      'Défense améliorée',
      'Shako (bonus de set)',
      'Levitate (niveau 5)',
      'Total',
    ])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(labels()).toEqual([
      'Base',
      'Force',
      'Dextérité',
      'Enhanced defense',
      'Shako (set bonus)',
      'Levitate (level 5)',
      'Total',
    ])
  })

  it('says that the bonus of an aura that is not active is a passive one, with its points instead of its level', () => {
    const lines = [
      { ...skillLine('Resist Fire', 23, 10), passiveAuraPoints: 20 },
      { ...skillLine('Blessed Aim', 4, 5), passiveAuraPoints: 1 },
      skillLine('Penetrate', 20, 60),
    ]
    const labels = () =>
      mount(StatSources, { props: { lines, total: 75 } })
        .findAll('tbody tr:not(.total) th')
        .map((th) => th.text())
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(labels()).toEqual([
      'Resist Fire, passive bonus (20 base points)',
      'Blessed Aim, passive bonus (1 base point)',
      'Penetrate (level 20)',
    ])
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(labels()).toEqual([
      'Resist Fire, bonus passif (20 points de base)',
      'Blessed Aim, bonus passif (1 point de base)',
      'Penetrate (niveau 20)',
    ])
  })

  it('names an aura with its level and where it comes from, in the language of the interface', () => {
    const lines = (['own', 'item', 'mercenary', 'mercenaryItem'] as const).map((origin) => ({
      ...skillLine('Might', 18, 40),
      origin,
    }))
    const labels = () =>
      mount(StatSources, { props: { lines, total: 160 } })
        .findAll('tbody tr:not(.total) th')
        .map((th) => th.text())
    expect(labels()).toEqual([
      'Might (level 18, character)',
      'Might (level 18, item)',
      'Might (level 18, mercenary)',
      'Might (level 18, item of the mercenary)',
    ])
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(labels()).toEqual([
      'Might (niveau 18, personnage)',
      'Might (niveau 18, objet)',
      'Might (niveau 18, mercenaire)',
      'Might (niveau 18, objet du mercenaire)',
    ])
  })

  it('names the types of a damage in the language of the items, the other labels in the interface', () => {
    const part = { min: 1, max: 4, sources: [] }
    const damage: DamageLine[] = [
      { ...part, kind: 'physical', seconds: null },
      { ...part, kind: 'fire', seconds: null },
      { ...part, kind: 'cold', seconds: null },
      { ...part, kind: 'lightning', seconds: null },
      { ...part, kind: 'poison', seconds: 3 },
      { ...part, kind: 'magic', seconds: null },
    ]
    damage[0]!.sources = [{ kind: 'percent', name: null, pieces: null, itemId: null, min: 1, max: 4 }]
    const labels = () =>
      mount(StatSources, { props: { damage, total: { min: 5, max: 20 }, enhanced: 'damage' } })
        .findAll('tbody th')
        .map((th) => th.text())
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(labels()).toEqual([
      'Physical damage',
      'Dégâts améliorés',
      'Fire damage',
      'Cold damage',
      'Lightning damage',
      'Poison damage (3 s)',
      'Magic damage',
      'Total',
    ])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(labels()).toEqual([
      'Dégâts physiques',
      'Enhanced damage',
      'Dégâts de feu',
      'Dégâts de froid',
      'Dégâts de foudre',
      'Dégâts de poison (3 s)',
      'Dégâts magiques',
      'Total',
    ])
  })

  it.each([
    ['en', 4, 'Poison damage (0.4 s)'],
    ['fr', 4, 'Dégâts de poison (0,4 s)'],
    ['en', 0, 'Poison damage (0 s)'],
  ] as const)('gives a poison of less than a second in tenths, in the format of the language: %s, %i', (lang, tenths, name) => {
    store.status = { language: lang, itemLanguage: lang } as Status
    const damage: DamageLine[] = [{ kind: 'poison', min: 60, max: 80, seconds: 0, tenths, sources: [] }]
    const w = mount(StatSources, { props: { damage, total: { min: 60, max: 80 } } })
    expect(w.get('tr.section th').text()).toBe(name)
  })

  it('names the percent of an element as the items do, in the language of the interface', () => {
    const percent = { kind: 'percent', name: null, pieces: null, itemId: null, min: 1, max: 4 } as const
    const part = { min: 1, max: 4, sources: [percent] }
    const damage: DamageLine[] = [
      { ...part, kind: 'fire', seconds: null },
      { ...part, kind: 'cold', seconds: null },
      { ...part, kind: 'lightning', seconds: null },
      { ...part, kind: 'poison', seconds: 3 },
      { ...part, kind: 'magic', seconds: null },
    ]
    const labels = () =>
      mount(StatSources, { props: { damage, total: { min: 4, max: 16 }, enhanced: 'damage' } })
        .findAll('tbody tr.sub th')
        .map((th) => th.text())
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(labels()).toEqual([
      '% to Fire Skill Damage',
      '% to Cold Skill Damage',
      '% to Lightning Skill Damage',
      '% to Poison Skill Damage',
      '% to Magic Skill Damage',
    ])
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(labels()).toEqual([
      '% aux dégâts de Feu',
      '% aux dégâts de Froid',
      '% aux dégâts de Foudre',
      '% aux dégâts de Poison',
      '% aux dégâts magiques',
    ])
  })

  it('names the skill that gives a part of a damage, with its level', () => {
    const { value: _, ...skill } = skillLine('Levitate', 5, 0)
    const damage = [
      { kind: 'physical', min: 41, max: 82, seconds: null, sources: [{ ...skill, min: 41, max: 82 }] },
    ] as DamageLine[]
    const w = mount(StatSources, { props: { damage, total: { min: 41, max: 82 }, enhanced: 'damage' } })
    expect(w.findAll('tbody tr.sub').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
      ['Levitate (level 5)', '+41', '+82'],
    ])
  })

  it('names the skill of a synergy, with the points invested in it, in the language of the interface', () => {
    const synergy = { kind: 'synergy', pieces: null, itemId: null, min: 10, max: 12 } as const
    const sources = [
      { ...synergy, name: 'Teeth', points: 20 },
      { ...synergy, name: 'Bone Spear', points: 1 },
    ]
    const damage: DamageLine[] = [{ kind: 'magic', min: 20, max: 24, seconds: null, sources }]
    const rows = () =>
      mount(StatSources, { props: { damage, total: { min: 20, max: 24 } } })
        .findAll('tbody tr.sub')
        .map((tr) => tr.findAll('th, td').map((c) => c.text()))
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(rows()).toEqual([
      ['Teeth, synergy (20 base points)', '+10', '+12'],
      ['Bone Spear, synergy (1 base point)', '+10', '+12'],
    ])
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(rows().map((row) => row[0])).toEqual([
      'Teeth, synergie (20 points de base)',
      'Bone Spear, synergie (1 point de base)',
    ])
  })
})
