import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { statValues } from '../statValues.fixture'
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

    it('ne montre que les autres statistiques, avec les titres de leurs colonnes', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, only: 'others' } })
      expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats'])
      expect(w.findAll('table.stats thead th').map((c) => c.text())).toEqual(['', 'Base', 'With items'])
      expect(rows(w)).toEqual([
        ['Faster cast rate', '0%', '20%'],
        ['Magic find', '0%', '150%'],
        ['Damage reduced', '0', '7'],
      ])
    })

    it('montre un tiret quand aucune autre statistique n’a de valeur', () => {
      const w = mount(StatsPanel, { props: { base: BASE, equipped: BASE, only: 'others' } })
      expect(w.find('table').exists()).toBe(false)
      expect(w.get('.none').text()).toBe('—')
    })
  })

  it('sans partie choisie, ne montre ni tiret ni tableau vide pour les autres statistiques', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: BASE } })
    expect(w.findAll('table').map((t) => t.classes()[0])).toEqual(['stats', 'resistances'])
    expect(w.find('.none').exists()).toBe(false)
  })
})
