import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { ProgressPoint, Status } from '../api'
import { store } from '../store'
import CollectionProgressChart from './CollectionProgressChart.vue'

const chart = (progress: ProgressPoint[], total = 100) => mount(CollectionProgressChart, { props: { progress, total } })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('CollectionProgressChart', () => {
  it('sans trouvaille : une courte phrase, pas de graphique', () => {
    const w = chart([])
    expect(w.get('.no-progress').text()).toBe('No find to chart yet.')
    expect(w.find('svg').exists()).toBe(false)
  })

  it('plusieurs jours : les marches et leur aire, le dernier point marqué', () => {
    const w = chart([
      { date: '2026-12-01', found: 10 },
      { date: '2026-12-04', found: 40 },
      { date: '2026-12-31', found: 60 },
    ])
    expect(w.get('svg').attributes('viewBox')).toBe('0 0 300 100')
    expect(w.get('path.line').attributes('d')).toBe('M0 90 H30 V60 H300 V40')
    expect(w.get('path.area').attributes('d')).toBe('M0 90 H30 V60 H300 V40 V100 H0 Z')
    const dot = w.get('circle.last')
    expect([dot.attributes('cx'), dot.attributes('cy')]).toEqual(['300', '40'])
  })

  it('les axes : premier et dernier jour, 0 et le total, le compte trouvé au dernier point', () => {
    const w = chart(
      [
        { date: '2026-12-01', found: 10 },
        { date: '2026-12-31', found: 1200 },
      ],
      1500,
    )
    expect(w.findAll('.x-labels span').map((s) => s.text())).toEqual(['12/01/2026', '12/31/2026'])
    expect(w.get('.y-total').text()).toBe('1,500')
    expect(w.get('.y-zero').text()).toBe('0')
    const found = w.get('.y-found')
    expect(found.text()).toBe('1,200')
    expect(found.attributes('style')).toBe('top: 20%;')
  })

  it('dit les nombres en mots, pour le lecteur d’écran et en légende', () => {
    const w = chart([
      { date: '2026-12-01', found: 10 },
      { date: '2026-12-31', found: 60 },
    ])
    const text = 'From 12/01/2026 to 12/31/2026: 60 / 100 found'
    expect(w.get('svg').attributes('role')).toBe('img')
    expect(w.get('svg').attributes('aria-label')).toBe(text)
    expect(w.get('figcaption').text()).toBe(text)
  })

  it('un seul jour : le point et sa valeur, sans ligne', () => {
    const w = chart([{ date: '2026-12-01', found: 25 }])
    expect(w.find('path').exists()).toBe(false)
    const dot = w.get('circle.last')
    expect([dot.attributes('cx'), dot.attributes('cy')]).toEqual(['150', '75'])
    expect(w.findAll('.x-labels span').map((s) => s.text())).toEqual(['12/01/2026'])
    expect(w.get('.y-found').text()).toBe('25')
    expect(w.get('svg').attributes('aria-label')).toBe('On 12/01/2026: 25 / 100 found')
  })

  it('en français', () => {
    store.status!.language = 'fr'
    const w = chart(
      [
        { date: '2026-12-01', found: 10 },
        { date: '2026-12-31', found: 1200 },
      ],
      1500,
    )
    expect(w.get('figcaption').text()).toBe('Du 01/12/2026 au 31/12/2026 : 1\u202f200 / 1\u202f500 trouvés')
    expect(chart([]).get('.no-progress').text()).toBe("Aucune trouvaille à tracer pour l'instant.")
    expect(chart([{ date: '2026-12-01', found: 25 }]).get('figcaption').text()).toBe('Le 01/12/2026 : 25 / 100 trouvés')
  })
})
