import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemPage, Status } from '../api'
import { NO_FILTER } from '../itemFilters'
import { store } from '../store'
import ItemFilters from './ItemFilters.vue'

const FACETS = {
  qualities: [
    { key: 'unique', label: 'Unique', count: 3 },
    { key: 'runeword', label: 'Runeword', count: 2 },
  ],
  categories: [
    { key: 'char', label: 'Charms', count: 5 },
    { key: 'weap', label: 'Weapons', count: 4 },
  ],
  owners: [{ key: 'c1', label: 'Lydia', count: 7 }],
  codes: [{ key: 'cm3,cm4', label: 'Grand Charm', count: 3 }],
} as ItemPage

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

const show = (filters: Partial<typeof NO_FILTER> = {}, facets: ItemPage | null = FACETS) =>
  mount(ItemFilters, { props: { filters: { ...NO_FILTER, ...filters }, facets }, attachTo: document.body })
type W = ReturnType<typeof show>
const chip = (w: W, label: string) => w.findAll('.chip').find((c) => c.text().startsWith(label))!

describe('search window', () => {
  it('puts the cursor in the search field when it opens', () => {
    const w = show()
    expect(document.activeElement).toBe(w.get('input[type=search]').element)
    w.unmount()
  })

  it('shows the filters it receives', () => {
    const w = show({
      q: 'shako',
      category: 'char',
      code: 'cm3,cm4',
      quality: 'unique',
      scope: 'archived',
      owner: 'c1',
      ethereal: true,
      minSockets: 4,
    })
    expect((w.get('input[type=search]').element as HTMLInputElement).value).toBe('shako')
    expect(w.findAll('.chip.on').map((c) => c.text())).toEqual(['Unique 3', 'Charms 5', 'Grand Charm 3'])
    expect(w.get('.view-selector [aria-pressed=true]').text()).toBe('Archived')
    expect(w.findAll('input[type=checkbox]').map((c) => (c.element as HTMLInputElement).checked)).toEqual([true, false])
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['4', 'c1'])
    w.unmount()
  })

  it('leaves out the qualities, the types and the owners until the first results', () => {
    const w = show({}, null)
    expect(w.findAll('.block-title').map((b) => b.text())).toEqual(['Location', 'Options'])
    expect(w.findAll('select.owner option').map((o) => o.text())).toEqual(['All'])
    w.unmount()
  })

  it.each<[string, (w: W) => Promise<unknown>, Partial<typeof NO_FILTER>]>([
    ['the text', (w) => w.get('input[type=search]').setValue('ber'), { q: 'ber' }],
    ['an example', (w) => w.findAll('.examples button')[1].trigger('click'), { q: 'ber|jah' }],
    ['the scope', (w) => w.findAll('.view-selector button')[1].trigger('click'), { scope: 'active' }],
    ['a quality', (w) => chip(w, 'Runeword').trigger('click'), { quality: 'runeword' }],
    ['the chosen quality again', (w) => chip(w, 'Unique').trigger('click'), { quality: '' }],
    ['a type', (w) => chip(w, 'Weapons').trigger('click'), { category: 'weap' }],
    ['a size of charm', (w) => chip(w, 'Grand Charm').trigger('click'), { code: 'cm3,cm4' }],
    ['the ethereal option', (w) => w.findAll('input[type=checkbox]')[0].setValue(true), { ethereal: true }],
    ['the buffer option', (w) => w.findAll('input[type=checkbox]')[1].setValue(true), { buffered: true }],
    ['the sockets, as a number', (w) => w.findAll('select')[0].setValue('4'), { minSockets: 4 }],
    ['the owner', (w) => w.get('select.owner').setValue('c1'), { owner: 'c1' }],
  ])('sends only the filter that changes: %s', async (_name, act, change) => {
    const w = show({ category: 'char', quality: 'unique' })
    await act(w)
    expect(w.emitted('change')).toEqual([[change]])
    w.unmount()
  })

  it('asks for the reset of the filters', async () => {
    const w = show({ q: 'ber' })
    await w.get('.filters > button').trigger('click')
    expect(w.emitted('reset')).toHaveLength(1)
    expect(w.emitted('change')).toBeUndefined()
    w.unmount()
  })
})
