/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type {
  AuraOrigin,
  DamageKind,
  DamageLine,
  DamageSourceKind,
  SourceKind,
  SourceLine,
  StatsWithSkills,
  Status,
  WeaponStats,
} from '../../../api'
import { breakdown, skillLine, statsWithSkills, statValues, TWO_WEAPONS } from '../../../statValues.fixture'
import { store } from '../../../store'
import StatsPanel from './StatsPanel.vue'

const BASE = statValues()
const EQUIPPED = statValues({
  strength: 45,
  dexterity: 15,
  life: 1234,
  resistances: { fire: [75, 75, 15], cold: [30, -10, -70], lightning: [0, -40, -100], poison: [-10, -50, -110] },
  maxResistances: { fire: 80, cold: 75, lightning: 75, poison: 75 },
})

/** rows of the statistics, resistances left out: [label, base, with items] */
const rows = (w: ReturnType<typeof mount>) =>
  w.findAll('table.stats tbody tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))
const row = (w: ReturnType<typeof mount>, label: string) =>
  w.findAll('tbody tr').find((tr) => tr.get('th').text().startsWith(label))!
/** rows of the resistances: [label, maximum, normal, nightmare, hell], each cell "with items (base)" */
const resistances = (w: ReturnType<typeof mount>) =>
  w
    .findAll('table.resistances tbody tr')
    .map((tr) => [tr.get('.label').text(), tr.get('.max').text(), ...tr.findAll('td').map((c) => c.text())])
/** classes of the value with items of a resistance, by difficulty */
const resistanceClasses = (w: ReturnType<typeof mount>, label: string) =>
  row(w, label)
    .findAll('td .equipped')
    .map((v) => ['raised', 'lowered', 'capped'].filter((c) => v.classes(c)))

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('statistics of a wearer', () => {
  it('shows the base and the values with items of the main statistics, in the order of the screen of the game', () => {
    const w = mount(StatsPanel, {
      props: { base: BASE, equipped: EQUIPPED, points: { stat: 5, skill: 2 }, only: 'main' },
    })
    expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats'])
    expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'Base', 'With items'])
    expect(rows(w)).toEqual([
      ['Strength', '30', '45'],
      ['Dexterity', '20', '15'],
      ['Vitality', '25', '25'],
      ['Energy', '10', '10'],
      ['Stat points remaining', '5'],
      ['Skill points remaining', '2'],
      ['Stamina', '84', '84'],
      ['Life', '55', '1,234'],
      ['Mana', '10', '10'],
    ])
  })

  it('writes the remaining points once, in gold when there are some', () => {
    const w = mount(StatsPanel, {
      props: { base: BASE, equipped: EQUIPPED, points: { stat: 5, skill: 0 }, only: 'main' },
    })
    const points = (label: string) => row(w, label).findAll('td').map((c) => [c.text(), c.classes('remaining')])
    expect(points('Stat points')).toEqual([['5', true]])
    expect(points('Skill points')).toEqual([['0', false]])
    // under the values with items
    expect(row(w, 'Stat points').get('th').attributes('colspan')).toBe('2')
  })

  it('tells a value raised or lowered by the items', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'main' } })
    expect(row(w, 'Strength').get('td.equipped').classes()).toContain('raised')
    expect(row(w, 'Dexterity').get('td.equipped').classes()).toContain('lowered')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('raised')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('lowered')
  })

  it('shows the resistances of the three difficulties, with items (base), without a choice of difficulty', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'resistances' } })
    expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['resistances'])
    expect(w.find('button').exists()).toBe(false)
    expect(w.findAll('table.resistances thead th').map((c) => c.text())).toEqual([
      'with items (base)',
      'Normal',
      'Nightmare',
      'Hell',
    ])
    expect(resistances(w)).toEqual([
      ['Fire resistance', 'max 80%', '75 (0)', '75 (-40)', '15 (-100)'],
      ['Cold resistance', 'max 75%', '30 (0)', '-10 (-40)', '-70 (-100)'],
      ['Lightning resistance', 'max 75%', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Poison resistance', 'max 75%', '-10 (0)', '-50 (-40)', '-110 (-100)'],
    ])
  })

  it('colours the value with items of a resistance: raised, lowered, at its maximum', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'resistances' } })
    // fire at 75 under its maximum of 80: raised, not at the maximum
    expect(resistanceClasses(w, 'Fire')).toEqual([['raised'], ['raised'], ['raised']])
    expect(resistanceClasses(w, 'Lightning')).toEqual([[], [], []])
    expect(resistanceClasses(w, 'Poison')).toEqual([['lowered'], ['lowered'], ['lowered']])
    const capped = mount(StatsPanel, {
      props: {
        base: BASE,
        equipped: statValues({ resistances: { ...EQUIPPED.resistances, cold: [75, 75, 75] } }),
        only: 'resistances',
      },
    })
    expect(resistanceClasses(capped, 'Cold')).toEqual([
      ['raised', 'capped'],
      ['raised', 'capped'],
      ['raised', 'capped'],
    ])
    // the base in brackets keeps its muted colour
    expect(row(capped, 'Cold').findAll('td .base').every((b) => b.classes().length === 1)).toBe(true)
  })

  it('hides the rows without a value: mercenary without vitality, energy, mana, stamina nor points', () => {
    const merc = statValues({ vitality: null, energy: null, mana: null, stamina: null })
    const w = mount(StatsPanel, { props: { base: merc, equipped: merc, only: 'main' } })
    expect(rows(w).map((r) => r[0])).toEqual(['Strength', 'Dexterity', 'Life'])
  })

  describe('with an interface and items in two languages', () => {
    const detailed = { base: 1, withItems: 2, sources: [] }
    const damage: DamageLine[] = [{ kind: 'physical', min: 1, max: 4, seconds: null, sources: [] }]
    const withSkills = statsWithSkills({
      stamina: { value: 99, sources: [] },
      resistances: { ...statsWithSkills().resistances, fire: [1, 2, 3].map((value) => ({ value, sources: [] })) },
    })
    const part = (only: 'main' | 'resistances') => {
      const combat = only === 'main' ? { defense: detailed, attackRating: detailed, damage } : {}
      const points = { stat: 0, skill: 0 }
      return mount(StatsPanel, { props: { base: BASE, equipped: BASE, points, withSkills, only, ...combat } })
    }
    const headings = (w: ReturnType<typeof part>) => w.findAll('thead th').map((c) => c.text())
    const labels = (w: ReturnType<typeof part>) => w.findAll('tbody th').map((c) => c.text())

    it('names the rows and the maximums in English, the language of the items, under French headings', () => {
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      const main = part('main')
      expect(headings(main)).toEqual(['', 'Base', 'Avec objets', 'Avec compétences'])
      expect(labels(main)).toEqual([
        'Strength',
        'Dexterity',
        'Vitality',
        'Energy',
        'Stat points remaining',
        'Skill points remaining',
        'Stamina',
        'Life',
        'Mana',
        'Defense',
        'Attack rating',
        'Damage',
      ])
      const res = part('resistances')
      expect(headings(res)).toEqual(['avec objets (base)', 'Normal', 'Cauchemar', 'Enfer'])
      expect(labels(res)).toEqual([
        'Fire resistancemax 75%',
        'Avec compétences',
        'Cold resistancemax 75%',
        'Lightning resistancemax 75%',
        'Poison resistancemax 75%',
      ])
    })

    it('names the rows and the maximums in French, the language of the items, under English headings', () => {
      store.status = { language: 'en', itemLanguage: 'fr' } as Status
      const main = part('main')
      expect(headings(main)).toEqual(['', 'Base', 'With items', 'With skills'])
      expect(labels(main)).toEqual([
        'Force',
        'Dextérité',
        'Vitalité',
        'Énergie',
        'Points de stat. restants',
        'Points de compétence restants',
        'Endurance',
        'Vie',
        'Mana',
        'Défense',
        "Taux d'attaque",
        'Dégâts',
      ])
      const res = part('resistances')
      expect(headings(res)).toEqual(['with items (base)', 'Normal', 'Nightmare', 'Hell'])
      expect(labels(res)).toEqual([
        'Résistance au feumax. 75 %',
        'With skills',
        'Résistance au froidmax. 75 %',
        'Résistance à la foudremax. 75 %',
        'Résistance au poisonmax. 75 %',
      ])
    })
  })

  it('shows the main statistics and the resistances in French', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const part = (only: 'main' | 'resistances') =>
      mount(StatsPanel, { props: { base: BASE, equipped: BASE, points: { stat: 0, skill: 0 }, only } })
    const main = part('main')
    expect(main.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'Base', 'Avec objets'])
    const res = part('resistances')
    expect(res.findAll('table.resistances thead th').map((c) => c.text())).toEqual([
      'avec objets (base)',
      'Normal',
      'Cauchemar',
      'Enfer',
    ])
    expect(resistances(res)).toEqual([
      ['Résistance au feu', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance au froid', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance à la foudre', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance au poison', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
    ])
    expect(rows(main)).toEqual([
      ['Force', '30', '30'],
      ['Dextérité', '20', '20'],
      ['Vitalité', '25', '25'],
      ['Énergie', '10', '10'],
      ['Points de stat. restants', '0'],
      ['Points de compétence restants', '0'],
      ['Endurance', '84', '84'],
      ['Vie', '55', '55'],
      ['Mana', '10', '10'],
    ])
  })

  describe('detail of a value with items, on hover', () => {
    const line = (kind: SourceKind, value: number, name: string | null = null, pieces: number | null = null) => ({
      kind,
      name,
      pieces,
      itemId: null,
      value,
    })
    /** lines of the detail shown: [label, value] */
    const tip = (w: ReturnType<typeof mount>) =>
      w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

    it('shows the base, each item and the total on hover, then goes away', async () => {
      const sources = breakdown({ strength: [line('base', 30), line('item', 10, 'Shako'), line('item', 5, 'Ring')] })
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, only: 'main' } })
      expect(w.find('.sources').exists()).toBe(false)
      const cell = row(w, 'Strength').get('td.equipped')
      await cell.trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Base', '30'],
        ['Shako', '+10'],
        ['Ring', '+5'],
        ['Total', '45'],
      ])
      await cell.trigger('mouseleave')
      expect(w.find('.sources').exists()).toBe(false)
    })

    const ALL_KINDS = [
      line('base', 50),
      line('item', 399, 'Shako'),
      line('ownSetBonus', 25, 'Tal Rasha’s Fire-Spun Cloth'),
      line('setBonus', 50, 'Tal Rasha’s Wrappings', 3),
      line('percent', 813),
      line('penalty', -100),
      line('cap', -3),
    ]

    const life = () =>
      mount(StatsPanel, {
        props: { base: BASE, equipped: EQUIPPED, sources: breakdown({ life: ALL_KINDS }), only: 'main' },
      })

    it('names each kind of line and signs the shares; own bonus in set green, complete set in game gold', async () => {
      const w = life()
      await row(w, 'Life').get('td.equipped').trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Base', '50'],
        ['Shako', '+399'],
        ['Tal Rasha’s Fire-Spun Cloth (set bonus)', '+25'],
        ['Tal Rasha’s Wrappings (3 pieces)', '+50'],
        ['% of the maximum', '+813'],
        ['Difficulty penalty', '-100'],
        ['Cap', '-3'],
        ['Total', '1,234'],
      ])
      const classes = w.findAll('.sources tr').map((tr) => tr.classes())
      expect(classes).toEqual([[], [], ['q-set'], ['q-set-bonus'], [], [], [], ['total']])
    })

    it('details each cell of a resistance with its difficulty', async () => {
      const fire = [
        [line('item', 75, 'Ring')],
        [line('item', 75, 'Ring')],
        [line('item', 165, 'Ring'), line('penalty', -100)],
      ]
      const sources = breakdown({ resistances: { ...breakdown().resistances, fire } })
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, only: 'resistances' } })
      const cells = row(w, 'Fire').findAll('td')
      await cells[2].trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Ring', '+165'],
        ['Difficulty penalty', '-100'],
        ['Total', '15'],
      ])
      await cells[2].trigger('mouseleave')
      await cells[0].trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Ring', '+75'],
        ['Total', '75'],
      ])
      // a single detail at a time
      expect(w.findAll('.sources')).toHaveLength(1)
    })

    it('names and signs the line of the scrolls of the quest of Anya, in English and in French', async () => {
      const fire = [[], [], [line('base', 0), line('quest', 30), line('item', 85, 'Ring'), line('penalty', -100)]]
      const sources = breakdown({ resistances: { ...breakdown().resistances, fire } })
      const hover = async () => {
        const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, only: 'resistances' } })
        await w.findAll('table.resistances tbody tr')[0].findAll('td')[2].trigger('mouseenter')
        return tip(w)
      }
      expect(await hover()).toEqual([
        ['Base', '0'],
        ['Anya’s quest', '+30'],
        ['Ring', '+85'],
        ['Difficulty penalty', '-100'],
        ['Total', '15'],
      ])
      store.status = { language: 'fr', itemLanguage: 'fr' } as Status
      expect((await hover())[1]).toEqual(['Quête d’Anya', '+30'])
    })

    it('shows nothing for a value without a detail, and marks the ones that have one', async () => {
      const sources = breakdown({
        strength: [line('item', 15, 'Shako')],
        resistances: { ...breakdown().resistances, cold: [[line('item', 30, 'Ring')], [], []] },
      })
      const props = { base: BASE, equipped: EQUIPPED, sources, points: { stat: 1, skill: 0 } }
      const w = mount(StatsPanel, { props: { ...props, only: 'main' } })
      const res = mount(StatsPanel, { props: { ...props, only: 'resistances' } })
      expect(row(w, 'Strength').get('td.equipped').classes()).toContain('detailed')
      expect(row(res, 'Cold').findAll('td').map((c) => c.classes('detailed'))).toEqual([true, false, false])
      const dexterity = row(w, 'Dexterity').get('td.equipped')
      expect(dexterity.classes()).not.toContain('detailed')
      await dexterity.trigger('mouseenter')
      await row(res, 'Cold').findAll('td')[1].trigger('mouseenter')
      await row(w, 'Stat points').get('td.equipped').trigger('mouseenter')
      expect(w.find('.sources').exists()).toBe(false)
      expect(res.find('.sources').exists()).toBe(false)
    })

    it('pins the detail of a value with the focus, and asks to show the item clicked in it', async () => {
      const shako = { ...line('item', 15, 'Shako'), itemId: 'shako' }
      const sources = breakdown({
        strength: [shako],
        resistances: { ...breakdown().resistances, cold: [[shako], [], []] },
      })
      const parts = [
        ['main', 'Strength', '45'],
        ['resistances', 'Cold', '30'],
      ] as const
      for (const [only, label, value] of parts) {
        const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, only } })
        const button = row(w, label).get('button.value')
        // the base in brackets of a resistance is not part of the underlined value
        expect(button.text()).toBe(value)
        await button.trigger('focusin')
        await w.get('.sources button.link').trigger('click')
        expect(w.emitted('pick')).toEqual([['shako']])
      }
    })

    it('in French', async () => {
      store.status = { language: 'fr', itemLanguage: 'fr' } as Status
      const w = life()
      await row(w, 'Vie').get('td.equipped').trigger('mouseenter')
      expect(tip(w).map((r) => r[0])).toEqual([
        'Base',
        'Shako',
        'Tal Rasha’s Fire-Spun Cloth (bonus de set)',
        'Tal Rasha’s Wrappings (3 pièces)',
        '% du maximum',
        'Pénalité de difficulté',
        'Plafond',
        'Total',
      ])
    })
  })

  describe('defence, attack rating and damage', () => {
    const DEFENSE = { base: 120, withItems: 380, sources: [] }

    it('shows the defence, base and with items, in a table under the main statistics', () => {
      const w = mount(StatsPanel, {
        props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, damage: [], only: 'main' },
      })
      expect(w.findAll('table').map((t) => t.classes().join(' '))).toEqual(['stats', 'stats combat'])
      expect(w.findAll('table.combat tbody tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
        ['Defense', '120', '380'],
      ])
      expect(row(w, 'Defense').get('td.equipped').classes()).toContain('raised')
    })

    it('details the defence on hover: the share of the dexterity and the percentage of enhanced defence', async () => {
      const sources: SourceLine[] = [
        { kind: 'base', name: null, pieces: null, itemId: null, value: 120 },
        { kind: 'item', name: 'Shako', pieces: null, itemId: null, value: 200 },
        { kind: 'percent', name: null, pieces: null, itemId: null, value: 50 },
        { kind: 'dexterity', name: null, pieces: null, itemId: null, value: 10 },
      ]
      const defense = { ...DEFENSE, sources }
      const hover = async () => {
        const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, defense, damage: [], only: 'main' } })
        expect(w.find('.sources').exists()).toBe(false)
        const cell = w.get('table.combat td.equipped.detailed')
        await cell.trigger('mouseenter')
        const lines = w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))
        await cell.trigger('mouseleave')
        expect(w.find('.sources').exists()).toBe(false)
        return lines
      }
      expect(await hover()).toEqual([
        ['Base', '120'],
        ['Shako', '+200'],
        ['Enhanced defense', '+50'],
        ['Dexterity', '+10'],
        ['Total', '380'],
      ])
      store.status = { language: 'fr', itemLanguage: 'fr' } as Status
      expect((await hover()).map((r) => r[0])).toEqual(['Base', 'Shako', 'Défense améliorée', 'Dextérité', 'Total'])
    })

    it('shows the attack rating under the defence: base, with items and detail', async () => {
      const sources: SourceLine[] = [
        { kind: 'base', name: null, pieces: null, itemId: null, value: 70 },
        { kind: 'item', name: 'Doom Turn', pieces: null, itemId: 'ring', value: 104 },
        { kind: 'dexterity', name: null, pieces: null, itemId: null, value: 35 },
      ]
      const attackRating = { base: 70, withItems: 209, sources }
      const w = mount(StatsPanel, {
        props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, attackRating, only: 'main' },
      })
      const row = w.get('table.combat tbody tr:nth-child(2)')
      expect(row.findAll('th, td').map((c) => c.text())).toEqual(['Attack rating', '70', '209'])
      expect(row.get('td.equipped').classes()).toContain('raised')
      await row.get('button.value').trigger('focusin')
      expect(w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
        ['Base', '70'],
        ['Doom Turn', '+104'],
        ['Dexterity', '+35'],
        ['Total', '209'],
      ])
      await w.get('.sources button.link').trigger('click')
      expect(w.emitted('pick')).toEqual([['ring']])
    })

    it('names the percentage of the attack rating as its bonus, in English and in French', async () => {
      const sources: SourceLine[] = [{ kind: 'percent', name: null, pieces: null, itemId: null, value: 4606 }]
      const label = async () => {
        const attackRating = { base: 0, withItems: 4606, sources }
        const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, attackRating, only: 'main' } })
        await w.get('table.combat td.equipped').trigger('mouseenter')
        return w.get('.sources th').text()
      }
      expect(await label()).toBe('Attack rating bonus')
      store.status = { language: 'fr', itemLanguage: 'fr' } as Status
      expect(await label()).toBe("Bonus au taux d'attaque")
    })

    it('asks to show the item clicked in the pinned detail of the defence', async () => {
      const sources: SourceLine[] = [{ kind: 'item', name: 'Shako', pieces: null, itemId: 'shako', value: 260 }]
      const w = mount(StatsPanel, {
        props: { base: BASE, equipped: EQUIPPED, defense: { ...DEFENSE, sources }, only: 'main' },
      })
      await w.get('table.combat button.value').trigger('focusin')
      await w.get('.sources button.link').trigger('click')
      expect(w.emitted('pick')).toEqual([['shako']])
    })

    /** `seconds`: of a poison only */
    const damage = (kind: DamageKind, min: number, max: number, seconds = 1): DamageLine => ({
      min,
      max,
      sources: [],
      ...(kind === 'poison' ? { kind, seconds } : { kind, seconds: null }),
    })
    const part = (
      kind: DamageSourceKind,
      min: number,
      max: number,
      name: string | null = null,
      pieces: number | null = null,
    ) => ({
      kind,
      name,
      pieces,
      itemId: null,
      min,
      max,
    })
    const PHYSICAL: DamageLine = {
      ...damage('physical', 60, 151),
      sources: [
        part('base', 10, 20),
        part('item', 15, 45, 'Insight'),
        part('ownSetBonus', 2, 2, 'Sigon’s Gage'),
        part('setBonus', 3, 3, 'Sigon’s Complete Steel', 4),
        part('percent', 20, 51),
        part('strength', 6, 18),
        part('dexterity', 4, 12),
      ],
    }
    const FIRE: DamageLine = { ...damage('fire', 5, 15), sources: [part('item', 5, 15, 'Hellfire Torch')] }
    const DAMAGE = [
      PHYSICAL,
      FIRE,
      damage('cold', 1, 3),
      damage('lightning', 1, 1530),
      damage('poison', 30, 60, 3),
    ]
    /** row of the damage, under the defence */
    const damageRow = (w: ReturnType<typeof mount>) => w.get('table.combat tbody tr:nth-child(2)')
    const mountDamage = (damage: DamageLine[]) =>
      mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, damage, only: 'main' } })
    /** lines of the detail shown: [label, values…] */
    const tip = (w: ReturnType<typeof mount>) =>
      w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

    it('shows a single row of damage under the defence, sum of the minimums and of the maximums of every type', () => {
      const w = mountDamage(DAMAGE)
      expect(w.findAll('table.combat tbody tr')).toHaveLength(2)
      expect(damageRow(w).get('th').text()).toBe('Damage')
      // 60 + 5 + 1 + 1 + 30, 151 + 15 + 3 + 1,530 + 60; the poison counts for its total over its duration
      const cell = damageRow(w).get('td')
      expect(cell.text()).toBe('97–1,759')
      // value over the two columns (the damage has no base), in the colour of the poison
      expect(cell.classes()).toEqual(['detailed', 'damage', 'poison'])
      expect(cell.attributes('colspan')).toBe('2')
    })

    describe('colour of the row of the damage: poison, then cold, lightning and fire, as in the game', () => {
      const color = (lines: DamageLine[]) => damageRow(mountDamage(lines)).get('td').classes()
      const FIRE_13 = damage('fire', 13, 46)
      const COLD_3 = damage('cold', 3, 7)
      const LIGHTNING_1 = damage('lightning', 1, 30)
      const POISON_25 = damage('poison', 25, 25, 5)

      it.each<[string, DamageLine[], DamageKind]>([
        ['lightning only: yellow', [damage('lightning', 50, 280)], 'lightning'],
        ['fire only: red', [FIRE_13], 'fire'],
        ['a stronger fire and lightning: yellow', [FIRE_13, LIGHTNING_1], 'lightning'],
        ['with cold: blue', [FIRE_13, COLD_3, LIGHTNING_1], 'cold'],
        ['fire, lightning and poison: green', [FIRE_13, LIGHTNING_1, POISON_25], 'poison'],
        ['the four elements: green', [FIRE_13, COLD_3, LIGHTNING_1, POISON_25], 'poison'],
      ])('%s, seen in the game', (_, lines, kind) => {
        expect(color([damage('physical', 500, 2000), ...lines])).toEqual(['detailed', 'damage', kind])
      })

      it('keeps the colour of the text without an elemental damage', () => {
        expect(color([damage('physical', 10, 20)])).toEqual(['detailed'])
      })

      describe('with Enchant active, as in the game', () => {
        /** classes of the two values of each damage: with the items, with the skills */
        const colors = (props: Partial<InstanceType<typeof StatsPanel>['$props']>) =>
          mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'main', enchanted: true, ...props } })
            .findAll('table.combat tr:not(.weapon)')
            .filter((tr) => tr.get('th').text() === 'Damage')
            .map((tr) => tr.findAll('td').map((td) => td.classes().at(-1)))
        const skilled = (lines: DamageLine[]) =>
          colors({ damage: [POISON_25], withSkills: statsWithSkills({ damage: lines }) })

        it('is red with the skills, whatever the other elements, and stays the same with the items', () => {
          expect(skilled([FIRE_13, COLD_3, LIGHTNING_1, POISON_25])).toEqual([['poison', 'fire']])
        })

        it('is red with the skills for each of two weapons', () => {
          expect(colors({ weapons: TWO_WEAPONS })).toEqual([
            ['poison', 'fire'],
            ['poison', 'fire'],
          ])
        })

        it('keeps the colour of its elements without the fire of Enchant', () => {
          expect(skilled([LIGHTNING_1, POISON_25])).toEqual([['poison', 'poison']])
        })
      })
    })

    it('writes a single value when the minimum equals the maximum', () => {
      const w = mountDamage([damage('cold', 12, 12)])
      expect(damageRow(w).get('td').text()).toBe('12')
    })

    it('shows no row of damage without damage', () => {
      const w = mountDamage([])
      expect(w.findAll('table.combat tbody tr')).toHaveLength(1)
    })

    describe('detail of the damage on hover', () => {
      const hover = async (lines: DamageLine[] = DAMAGE) => {
        const w = mountDamage(lines)
        expect(w.find('.sources').exists()).toBe(false)
        const cell = damageRow(w).get('td')
        await cell.trigger('mouseenter')
        return { w, cell }
      }

      it('shows each type under its title, in its colour, with its sources, then the total', async () => {
        const { w, cell } = await hover()
        expect(w.findAll('.sources')).toHaveLength(1)
        expect(tip(w)).toEqual([
          ['', 'Min', 'Max'],
          ['Physical damage', '60', '151'],
          ['Base', '10', '20'],
          ['Insight', '+15', '+45'],
          ['Sigon’s Gage (set bonus)', '+2', '+2'],
          ['Sigon’s Complete Steel (4 pieces)', '+3', '+3'],
          ['Enhanced damage', '+20', '+51'],
          ['Strength', '+6', '+18'],
          ['Dexterity', '+4', '+12'],
          ['Fire damage', '5', '15'],
          ['Hellfire Torch', '+5', '+15'],
          ['Cold damage', '1', '3'],
          ['Lightning damage', '1', '1,530'],
          ['Poison damage (3 s)', '30', '60'],
          ['Total', '97', '1,759'],
        ])
        // title of each type: its minimum and its maximum, each in its column and in the colour of the type
        expect(
          w.findAll('.sources tr.section').map((tr) => tr.findAll('td').map((td) => td.classes().join(' '))),
        ).toEqual(['physical', 'fire', 'cold', 'lightning', 'poison'].map((k) => [`damage ${k}`, `damage ${k}`]))
        expect(w.findAll('.sources tbody tr.q-set')).toHaveLength(1)
        expect(w.findAll('.sources tbody tr.q-set-bonus')).toHaveLength(1)
        expect(w.get('.sources tbody tr:last-child').classes()).toEqual(['total'])
        // the sources of a type belong to its section (indented); neither the titles nor the total do
        expect(w.findAll('.sources tbody tr').map((tr) => tr.classes())).toEqual([
          ['section'],
          ...[[], [], ['q-set'], ['q-set-bonus'], [], [], []].map((c) => [...c, 'sub']),
          ['section'],
          ['sub'],
          ['section'],
          ['section'],
          ['section'],
          ['total'],
        ])
        await cell.trigger('mouseleave')
        expect(w.find('.sources').exists()).toBe(false)
      })

      it('names the items of each element with their range, under its title', async () => {
        const { w } = await hover([
          PHYSICAL,
          { ...damage('fire', 18, 61), sources: [part('item', 13, 46, 'Lava Gout'), part('item', 5, 15, 'Torch')] },
          { ...damage('poison', 30, 60, 3), sources: [part('item', 25, 48, 'Venom'), part('item', 5, 12, 'Ring')] },
        ])
        expect(tip(w).slice(9)).toEqual([
          ['Fire damage', '18', '61'],
          ['Lava Gout', '+13', '+46'],
          ['Torch', '+5', '+15'],
          ['Poison damage (3 s)', '30', '60'],
          ['Venom', '+25', '+48'],
          ['Ring', '+5', '+12'],
          ['Total', '108', '272'],
        ])
        expect(w.findAll('.sources tr.sub')).toHaveLength(11)
      })

      it('names each aura of an element with its level and its origin, like those of the physical damage', async () => {
        const aura = (name: string, level: number, origin: AuraOrigin, min: number, max: number) => ({
          ...part('skill', min, max, name),
          level,
          origin,
        })
        const lines = [
          { ...damage('physical', 10, 20), sources: [aura('Might', 18, 'mercenary', 10, 20)] },
          {
            ...damage('fire', 19, 58),
            sources: [part('item', 13, 46, 'Lava Gout'), aura('Holy Fire', 5, 'own', 6, 12)],
          },
          { ...damage('lightning', 1, 90), sources: [aura('Holy Shock', 12, 'item', 1, 90)] },
        ]
        const { w } = await hover(lines)
        expect(tip(w).slice(1)).toEqual([
          ['Physical damage', '10', '20'],
          ['Might (level 18, mercenary)', '+10', '+20'],
          ['Fire damage', '19', '58'],
          ['Lava Gout', '+13', '+46'],
          ['Holy Fire (level 5, character)', '+6', '+12'],
          ['Lightning damage', '1', '90'],
          ['Holy Shock (level 12, item)', '+1', '+90'],
          ['Total', '30', '168'],
        ])
        expect(w.findAll('.sources tr.sub').map((tr) => tr.classes())).toEqual(Array(4).fill(['sub']))
        store.status = { language: 'fr', itemLanguage: 'fr' } as Status
        const { w: french } = await hover(lines)
        expect(tip(french).map((r) => r[0])).toContain('Holy Shock (niveau 12, objet)')
      })

      it('adds up the whole points of a mercenary with its Might, without a line of rounding', async () => {
        const might = { ...part('skill', 106, 122, 'Might'), level: 18, origin: 'own' as const }
        const sources = [part('base', 56, 64), part('strength', 104, 118), might]
        const { w } = await hover([{ ...damage('physical', 266, 304), sources }])
        expect(tip(w).slice(1)).toEqual([
          ['Physical damage', '266', '304'],
          ['Base', '56', '64'],
          ['Strength', '+104', '+118'],
          ['Might (level 18, character)', '+106', '+122'],
          ['Total', '266', '304'],
        ])
      })

      it('also details damage without a source: its title then the total', async () => {
        const { w } = await hover([damage('cold', 1, 3)])
        expect(tip(w)).toEqual([
          ['', 'Min', 'Max'],
          ['Cold damage', '1', '3'],
          ['Total', '1', '3'],
        ])
      })

      it('writes the minimum and the maximum of a type even when equal, the poison duration in its label', async () => {
        const { w } = await hover([damage('physical', 12, 12), damage('poison', 75, 75, 5), damage('fire', 1, 3)])
        expect(w.findAll('.sources tr.section').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
          ['Physical damage', '12', '12'],
          ['Poison damage (5 s)', '75', '75'],
          ['Fire damage', '1', '3'],
        ])
      })

      it('in French', async () => {
        store.status = { language: 'fr', itemLanguage: 'fr' } as Status
        const { w } = await hover()
        expect(damageRow(w).get('th').text()).toBe('Dégâts')
        expect(damageRow(w).get('td').text()).toMatch(/^97–1 759/)
        expect(w.findAll('.sources tr.section').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
          ['Dégâts physiques', '60', '151'],
          ['Dégâts de feu', '5', '15'],
          ['Dégâts de froid', '1', '3'],
          ['Dégâts de foudre', '1', '1 530'],
          ['Dégâts de poison (3 s)', '30', '60'],
        ])
        expect(tip(w).map((r) => r[0])).toEqual([
          '',
          'Dégâts physiques',
          'Base',
          'Insight',
          'Sigon’s Gage (bonus de set)',
          'Sigon’s Complete Steel (4 pièces)',
          'Dégâts améliorés',
          'Force',
          'Dextérité',
          'Dégâts de feu',
          'Hellfire Torch',
          'Dégâts de froid',
          'Dégâts de foudre',
          'Dégâts de poison (3 s)',
          'Total',
        ])
      })

      it('in French, the duration of the poison in its label', async () => {
        store.status = { language: 'fr', itemLanguage: 'fr' } as Status
        const { w } = await hover([damage('poison', 75, 75, 5)])
        expect(w.get('.sources tr.section').findAll('th, td').map((c) => c.text())).toEqual([
          'Dégâts de poison (5 s)',
          '75',
          '75',
        ])
      })
    })
  })

  describe('values with the skills', () => {
    const DEFENSE = { base: 132, withItems: 197, sources: [] }
    const ATTACK_RATING = { base: 500, withItems: 968, sources: [] }
    const physical = (min: number, max: number, sources: DamageLine['sources'] = []): DamageLine[] => [
      { kind: 'physical', min, max, seconds: null, sources },
    ]
    const main = (withSkills: StatsWithSkills | null) =>
      mount(StatsPanel, {
        props: {
          base: BASE,
          equipped: EQUIPPED,
          points: { stat: 0, skill: 0 },
          defense: DEFENSE,
          attackRating: ATTACK_RATING,
          damage: physical(10, 20),
          withSkills,
          only: 'main',
        },
      })
    /** detail shown: [label, share…] */
    const tip = (w: ReturnType<typeof mount>) =>
      w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

    it('adds a column to the two tables, filled in the rows that a skill changes', () => {
      const w = main(
        statsWithSkills({
          stamina: { value: 1059, sources: [] },
          life: { value: 3708, sources: [] },
          mana: { value: 300, sources: [] },
          defense: { value: 354, sources: [] },
          attackRating: { value: 1742, sources: [] },
          damage: physical(1541, 1632),
        }),
      )
      expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual([
        '',
        'Base',
        'With items',
        'With skills',
      ])
      expect(w.findAll('table').map((t) => t.classes('with-skills'))).toEqual([true, true])
      expect(rows(w)).toEqual([
        ['Strength', '30', '45', ''],
        ['Dexterity', '20', '15', ''],
        ['Vitality', '25', '25', ''],
        ['Energy', '10', '10', ''],
        ['Stat points remaining', '0', ''],
        ['Skill points remaining', '0', ''],
        ['Stamina', '84', '84', '1,059'],
        ['Life', '55', '1,234', '3,708'],
        ['Mana', '10', '10', '300'],
        ['Defense', '132', '197', '354'],
        ['Attack rating', '500', '968', '1,742'],
        // the damage with the items keeps the two columns that it takes, for want of a base
        ['Damage', '10–20', '1,541–1,632'],
      ])
      expect(row(w, 'Damage').get('td').attributes('colspan')).toBe('2')
    })

    it.each([
      ['stamina', { stamina: { value: 1059, sources: [] } }],
      ['life', { life: { value: 3708, sources: [] } }],
      ['mana', { mana: { value: 300, sources: [] } }],
      ['defense', { defense: { value: 354, sources: [] } }],
      ['attack rating', { attackRating: { value: 1742, sources: [] } }],
      ['damage', { damage: physical(1, 2) }],
    ] as [string, Partial<StatsWithSkills>][])('shows the column for the %s alone', (_, over) => {
      const w = main(statsWithSkills(over))
      expect(w.findAll('table.stats thead th')).toHaveLength(4)
      expect(rows(w).filter((r) => r.at(-1) !== '')).toHaveLength(1)
    })

    it('has no more column than before when the skills change none of these values', () => {
      const none = statsWithSkills()
      for (const withSkills of [null, { ...none, resistances: { ...none.resistances, fire: [] } }]) {
        const w = main(withSkills)
        expect(w.findAll('table.stats thead th')).toHaveLength(3)
        expect(w.findAll('table').map((t) => t.classes('with-skills'))).toEqual([false, false])
        expect(rows(w)[9]).toEqual(['Defense', '132', '197'])
      }
    })

    it('colours a value raised by the skills over the one with the items, and the damage by its elements', () => {
      const cold: DamageLine = { kind: 'cold', min: 5, max: 9, seconds: null, sources: [] }
      const w = main(
        statsWithSkills({ defense: { value: 354, sources: [] }, damage: [...physical(20, 30), cold] }),
      )
      expect(row(w, 'Defense').get('td.skilled').classes()).toContain('raised')
      expect(row(w, 'Damage').get('td.skilled').classes()).toEqual(['detailed', 'skilled', 'damage', 'cold'])
    })

    it('details a value with the skills: each skill is named with its level, and an item stays a link', async () => {
      const shako: SourceLine = { kind: 'item', name: 'Shako', pieces: null, itemId: 'shako', value: 468 }
      const w = main(
        statsWithSkills({
          attackRating: { value: 1355, sources: [shako, skillLine('Levitate', 5, 387)] },
          damage: physical(141, 182, [
            { kind: 'skill', name: 'Levitate', pieces: null, itemId: null, level: 5, min: 141, max: 182 },
          ]),
        }),
      )
      const rating = row(w, 'Attack rating').get('td.skilled button.value')
      await rating.trigger('focusin')
      expect(tip(w)).toEqual([
        ['Shako', '+468'],
        ['Levitate (level 5)', '+387'],
        ['Total', '1,355'],
      ])
      await w.get('.sources button.link').trigger('click')
      expect(w.emitted('pick')).toEqual([['shako']])
      await rating.trigger('focusout')
      await row(w, 'Damage').get('td.skilled').trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['', 'Min', 'Max'],
        ['Physical damage', '141', '182'],
        ['Levitate (level 5)', '+141', '+182'],
        ['Total', '141', '182'],
      ])
    })

    it('names the column in French', () => {
      store.status = { language: 'fr', itemLanguage: 'fr' } as Status
      const w = main(statsWithSkills({ stamina: { value: 1059, sources: [] } }))
      expect(w.findAll('table.stats thead th').at(-1)!.text()).toBe('Avec compétences')
    })

    describe('resistances', () => {
      const mountResistances = (over: Partial<StatsWithSkills['resistances']>) => {
        const none = statsWithSkills()
        const withSkills = { ...none, resistances: { ...none.resistances, ...over } }
        return mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, withSkills, only: 'resistances' } })
      }
      const values = (...all: number[]) => all.map((value) => ({ value, sources: [] }))
      const texts = (w: ReturnType<typeof mount>) =>
        w.findAll('table.resistances tbody tr').map((tr) => tr.findAll('.label, td').map((c) => c.text()))

      it('adds a row under each resistance that a skill raises, and no row under the others', () => {
        const w = mountResistances({ cold: values(75, 34, -26) })
        expect(texts(w)).toEqual([
          ['Fire resistance', '75 (0)', '75 (-40)', '15 (-100)'],
          ['Cold resistance', '30 (0)', '-10 (-40)', '-70 (-100)'],
          ['With skills', '75', '34', '-26'],
          ['Lightning resistance', '0 (0)', '-40 (-40)', '-100 (-100)'],
          ['Poison resistance', '-10 (0)', '-50 (-40)', '-110 (-100)'],
        ])
      })

      it('has four rows, as before, when no skill raises a resistance', () => {
        expect(texts(mountResistances({}))).toHaveLength(4)
      })

      it('colours a value with the skills: raised over the one with the items, at its maximum', () => {
        const w = mountResistances({ cold: values(75, 34, -70) })
        expect(w.findAll('tr.skilled td').map((td) => ['raised', 'capped'].filter((c) => td.classes(c)))).toEqual([
          ['raised', 'capped'],
          ['raised'],
          [],
        ])
      })

      it('shows the maximum that an aura raises, and judges each value against its own maximum', () => {
        const none = statsWithSkills()
        const withSkills = {
          ...none,
          resistances: { ...none.resistances, cold: values(75, 80, 34) },
          maxResistances: { ...none.maxResistances, cold: { value: 80, sources: [] } },
        }
        const equipped = statValues({
          ...EQUIPPED,
          resistances: { ...EQUIPPED.resistances, cold: [75, 40, -20] },
        })
        const w = mount(StatsPanel, { props: { base: BASE, equipped, withSkills, only: 'resistances' } })
        expect(w.findAll('.max').map((m) => m.text())).toEqual(['max 80%', 'max 80%', 'max 75%', 'max 75%'])
        expect(resistanceClasses(w, 'Cold')[0]).toContain('capped')
        expect(w.findAll('tr.skilled td').map((td) => td.classes('capped'))).toEqual([false, true, false])
      })

      it('details a value with the skills, and asks to show the item clicked in it', async () => {
        const ring: SourceLine = { kind: 'item', name: 'Ring', pieces: null, itemId: 'ring', value: 30 }
        const cap: SourceLine = { kind: 'cap', name: null, pieces: null, itemId: null, value: -4 }
        const sources = [ring, skillLine('Natural Resistance', 6, 49), cap]
        const w = mountResistances({ cold: [{ value: 75, sources }, ...values(34, -26)] })
        await w.get('tr.skilled button.value').trigger('focusin')
        expect(tip(w)).toEqual([
          ['Ring', '+30'],
          ['Natural Resistance (level 6)', '+49'],
          ['Cap', '-4'],
          ['Total', '75'],
        ])
        await w.get('.sources button.link').trigger('click')
        expect(w.emitted('pick')).toEqual([['ring']])
      })
    })

    describe('two weapons in hand', () => {
      const hold = (weapons: WeaponStats[], withSkills: StatsWithSkills | null = null) =>
        mount(StatsPanel, {
          props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, withSkills, weapons, only: 'main' },
        })
      const combat = (w: ReturnType<typeof mount>) =>
        w.findAll('table.combat tbody tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))
      const withoutSkills = TWO_WEAPONS.map((weapon) => ({ ...weapon, withSkills: null }))

      it('shows the attack rating and the damage of each weapon under its name, the right hand first', () => {
        const w = hold(TWO_WEAPONS)
        expect(combat(w)).toEqual([
          ['Defense', '132', '197', ''],
          ['Grief'],
          ['Attack rating', '500', '968', '1,742'],
          ['Damage', '524–613', '541–632'],
          ['Phase Blade'],
          ['Attack rating', '500', '968', '1,742'],
          ['Damage', '119–183', '136–202'],
        ])
        // the name of the weapon takes the whole row
        expect(w.findAll('tr.weapon th').map((th) => th.attributes('colspan'))).toEqual(['4', '4'])
      })

      it('has no column of the skills when they change no value', () => {
        const w = hold(withoutSkills)
        expect(combat(w).slice(0, 4)).toEqual([
          ['Defense', '132', '197'],
          ['Grief'],
          ['Attack rating', '500', '968'],
          ['Damage', '524–613'],
        ])
        expect(w.get('tr.weapon th').attributes('colspan')).toBe('3')
      })

      it('leaves the values of the weapons that no skill changes empty beside a defence that one raises', () => {
        const w = hold(withoutSkills, statsWithSkills({ defense: { value: 394, sources: [] } }))
        expect(combat(w).slice(0, 4)).toEqual([
          ['Defense', '132', '197', '394'],
          ['Grief'],
          ['Attack rating', '500', '968', ''],
          ['Damage', '524–613', ''],
        ])
      })

      it('asks to show the weapon whose name is clicked', async () => {
        const w = hold(TWO_WEAPONS)
        await w.findAll('tr.weapon button.link')[1].trigger('click')
        expect(w.emitted('pick')).toEqual([['phase-blade']])
      })

      it('names the mastery of the weapon in the detail of its attack rating', async () => {
        const w = hold(TWO_WEAPONS)
        await w.findAll('table.combat td.skilled')[0].trigger('mouseenter')
        expect(tip(w)).toEqual([
          ['Base', '500'],
          ['Ring', '+468'],
          ['Blade Mastery (level 6)', '+774'],
          ['Total', '1,742'],
        ])
      })
    })
  })
})
