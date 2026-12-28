/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import type { CollectionView, RecentFind, Status } from '../../api'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { store } from '../../store'
import CollectionProgressChart from './CollectionProgressChart.vue'
import CollectionStats from './CollectionStats.vue'

/** 7 December 2026, 3:04 PM, local time */
const AT = new Date(2026, 11, 7, 15, 4).getTime()

/** started collection of the mode shown */
function view(over: Partial<CollectionView> = {}): CollectionView {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'started',
    startedAt: AT,
    found: 687,
    total: 688,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [],
    lastFinds: [],
    progress: [],
    ...over,
  }
}

/** a last find, except its number */
const find = (n: number): RecentFind => ({
  key: `unique:${n}`,
  name: `Find ${n}`,
  foundAt: AT,
  origin: 'scan',
  source: null,
})

const stats = (v: CollectionView) => mount(CollectionStats, { props: { view: v } })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('last finds of the collection', () => {
  it('come in the order received: name, date and time, origin, source when there is one', () => {
    const w = stats(
      view({
        lastFinds: [
          { key: 'unique:120', name: 'Shako', foundAt: AT, origin: 'chronicle', source: 'Baal' },
          { key: 'set:3', name: 'Tal Rasha’s Guardianship', foundAt: AT, origin: 'scan', source: null },
          { key: 'rune:r33', name: 'Zod Rune', foundAt: AT, origin: 'foundBefore', source: null },
          { key: 'runeword:Enigma', name: 'Enigma', foundAt: AT, origin: 'chronicle', source: null },
        ],
      }),
    )
    expect(w.get('.recent h3').text()).toBe('Last finds')
    const rows = w.findAll('.last-finds li')
    expect(rows.map((r) => r.get('.name').text())).toEqual(['Shako', 'Tal Rasha’s Guardianship', 'Zod Rune', 'Enigma'])
    expect(rows.map((r) => r.get('time').text())).toEqual(Array(4).fill('12/07/2026, 03:04 PM'))
    expect(rows.map((r) => r.get('.origin').text())).toEqual(['Chronicle', 'Scan', 'Found before', 'Chronicle'])
    expect(rows.map((r) => r.find('.source').exists())).toEqual([true, false, false, false])
    expect(rows[0].get('.source').text()).toBe('Baal')
  })

  it('write their name in the colour of its kind, as in the game', () => {
    const w = stats(
      view({
        lastFinds: [
          { key: 'unique:1', name: 'a', foundAt: AT, origin: 'scan', source: null },
          { key: 'set:1', name: 'b', foundAt: AT, origin: 'scan', source: null },
          { key: 'rune:r01', name: 'c', foundAt: AT, origin: 'scan', source: null },
          { key: 'runeword:Spirit', name: 'd', foundAt: AT, origin: 'scan', source: null },
        ],
      }),
    )
    expect(w.findAll('.last-finds .name').map((n) => n.classes())).toEqual([
      ['name', 'link', 'q-unique'],
      ['name', 'link', 'q-set'],
      ['name', 'link', 'q-rune'],
      ['name', 'link', 'q-runeword'],
    ])
  })

  it('give way to a short sentence when there is no find', () => {
    const w = stats(view())
    expect(w.find('.last-finds').exists()).toBe(false)
    expect(w.get('.no-finds').text()).toBe('No find yet.')
  })

  it('follows the language of the interface', () => {
    store.status!.language = 'fr'
    const w = stats(view())
    expect(w.get('.recent h3').text()).toBe('Dernières trouvailles')
    expect(w.get('.no-finds').text()).toBe("Aucune trouvaille pour l'instant.")
  })
})

describe('click on a last find', () => {
  it('emits the find', async () => {
    const finds = [find(1), find(2)]
    const w = stats(view({ lastFinds: finds }))
    await w.findAll('.last-finds button')[1].trigger('click')
    expect(w.emitted('find')).toEqual([[finds[1]]])
  })

  it('is explained under the list', () => {
    expect(stats(view()).find('.help').exists()).toBe(false)
    const v = view({ lastFinds: [find(1)] })
    expect(stats(v).get('.help').text()).toBe('Click a find to show it on the wall.')
    store.status!.language = 'fr'
    expect(stats(v).get('.help').text()).toBe('Cliquez sur une trouvaille pour la voir dans le mur.')
  })
})

describe('last finds in the height of their window', () => {
  afterEach(() => vi.unstubAllGlobals())

  /** statistics of four finds, 40 px each, in a list with `height` px of room */
  async function sized(height: number, v = view({ lastFinds: [find(1), find(2), find(3), find(4)] })) {
    const observer = stubResizeObserver()
    const w = stats(v)
    await nextTick()
    const list = w.get('.last-finds').element
    const rows = { height: 40 }
    const resize = (room: number) => {
      vi.spyOn(list, 'clientHeight', 'get').mockReturnValue(room)
      for (const [i, row] of [...list.children].entries()) {
        vi.spyOn(row as HTMLElement, 'offsetTop', 'get').mockReturnValue(i * rows.height)
        vi.spyOn(row as HTMLElement, 'offsetHeight', 'get').mockReturnValue(rows.height)
      }
    }
    resize(height)
    const hidden = () => w.findAll('.last-finds li').map((li) => li.classes().includes('cut'))
    return { w, list, observer, rows, resize, hidden }
  }

  it('shows whole rows only: the row that would be cut and the next ones are hidden', async () => {
    const { list, observer, hidden } = await sized(118)
    observer.resized(list)
    await nextTick()
    expect(hidden()).toEqual([false, false, true, true])
  })

  it('shows more rows when the window grows, all of them when they fit', async () => {
    const { list, observer, resize, hidden } = await sized(80)
    observer.resized(list)
    resize(120)
    observer.resized(list)
    await nextTick()
    expect(hidden()).toEqual([false, false, false, true])
    resize(500)
    observer.resized(list)
    await nextTick()
    expect(hidden()).toEqual([false, false, false, false])
  })

  it('counts the rows again when one of them changes its height', async () => {
    const { list, observer, rows, resize, hidden } = await sized(120)
    observer.resized(list)
    rows.height = 60
    resize(120)
    observer.resized(list.children[0])
    await nextTick()
    expect(hidden()).toEqual([false, false, true, true])
  })

  it('keeps a last row that only the rounding of the sizes makes 1 px too low', async () => {
    const { list, observer, hidden } = await sized(159)
    observer.resized(list)
    await nextTick()
    expect(hidden()).toEqual([false, false, false, false])
  })

  it('looks at the rows of the finds read later, the first ones included', async () => {
    const { w, observer } = await sized(120)
    await w.setProps({ view: view({ lastFinds: [find(5), find(1)] }) })
    for (const row of w.findAll('.last-finds li')) expect(observer.isObserved(row.element)).toBe(true)
    await w.setProps({ view: view() })
    expect(w.find('.last-finds').exists()).toBe(false)
    await w.setProps({ view: view({ lastFinds: [find(6)] }) })
    expect(observer.isObserved(w.get('.last-finds').element)).toBe(true)
  })

  it('stops looking at the sizes once closed', async () => {
    const { w, list, observer } = await sized(120)
    expect(observer.isObserved(list)).toBe(true)
    w.unmount()
    expect(observer.isObserved(list)).toBe(false)
  })
})

describe('progress of the collection', () => {
  it('comes before the last finds', () => {
    expect(stats(view()).findAll('h3').map((h) => h.text())).toEqual(['Progress', 'Last finds'])
  })

  it('is drawn by the chart, on the total of the collection', () => {
    const w = stats(view({ progress: [{ date: '2026-12-01', found: 344 }] }))
    expect(w.get('.progress h3').text()).toBe('Progress')
    expect(w.get('.progress svg').attributes('aria-label')).toBe('On 12/01/2026: 344 / 688 found')
  })

  it('gives the start of the collection to the chart, for the pace of the finds', () => {
    expect(stats(view()).getComponent(CollectionProgressChart).props('startedAt')).toBe(AT)
  })

  it('follows the language of the interface', () => {
    store.status!.language = 'fr'
    expect(stats(view()).get('.progress h3').text()).toBe('Progression')
  })
})
