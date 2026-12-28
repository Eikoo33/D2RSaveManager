/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CollectionEntry, Status } from '../../api'
import { itemIcon, itemImage } from '../../itemIcons'
import { store } from '../../store'
import CollectionTile from './CollectionTile.vue'

/** entry of the wall: an owned unique, except what `over` changes */
function entry(over: Partial<CollectionEntry> = {}): CollectionEntry {
  return {
    key: 'unique:0',
    name: 'The Gnasher',
    code: 'hax',
    category: 'weap',
    uniqueId: 0,
    setItemId: null,
    runes: [],
    state: 'owned',
    find: { foundAt: 1, origin: 'scan', source: null, novelty: false },
    copies: [],
    ...over,
  }
}

const missing = (over: Partial<CollectionEntry> = {}) => entry({ state: 'missing', find: null, ...over })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('tile of the collection wall', () => {
  it('shows a found entry by its image and its name, in a button that tells its state', () => {
    const w = mount(CollectionTile, { props: { entry: entry() } })
    const button = w.get('button')
    expect(button.classes()).toContain('owned')
    expect(button.attributes('aria-label')).toBe('The Gnasher (found)')
    expect(button.attributes('title')).toBe('The Gnasher (found)')
    expect(w.get('img').attributes('src')).toBe(itemImage('hax', { uniqueId: 0 }))
    expect(w.get('.name').text()).toBe('The Gnasher')
    expect(w.get('.name').classes()).toContain('q-unique')
    expect(w.find('.gone').exists()).toBe(false)
    expect(w.find('.new').exists()).toBe(false)
  })

  it.each([
    ['unique:0', 'q-unique'],
    ['set:139', 'q-set'],
  ])('opens a missing unique or set item, greyed, in a button that tells its state (%s)', async (key, tone) => {
    const w = mount(CollectionTile, { props: { entry: missing({ key, name: 'Codex' }) } })
    const button = w.get('button.tile')
    expect(button.classes()).toContain('missing')
    expect(button.attributes('role')).toBeUndefined()
    expect(button.attributes('aria-label')).toBe('Codex (missing)')
    expect(w.get('.name').classes()).toContain(tone)
    await button.trigger('click')
    expect(w.emitted('open')).toEqual([[]])
  })

  it.each([
    ['rune:r01', 'q-rune'],
    ['runeword:spirit', 'q-runeword'],
  ])('shows a missing rune or runeword greyed, as an image that opens nothing (%s)', async (key, tone) => {
    const w = mount(CollectionTile, { props: { entry: missing({ key, name: 'Codex' }) } })
    expect(w.find('button').exists()).toBe(false)
    const tile = w.get('.tile')
    expect(tile.classes()).toContain('missing')
    expect(tile.attributes('role')).toBe('img')
    expect(tile.attributes('aria-label')).toBe('Codex (missing)')
    expect(w.get('.name').classes()).toContain(tone)
    await tile.trigger('click')
    expect(w.emitted('open')).toBeUndefined()
  })

  it('marks discreetly a found entry that is no longer owned', () => {
    const w = mount(CollectionTile, { props: { entry: entry({ state: 'notOwned' }) } })
    const button = w.get('button')
    expect(button.classes()).toContain('notOwned')
    expect(button.attributes('aria-label')).toBe('The Gnasher (found, no longer owned)')
    expect(w.get('.gone').attributes('aria-hidden')).toBe('true')
  })

  it('marks a new find, and tells it in the accessible name', () => {
    const find = { foundAt: 1, origin: 'chronicle' as const, source: null, novelty: true }
    const w = mount(CollectionTile, { props: { entry: entry({ find }) } })
    expect(w.get('button').classes()).toContain('novelty')
    expect(w.get('button').attributes('aria-label')).toBe('The Gnasher (found, new find)')
    expect(w.get('.new').text()).toBe('New')
  })

  it('draws a runeword by its runes side by side, in order, and its name below', () => {
    const runeword = entry({
      key: 'runeword:spirit',
      name: 'Spirit',
      code: null,
      category: null,
      uniqueId: null,
      runes: ['r07', 'r10', 'r09', 'r11'],
    })
    const w = mount(CollectionTile, { props: { entry: runeword } })
    expect(w.get('.tile').classes()).toContain('runeword')
    expect(w.findAll('img').map((i) => i.attributes('src'))).toEqual(['r07', 'r10', 'r09', 'r11'].map(itemIcon))
    expect(w.get('.name').text()).toBe('Spirit')
    expect(w.get('.name').classes()).toContain('q-runeword')
  })

  it('draws the pictogram of its category for a rune or an item without an image', () => {
    const w = mount(CollectionTile, {
      props: { entry: missing({ key: 'runeword:x', code: null, category: null, runes: ['zzz'] }) },
    })
    expect(w.find('img').exists()).toBe(false)
    expect(w.findAll('svg.pic-svg')).toHaveLength(1)
    const rune = mount(CollectionTile, {
      props: { entry: missing({ key: 'rune:zzz', code: 'zzz', category: 'rune', uniqueId: null }) },
    })
    expect(rune.get('.name').classes()).toContain('q-rune')
    expect(rune.findAll('svg.pic-svg')).toHaveLength(1)
  })

  it('emits the opening, and tells that it is shown', async () => {
    const w = mount(CollectionTile, { props: { entry: entry(), shown: true } })
    expect(w.get('button').classes()).toContain('shown')
    expect(w.get('button').attributes('aria-current')).toBe('true')
    const closed = mount(CollectionTile, { props: { entry: entry() } })
    expect(closed.get('button').attributes('aria-current')).toBeUndefined()
    await w.get('button').trigger('click')
    expect(w.emitted('open')).toEqual([[]])
  })

  it('writes smaller a name with a word that would leave the tile, and keeps the size of the others', () => {
    const long = mount(CollectionTile, { props: { entry: entry({ name: 'Messerschmidt’s Reaver' }) } })
    expect(long.get('.name').classes()).toContain('smaller')
    const short = mount(CollectionTile, { props: { entry: entry() } })
    expect(short.get('.name').classes()).toEqual(['name', 'q-unique'])
  })

  it('keeps the size of the name of a runeword, whose tile widens', () => {
    const runeword = entry({ key: 'runeword:x', name: 'Messerschmidt’s Reaver', runes: ['r07'] })
    const w = mount(CollectionTile, { props: { entry: runeword } })
    expect(w.get('.name').classes()).toEqual(['name', 'q-runeword'])
  })

  it('follows the language of the interface for its state', () => {
    store.status!.language = 'fr'
    const w = mount(CollectionTile, { props: { entry: entry({ state: 'notOwned' }) } })
    expect(w.get('button').attributes('aria-label')).toBe('The Gnasher (trouvé, plus possédé)')
  })
})
