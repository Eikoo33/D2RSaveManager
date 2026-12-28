/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { ProgressPoint, Status } from '../../api'
import { collection } from '../../collection'
import { store } from '../../store'
import CollectionProgressChart from './CollectionProgressChart.vue'

const chart = (progress: ProgressPoint[], total = 100, startedAt: number | null = null) =>
  mount(CollectionProgressChart, { props: { progress, total, startedAt } })

enableAutoUnmount(afterEach)
afterEach(() => vi.useRealTimers())

beforeEach(() => {
  localStorage.clear()
  collection.choice = { which: 'global' }
  vi.useFakeTimers({ toFake: ['Date'], now: new Date(2026, 11, 31, 12) })
  store.status = { language: 'en' } as Status
})

describe('CollectionProgressChart', () => {
  it('shows a short sentence and no chart without a find', () => {
    const w = chart([])
    expect(w.get('.no-progress').text()).toBe('No find to chart yet.')
    expect(w.find('svg').exists()).toBe(false)
  })

  it('draws the steps of several days and their area, the last point marked', () => {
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

  it('labels its axes: first and last day, 0 and the total, the count found at the last point', () => {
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

  it('says the numbers in words, for a screen reader and in the caption', () => {
    const w = chart([
      { date: '2026-12-01', found: 10 },
      { date: '2026-12-31', found: 60 },
    ])
    const text = 'From 12/01/2026 to 12/31/2026: 60 / 100 found'
    expect(w.get('svg').attributes('role')).toBe('img')
    expect(w.get('svg').attributes('aria-label')).toBe(text)
    expect(w.get('figcaption').text()).toBe(text)
  })

  it('shows the point of a single day and its value, without a line', () => {
    const w = chart([{ date: '2026-12-01', found: 25 }])
    expect(w.find('path').exists()).toBe(false)
    const dot = w.get('circle.last')
    expect([dot.attributes('cx'), dot.attributes('cy')]).toEqual(['150', '75'])
    expect(w.findAll('.x-labels span').map((s) => s.text())).toEqual(['12/01/2026'])
    expect(w.get('.y-found').text()).toBe('25')
    expect(w.get('svg').attributes('aria-label')).toBe('On 12/01/2026: 25 / 100 found')
  })

  it('speaks French', () => {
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

describe('recent pace of the finds, under the chart', () => {
  const PROGRESS = [
    { date: '2025-11-01', found: 10 },
    { date: '2026-06-01', found: 1300 },
    { date: '2026-11-01', found: 1320 },
    { date: '2026-12-10', found: 1325 },
    { date: '2026-12-31', found: 1326 },
  ]
  const pace = (w: ReturnType<typeof chart>) => w.get('.pace-text').text()

  it('counts the finds of the last 30 days, and keeps the caption of the chart', () => {
    const w = chart(PROGRESS, 1500)
    expect(pace(w)).toBe('6 finds in the last 30 days')
    expect(w.get('figcaption').text()).toBe('From 11/01/2025 to 12/31/2026: 1,326 / 1,500 found')
  })

  it('says one find in the singular, and none in words', () => {
    const one = [
      { date: '2026-11-01', found: 4 },
      { date: '2026-12-31', found: 5 },
    ]
    expect(pace(chart(one))).toBe('1 find in the last 30 days')
    expect(pace(chart([PROGRESS[0]]))).toBe('No find in the last 30 days')
  })

  it('says nothing about the pace without a find', () => {
    expect(chart([]).find('.pace').exists()).toBe(false)
  })

  it('leaves out the day the global collection started, not the one of a dated collection', () => {
    const startedAt = new Date(2026, 11, 10, 15, 4).getTime()
    // the global collection takes over the items already owned, all dated that day; a dated collection takes over none
    expect(pace(chart(PROGRESS, 1500, startedAt))).toBe('1 find in the last 30 days')
    collection.choice = { which: 'dated' }
    expect(pace(chart(PROGRESS, 1500, startedAt))).toBe('6 finds in the last 30 days')
  })

  it('says nothing about the pace of a trophy, which is over, nor offers a period', () => {
    collection.choice = { which: 'trophy', started: 1 }
    const w = chart(PROGRESS, 1500)
    expect(w.find('figcaption').exists()).toBe(true)
    expect(w.find('.pace').exists()).toBe(false)
    collection.choice = { which: 'dated' }
    expect(pace(chart(PROGRESS, 1500))).toBe('6 finds in the last 30 days')
  })

  /** chart attached to the document (focus, clicks outside), with the button of the period */
  const attached = () =>
    mount(CollectionProgressChart, {
      props: { progress: PROGRESS, total: 1500, startedAt: null },
      attachTo: document.body,
    })
  type W = ReturnType<typeof attached>
  const trigger = (w: W) => w.get('button.period-button')
  const choices = (w: W) => w.findAll('.periods button')
  const choose = async (w: W, label: string) => {
    await trigger(w).trigger('click')
    await choices(w)
      .find((b) => b.text() === label)!
      .trigger('click')
  }

  it('opens the periods from its button, on the current one, with the focus', async () => {
    const w = attached()
    expect(trigger(w).text()).toBe('Period')
    expect(trigger(w).attributes('aria-expanded')).toBe('false')
    expect(choices(w)).toEqual([])
    await trigger(w).trigger('click')
    expect(trigger(w).attributes('aria-expanded')).toBe('true')
    expect(w.get('.periods').classes()).toContain('floats')
    expect(w.get('.periods [role="group"]').attributes('aria-label')).toBe('Period')
    expect(choices(w).map((b) => b.text())).toEqual(['7 days', '30 days', '90 days', '1 year', 'Since the beginning'])
    expect(choices(w).map((b) => b.attributes('aria-pressed'))).toEqual(['false', 'true', 'false', 'false', 'false'])
    expect(document.activeElement).toBe(choices(w)[1].element)
  })

  it.each([
    ['7 days', '1 find in the last 7 days'],
    ['90 days', '26 finds in the last 90 days'],
    ['1 year', '1,316 finds in the last year'],
    ['Since the beginning', '1,326 finds since the beginning'],
  ])('counts the finds of the period chosen: %s', async (label, text) => {
    const w = attached()
    await choose(w, label)
    expect(pace(w)).toBe(text)
    expect(w.find('.periods').exists()).toBe(false)
    expect(document.activeElement).toBe(trigger(w).element)
  })

  it('closes the periods when the current one is chosen again', async () => {
    const w = attached()
    await choose(w, '30 days')
    expect(w.find('.periods').exists()).toBe(false)
    expect(pace(w)).toBe('6 finds in the last 30 days')
  })

  it('closes the periods without a choice: Escape, second click on the button, click elsewhere', async () => {
    const w = attached()
    await trigger(w).trigger('click')
    await choices(w)[0].trigger('keydown', { key: 'Escape' })
    expect(w.find('.periods').exists()).toBe(false)
    expect(document.activeElement).toBe(trigger(w).element)

    await trigger(w).trigger('click')
    await trigger(w).trigger('click')
    expect(w.find('.periods').exists()).toBe(false)

    await trigger(w).trigger('click')
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('.periods').exists()).toBe(false)
    expect(pace(w)).toBe('6 finds in the last 30 days')
  })

  it('keeps the period chosen in the browser', async () => {
    await choose(attached(), '90 days')
    expect(pace(chart(PROGRESS))).toBe('26 finds in the last 90 days')
  })

  it.each(['century', 'toString'])('goes back to 30 days when the period kept is unknown: %s', (kept) => {
    localStorage.setItem('d2r.collectionPacePeriod', kept)
    expect(pace(chart(PROGRESS))).toBe('6 finds in the last 30 days')
  })

  it('speaks French', async () => {
    store.status!.language = 'fr'
    const w = attached()
    expect(trigger(w).text()).toBe('Période')
    expect(pace(w)).toBe('6 trouvailles ces 30 derniers jours')
    await choose(w, '7 jours')
    expect(pace(w)).toBe('1 trouvaille ces 7 derniers jours')
    await choose(w, 'Depuis le début')
    expect(pace(w)).toBe('1\u202f326 trouvailles depuis le début')
    await trigger(w).trigger('click')
    expect(choices(w).map((b) => b.text())).toEqual(['7 jours', '30 jours', '90 jours', '1 an', 'Depuis le début'])
    await choices(w)[3].trigger('click')
    expect(pace(chart([PROGRESS[0]]))).toBe('Aucune trouvaille depuis un an')
  })
})
