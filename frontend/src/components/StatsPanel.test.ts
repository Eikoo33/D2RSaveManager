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
  resistances: { fire: [75, 75, 15], cold: [30, -10, -70], lightning: [0, -40, -100], poison: [0, -40, -100] },
  maxResistances: { fire: 80, cold: 75, lightning: 75, poison: 75 },
  castRate: 20,
  magicFind: 150,
  damageReduced: 7,
})

/** lignes du tableau : [libellé, base, avec objets] */
const rows = (w: ReturnType<typeof mount>) =>
  w.findAll('tbody tr:not(.difficulty)').map((tr) => tr.findAll('th, td').map((c) => c.text()))
const row = (w: ReturnType<typeof mount>, label: string) =>
  w.findAll('tbody tr').find((tr) => tr.get('th').text().startsWith(label))!

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('statistiques d’un porteur', () => {
  it('montre la base et les valeurs avec objets, dans l’ordre de l’écran du jeu (enfer par défaut)', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED, points: { stat: 5, skill: 2 } } })
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['', 'Base', 'With items'])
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
      ['Fire resistance max 80%', '-100%', '15%'],
      ['Cold resistance max 75%', '-100%', '-70%'],
      ['Lightning resistance max 75%', '-100%', '-100%'],
      ['Poison resistance max 75%', '-100%', '-100%'],
      ['Faster cast rate', '0%', '20%'],
      ['Magic find', '0%', '150%'],
      ['Damage reduced', '0', '7'],
    ])
  })

  it('distingue une valeur montée ou baissée par les objets', () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED } })
    expect(row(w, 'Strength').get('td.equipped').classes()).toContain('raised')
    expect(row(w, 'Dexterity').get('td.equipped').classes()).toContain('lowered')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('raised')
    expect(row(w, 'Vitality').get('td.equipped').classes()).not.toContain('lowered')
  })

  it('change de difficulté pour les résistances et marque une résistance à son maximum', async () => {
    const w = mount(StatsPanel, { props: { base: BASE, equipped: EQUIPPED } })
    const buttons = w.findAll('tr.difficulty button')
    expect(buttons.map((b) => [b.text(), b.attributes('aria-pressed')])).toEqual([
      ['Normal', 'false'],
      ['Nightmare', 'false'],
      ['Hell', 'true'],
    ])
    expect(buttons.every((b) => !b.classes('ghost'))).toBe(true)
    expect(row(w, 'Fire').get('td.equipped').classes()).not.toContain('capped')
    await buttons[0].trigger('click')
    expect(buttons[0].attributes('aria-pressed')).toBe('true')
    expect(row(w, 'Fire').findAll('td').map((c) => c.text())).toEqual(['0%', '75%'])
    expect(row(w, 'Fire').get('td.equipped').classes()).not.toContain('capped')
    await buttons[1].trigger('click')
    expect(row(w, 'Fire').findAll('td').map((c) => c.text())).toEqual(['-40%', '75%'])
    await buttons[0].trigger('click')
    expect(row(w, 'Cold').get('td.equipped').text()).toBe('30%')
    const capped = mount(StatsPanel, {
      props: { base: BASE, equipped: statValues({ resistances: { ...EQUIPPED.resistances, cold: [75, 75, 75] } }) },
    })
    expect(row(capped, 'Cold').get('td.equipped').classes()).toContain('capped')
  })

  it('cache les lignes sans valeur : mercenaire sans vitalité, énergie, mana ni endurance, ni points', () => {
    const merc = statValues({ vitality: null, energy: null, mana: null, stamina: null })
    const w = mount(StatsPanel, { props: { base: merc, equipped: merc } })
    expect(rows(w).map((r) => r[0])).toEqual([
      'Strength',
      'Dexterity',
      'Life',
      'Fire resistance max 75%',
      'Cold resistance max 75%',
      'Lightning resistance max 75%',
      'Poison resistance max 75%',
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
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['', 'Base', 'Avec objets'])
    expect(w.findAll('tr.difficulty button').map((b) => b.text())).toEqual(['Normal', 'Cauchemar', 'Enfer'])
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
      ['Résistance au feu max. 75 %', '-100 %', '-100 %'],
      ['Résistance au froid max. 75 %', '-100 %', '-100 %'],
      ['Résistance à la foudre max. 75 %', '-100 %', '-100 %'],
      ['Résistance au poison max. 75 %', '-100 %', '-100 %'],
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
})
