import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DamageKind, DamageLine, DamageSourceKind, SourceKind, SourceLine, Status } from '../api'
import { breakdown, statValues } from '../statValues.fixture'
import { store } from '../store'
import StatsPanel from './StatsPanel.vue'

const BASE = statValues()
const EQUIPPED = statValues({
  strength: 45,
  dexterity: 15,
  life: 1234,
  resistances: { fire: [75, 75, 15], cold: [30, -10, -70], lightning: [0, -40, -100], poison: [-10, -50, -110] },
  maxResistances: { fire: 80, cold: 75, lightning: 75, poison: 75 },
  castRate: 20,
  magicFind: 150,
  damageReduced: 7,
})

/** lignes des statistiques hors résistances : [libellé, base, avec objets] */
const rows = (w: ReturnType<typeof mount>) =>
  w.findAll('table.stats tbody tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))
const row = (w: ReturnType<typeof mount>, label: string) =>
  w.findAll('tbody tr').find((tr) => tr.get('th').text().startsWith(label))!
/** lignes des résistances : [libellé, maximum, normal, cauchemar, enfer], chaque cellule « avec objets (base) » */
const resistances = (w: ReturnType<typeof mount>) =>
  w
    .findAll('table.resistances tbody tr')
    .map((tr) => [tr.get('.label').text(), tr.get('.max').text(), ...tr.findAll('td').map((c) => c.text())])
/** classes de la valeur avec objets d'une résistance, par difficulté */
const resistanceClasses = (w: ReturnType<typeof mount>, label: string) =>
  row(w, label)
    .findAll('td .equipped')
    .map((v) => ['raised', 'lowered', 'capped'].filter((c) => v.classes(c)))

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('statistiques d’un porteur', () => {
  it('montre la base et les valeurs avec objets, dans l’ordre de l’écran du jeu', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, points: { stat: 5, skill: 2 } } })
    expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'Base', 'With items'])
    expect(rows(w)).toEqual([
      ['Strength', '30', '45'],
      ['Dexterity', '20', '15'],
      ['Vitality', '25', '25'],
      ['Energy', '10', '10'],
      ['Stat points remaining', '5', '5'],
      ['Skill points remaining', '2', '2'],
      ['Stamina', '84', '84'],
      ['Life', '55', '1,234'],
      ['Mana', '10', '10'],
      ['Faster cast rate', '0%', '20%'],
      ['Magic find', '0%', '150%'],
      ['Damage reduced', '0', '7'],
    ])
    // les résistances entre les statistiques principales et les bonus, comme dans le jeu
    expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats', 'resistances', 'stats'])
  })

  it('distingue une valeur montée ou baissée par les objets', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED } })
    expect(row(w, 'Strength').get('td.equipped').classes()).toContain('raised')
    expect(row(w, 'Dexterity').get('td.equipped').classes()).toContain('lowered')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('raised')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('lowered')
  })

  it('montre les résistances des trois difficultés, avec objets (base), sans choix de difficulté', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED } })
    expect(w.find('button').exists()).toBe(false)
    expect(w.findAll('table.resistances thead th').map((c) => c.text())).toEqual(['', 'Normal', 'Nightmare', 'Hell'])
    expect(resistances(w)).toEqual([
      ['Fire resistance', 'max 80%', '75 (0)', '75 (-40)', '15 (-100)'],
      ['Cold resistance', 'max 75%', '30 (0)', '-10 (-40)', '-70 (-100)'],
      ['Lightning resistance', 'max 75%', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Poison resistance', 'max 75%', '-10 (0)', '-50 (-40)', '-110 (-100)'],
    ])
  })

  it('colore la valeur avec objets d’une résistance : montée, baissée, à son maximum', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED } })
    // feu à 75 sous son maximum de 80 : monté, pas au maximum
    expect(resistanceClasses(w, 'Fire')).toEqual([['raised'], ['raised'], ['raised']])
    expect(resistanceClasses(w, 'Lightning')).toEqual([[], [], []])
    expect(resistanceClasses(w, 'Poison')).toEqual([['lowered'], ['lowered'], ['lowered']])
    const capped = mount(StatsPanel, {
      props: { base: BASE, equipped: statValues({ resistances: { ...EQUIPPED.resistances, cold: [75, 75, 75] } }) },
    })
    expect(resistanceClasses(capped, 'Cold')).toEqual([
      ['raised', 'capped'],
      ['raised', 'capped'],
      ['raised', 'capped'],
    ])
    // la base entre parenthèses garde sa couleur discrète
    expect(row(capped, 'Cold').findAll('td .base').every((b) => b.classes().length === 1)).toBe(true)
  })

  it('cache les lignes sans valeur : mercenaire sans vitalité, énergie, mana ni endurance, ni points', () => {
    const merc = statValues({ vitality: null, energy: null, mana: null, stamina: null })
    const w = mount(StatsPanel, { props: { base: merc, equipped: merc } })
    expect(rows(w).map((r) => r[0])).toEqual(['Strength', 'Dexterity', 'Life'])
    expect(resistances(w).map((r) => r[0])).toEqual([
      'Fire resistance',
      'Cold resistance',
      'Lightning resistance',
      'Poison resistance',
    ])
  })

  it('montre toutes les vitesses, découvertes et réductions non nulles, en français', () => {
    store.status = { language: 'fr' } as Status
    const all = statValues({
      attackSpeed: 1,
      castRate: 2,
      hitRecovery: 3,
      runWalk: 4,
      blockRate: 5,
      magicFind: 6,
      goldFind: 7,
      damageReduced: 8,
      damageReducedPercent: 9,
      magicDamageReduced: 10,
    })
    const w = mount(StatsPanel, { props: { base: BASE, equipped: all, points: { stat: 0, skill: 0 } } })
    expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'Base', 'Avec objets'])
    expect(w.findAll('table.resistances thead th').map((c) => c.text())).toEqual(['', 'Normal', 'Cauchemar', 'Enfer'])
    expect(resistances(w)).toEqual([
      ['Résistance au feu', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance au froid', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance à la foudre', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
      ['Résistance au poison', 'max. 75 %', '0 (0)', '-40 (-40)', '-100 (-100)'],
    ])
    expect(rows(w)).toEqual([
      ['Force', '30', '30'],
      ['Dextérité', '20', '20'],
      ['Vitalité', '25', '25'],
      ['Énergie', '10', '10'],
      ['Points de stat. restants', '0', '0'],
      ['Points de compétence restants', '0', '0'],
      ['Endurance', '84', '84'],
      ['Vie', '55', '55'],
      ['Mana', '10', '10'],
      ["Vitesse d'attaque", '0 %', '1 %'],
      ['Vitesse de sort', '0 %', '2 %'],
      ['Récupération après un coup', '0 %', '3 %'],
      ['Marche/course', '0 %', '4 %'],
      ['Vitesse de blocage', '0 %', '5 %'],
      ["Découverte d'objets magiques", '0 %', '6 %'],
      ["Découverte d'or", '0 %', '7 %'],
      ['Dégâts réduits', '0', '8'],
      ['Dégâts réduits (%)', '0 %', '9 %'],
      ['Dégâts magiques réduits', '0', '10'],
    ])
  })

  describe('une seule partie, pour une colonne du bloc des statistiques', () => {
    it('ne montre que les statistiques principales, avec les points', () => {
      const w = mount(StatsPanel, {
        props: { base: BASE, equipped: EQUIPPED, points: { stat: 5, skill: 2 }, only: 'main' },
      })
      expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats'])
      expect(rows(w).map((r) => r[0])).toEqual([
        'Strength',
        'Dexterity',
        'Vitality',
        'Energy',
        'Stat points remaining',
        'Skill points remaining',
        'Stamina',
        'Life',
        'Mana',
      ])
    })

    it('ne montre que les résistances', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'resistances' } })
      expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['resistances'])
      expect(resistances(w)[0]).toEqual(['Fire resistance', 'max 80%', '75 (0)', '75 (-40)', '15 (-100)'])
    })

    it('ne montre que les autres statistiques, sans colonne de base (toujours 0), avec objets en bleu', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'others' } })
      expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats'])
      expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'With items'])
      expect(w.find('td.base').exists()).toBe(false)
      expect(rows(w)).toEqual([
        ['Faster cast rate', '20%'],
        ['Magic find', '150%'],
        ['Damage reduced', '7'],
      ])
      expect(row(w, 'Magic find').get('td.equipped').classes()).toContain('raised')
    })

    it('montre un tiret quand aucune autre statistique n’a de valeur', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: BASE, only: 'others' } })
      expect(w.find('table').exists()).toBe(false)
      expect(w.get('.none').text()).toBe('—')
    })
  })

  describe('détail d’une valeur avec objets, au survol', () => {
    const line = (kind: SourceKind, value: number, name: string | null = null, pieces: number | null = null) => ({
      kind,
      name,
      pieces,
      itemId: null,
      value,
    })
    /** lignes de l'infobulle montrée : [libellé, valeur] */
    const tip = (w: ReturnType<typeof mount>) =>
      w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

    it('montre au survol la base, chaque objet et le total, puis disparaît', async () => {
      const sources = breakdown({ strength: [line('base', 30), line('item', 10, 'Shako'), line('item', 5, 'Ring')] })
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources } })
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
      line('item', 300, 'Shako'),
      line('ownSetBonus', 25, 'Tal Rasha’s Fire-Spun Cloth'),
      line('setBonus', 50, 'Tal Rasha’s Wrappings', 3),
      line('percent', 813),
      line('rounding', -1),
      line('penalty', -100),
      line('cap', -3),
    ]

    const life = () =>
      mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources: breakdown({ life: ALL_KINDS }) } })

    it('nomme chaque sorte de ligne et signe les parts ; bonus propre en vert de set, set complet en or du jeu', async () => {
      const w = life()
      await row(w, 'Life').get('td.equipped').trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Base', '50'],
        ['Shako', '+300'],
        ['Tal Rasha’s Fire-Spun Cloth (set bonus)', '+25'],
        ['Tal Rasha’s Wrappings (3 pieces)', '+50'],
        ['% of the maximum', '+813'],
        ['Rounding', '-1'],
        ['Difficulty penalty', '-100'],
        ['Cap', '-3'],
        ['Total', '1,234'],
      ])
      const classes = w.findAll('.sources tr').map((tr) => tr.classes())
      expect(classes).toEqual([[], [], ['q-set'], ['q-set-bonus'], [], [], [], [], ['total']])
    })

    it('détaille chaque cellule d’une résistance avec sa difficulté', async () => {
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
      // une seule infobulle à la fois
      expect(w.findAll('.sources')).toHaveLength(1)
    })

    it('nomme et signe la ligne des parchemins de la quête d’Anya, en anglais et en français', async () => {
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
      store.status = { language: 'fr' } as Status
      expect((await hover())[1]).toEqual(['Quête d’Anya', '+30'])
    })

    it('ne montre rien pour une valeur sans détail, et un curseur d’aide sur celles qui en ont', async () => {
      const sources = breakdown({
        strength: [line('item', 15, 'Shako')],
        resistances: { ...breakdown().resistances, cold: [[line('item', 30, 'Ring')], [], []] },
      })
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, points: { stat: 1, skill: 0 } } })
      expect(row(w, 'Strength').get('td.equipped').classes()).toContain('detailed')
      expect(row(w, 'Cold').findAll('td').map((c) => c.classes('detailed'))).toEqual([true, false, false])
      const dexterity = row(w, 'Dexterity').get('td.equipped')
      expect(dexterity.classes()).not.toContain('detailed')
      await dexterity.trigger('mouseenter')
      await row(w, 'Cold').findAll('td')[1].trigger('mouseenter')
      await row(w, 'Stat points').get('td.equipped').trigger('mouseenter')
      expect(w.find('.sources').exists()).toBe(false)
    })

    it('garde le signe pour cent d’une statistique en pour cent', async () => {
      const sources = breakdown({ castRate: [line('item', 20, 'Spirit')] })
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, sources, only: 'others' } })
      const cell = row(w, 'Faster cast rate').get('td.equipped')
      await cell.trigger('mouseenter')
      expect(tip(w)).toEqual([
        ['Spirit', '+20%'],
        ['Total', '20%'],
      ])
      await cell.trigger('mouseleave')
      expect(w.find('.sources').exists()).toBe(false)
    })

    it('en français', async () => {
      store.status = { language: 'fr' } as Status
      const w = life()
      await row(w, 'Vie').get('td.equipped').trigger('mouseenter')
      expect(tip(w).map((r) => r[0])).toEqual([
        'Base',
        'Shako',
        'Tal Rasha’s Fire-Spun Cloth (bonus de set)',
        'Tal Rasha’s Wrappings (3 pièces)',
        '% du maximum',
        'Arrondi',
        'Pénalité de difficulté',
        'Plafond',
        'Total',
      ])
    })
  })

  describe('défense et dégâts du mercenaire', () => {
    const DEFENSE = { base: 120, withItems: 380, sources: [] }

    it('montre la défense, base et avec objets, dans un tableau entre les statistiques et les résistances', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, damage: [] } })
      expect(w.findAll('table').map((t) => t.classes().join(' '))).toEqual([
        'stats',
        'stats combat',
        'resistances',
        'stats',
      ])
      expect(w.findAll('table.combat tbody tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
        ['Defense', '120', '380'],
      ])
      expect(row(w, 'Defense').get('td.equipped').classes()).toContain('raised')
    })

    it('détaille la défense au survol : la part de la dextérité et le pourcentage de défense améliorée', async () => {
      const sources: SourceLine[] = [
        { kind: 'base', name: null, pieces: null, itemId: null, value: 120 },
        { kind: 'item', name: 'Shako', pieces: null, itemId: null, value: 200 },
        { kind: 'percent', name: null, pieces: null, itemId: null, value: 50 },
        { kind: 'dexterity', name: null, pieces: null, itemId: null, value: 10 },
      ]
      const defense = { ...DEFENSE, sources }
      const hover = async () => {
        const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, defense, damage: [] } })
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
      store.status = { language: 'fr' } as Status
      expect((await hover()).map((r) => r[0])).toEqual(['Base', 'Shako', 'Défense améliorée', 'Dextérité', 'Total'])
    })

    const damage = (kind: DamageKind, min: number, max: number, seconds: number | null = null): DamageLine => ({
      kind,
      min,
      max,
      seconds,
      sources: [],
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
        part('percent', 20, 50),
        part('strength', 6, 18),
        part('dexterity', 4, 12),
        part('rounding', 0, 1),
      ],
    }
    const FIRE: DamageLine = { ...damage('fire', 5, 15), sources: [part('item', 5, 15, 'Hellfire Torch')] }
    const DAMAGE = [
      PHYSICAL,
      FIRE,
      damage('cold', 1, 3),
      damage('lightning', 1, 1530),
      damage('poison', 30, 60, 3),
      damage('magic', 2, 4),
    ]
    /** ligne des dégâts, sous la défense */
    const damageRow = (w: ReturnType<typeof mount>) => w.get('table.combat tbody tr:nth-child(2)')
    const mountDamage = (damage: DamageLine[]) =>
      mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, defense: DEFENSE, damage } })
    /** lignes de l'infobulle montrée : [libellé, valeurs…] */
    const tip = (w: ReturnType<typeof mount>) =>
      w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

    it('montre sous la défense une seule ligne de dégâts, somme des minimums et des maximums de tous les types', () => {
      const w = mountDamage(DAMAGE)
      expect(w.findAll('table.combat tbody tr')).toHaveLength(2)
      expect(damageRow(w).get('th').text()).toBe('Damage')
      // 60 + 5 + 1 + 1 + 30 + 2, 151 + 15 + 3 + 1 530 + 60 + 4 ; le poison compte pour son total sur sa durée
      const cell = damageRow(w).get('td')
      expect(cell.text()).toBe('99–1,763')
      // valeur sur les deux colonnes (les dégâts n'ont pas de base), dans la couleur de la foudre, la plus grande part
      // élémentaire
      expect(cell.classes()).toEqual(['detailed', 'damage', 'lightning'])
      expect(cell.attributes('colspan')).toBe('2')
    })

    describe('couleur de la ligne des dégâts : celle de sa plus grande part élémentaire, comme dans le jeu', () => {
      const color = (lines: DamageLine[]) => damageRow(mountDamage(lines)).get('td').classes()

      it('prend le vert du poison quand il dépasse le feu (Zanarhi)', () => {
        const w = mountDamage([damage('physical', 511, 2943), damage('fire', 5, 30), damage('poison', 75, 75, 5)])
        const cell = damageRow(w).get('td')
        expect(cell.text()).toBe('591–3,048')
        expect(cell.classes()).toEqual(['detailed', 'damage', 'poison'])
      })

      it('compare les moyennes du minimum et du maximum : le feu l\'emporte sur un poison plus faible', () => {
        // feu : (10 + 50) / 2 = 30 ; poison : (29 + 29) / 2 = 29
        expect(color([damage('poison', 29, 29, 3), damage('fire', 10, 50)])).toEqual(['detailed', 'damage', 'fire'])
      })

      it('départage une égalité dans l\'ordre feu, froid, foudre, poison', () => {
        expect(color([damage('poison', 4, 4, 2), damage('lightning', 1, 7), damage('cold', 2, 6)])).toEqual([
          'detailed',
          'damage',
          'cold',
        ])
        expect(color([damage('poison', 4, 4, 2), damage('lightning', 1, 7)])).toEqual([
          'detailed',
          'damage',
          'lightning',
        ])
        expect(color([damage('cold', 2, 6), damage('fire', 3, 5)])).toEqual(['detailed', 'damage', 'fire'])
      })

      it('ignore la magie, qui n\'est pas élémentaire', () => {
        expect(color([damage('magic', 100, 200), damage('cold', 1, 2)])).toEqual(['detailed', 'damage', 'cold'])
      })

      it('garde la couleur du texte sans part élémentaire', () => {
        expect(color([damage('physical', 10, 20), damage('magic', 5, 9)])).toEqual(['detailed'])
      })
    })

    it('écrit une seule valeur quand le minimum égale le maximum', () => {
      const w = mountDamage([damage('cold', 12, 12)])
      expect(damageRow(w).get('td').text()).toBe('12')
    })

    it('ne montre aucune ligne de dégâts sans dégâts', () => {
      const w = mountDamage([])
      expect(w.findAll('table.combat tbody tr')).toHaveLength(1)
    })

    describe('détail des dégâts au survol', () => {
      const hover = async (lines: DamageLine[] = DAMAGE) => {
        const w = mountDamage(lines)
        expect(w.find('.sources').exists()).toBe(false)
        const cell = damageRow(w).get('td')
        await cell.trigger('mouseenter')
        return { w, cell }
      }

      it('montre chaque type sous son titre, dans sa couleur, les sources du physique seul, puis le total', async () => {
        const { w, cell } = await hover()
        expect(w.findAll('.sources')).toHaveLength(1)
        expect(tip(w)).toEqual([
          ['', 'Min', 'Max'],
          ['Physical damage', '60', '151'],
          ['Base', '10', '20'],
          ['Insight', '+15', '+45'],
          ['Sigon’s Gage (set bonus)', '+2', '+2'],
          ['Sigon’s Complete Steel (4 pieces)', '+3', '+3'],
          ['Enhanced damage', '+20', '+50'],
          ['Strength', '+6', '+18'],
          ['Dexterity', '+4', '+12'],
          ['Rounding', '0', '+1'],
          ['Fire damage', '5', '15'],
          ['Cold damage', '1', '3'],
          ['Lightning damage', '1', '1,530'],
          ['Poison damage (3 s)', '30', '60'],
          ['Magic damage', '2', '4'],
          ['Total', '99', '1,763'],
        ])
        // titre de chaque type : son minimum et son maximum, chacun dans sa colonne et dans la couleur du type
        expect(
          w.findAll('.sources tr.section').map((tr) => tr.findAll('td').map((td) => td.classes().join(' '))),
        ).toEqual(
          ['physical', 'fire', 'cold', 'lightning', 'poison', 'magic'].map((k) => [`damage ${k}`, `damage ${k}`]),
        )
        expect(w.findAll('.sources tbody tr.q-set')).toHaveLength(1)
        expect(w.findAll('.sources tbody tr.q-set-bonus')).toHaveLength(1)
        expect(w.get('.sources tbody tr:last-child').classes()).toEqual(['total'])
        // les sources du physique sont rattachées à sa section (en retrait) ; ni les titres ni le total
        expect(w.findAll('.sources tbody tr').map((tr) => tr.classes())).toEqual([
          ['section'],
          ...[[], [], ['q-set'], ['q-set-bonus'], [], [], [], []].map((c) => [...c, 'sub']),
          ['section'],
          ['section'],
          ['section'],
          ['section'],
          ['section'],
          ['total'],
        ])
        await cell.trigger('mouseleave')
        expect(w.find('.sources').exists()).toBe(false)
      })

      it('ne détaille les sources d\'aucun type élémentaire ni magique, seulement son titre', async () => {
        const { w } = await hover([
          FIRE,
          { ...damage('poison', 30, 60, 3), sources: [part('item', 30, 60, 'Venom')] },
          { ...damage('magic', 2, 4), sources: [part('item', 2, 4, 'Ribcracker')] },
        ])
        expect(tip(w)).toEqual([
          ['', 'Min', 'Max'],
          ['Fire damage', '5', '15'],
          ['Poison damage (3 s)', '30', '60'],
          ['Magic damage', '2', '4'],
          ['Total', '37', '79'],
        ])
      })

      it('détaille aussi des dégâts sans source : leur titre puis le total', async () => {
        const { w } = await hover([damage('cold', 1, 3)])
        expect(tip(w)).toEqual([
          ['', 'Min', 'Max'],
          ['Cold damage', '1', '3'],
          ['Total', '1', '3'],
        ])
      })

      it('écrit le minimum et le maximum d\'un type même égaux, la durée du poison dans son libellé', async () => {
        const { w } = await hover([damage('physical', 12, 12), damage('poison', 75, 75, 5), damage('fire', 1, 3)])
        expect(w.findAll('.sources tr.section').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
          ['Physical damage', '12', '12'],
          ['Poison damage (5 s)', '75', '75'],
          ['Fire damage', '1', '3'],
        ])
      })

      it('en français', async () => {
        store.status = { language: 'fr' } as Status
        const { w } = await hover()
        expect(damageRow(w).get('th').text()).toBe('Dégâts')
        expect(damageRow(w).get('td').text()).toMatch(/^99–1 763/)
        expect(w.findAll('.sources tr.section').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
          ['Dégâts physiques', '60', '151'],
          ['Dégâts de feu', '5', '15'],
          ['Dégâts de froid', '1', '3'],
          ['Dégâts de foudre', '1', '1 530'],
          ['Dégâts de poison (3 s)', '30', '60'],
          ['Dégâts magiques', '2', '4'],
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
          'Arrondi',
          'Dégâts de feu',
          'Dégâts de froid',
          'Dégâts de foudre',
          'Dégâts de poison (3 s)',
          'Dégâts magiques',
          'Total',
        ])
      })

      it('en français, la durée du poison dans son libellé', async () => {
        store.status = { language: 'fr' } as Status
        const { w } = await hover([damage('poison', 75, 75, 5)])
        expect(w.get('.sources tr.section').findAll('th, td').map((c) => c.text())).toEqual([
          'Dégâts de poison (5 s)',
          '75',
          '75',
        ])
      })
    })
  })

  it('sans partie choisie, ne montre ni tiret ni tableau vide pour les autres statistiques', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: BASE } })
    expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats', 'resistances'])
    expect(w.find('.none').exists()).toBe(false)
  })
})
