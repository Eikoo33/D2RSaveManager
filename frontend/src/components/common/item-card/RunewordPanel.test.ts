/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type RunewordInfo, type SetOwner, type Status } from '../../../api'
import { store } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import RunewordPanel from './RunewordPanel.vue'

const item = (runeword: boolean, name = 'Spirit', category = 'shield') =>
  ({ code: 'pa9', name, category, categoryLabel: 'Shield', quality: 'normal', runeword }) as DescribedItem

const owner = (itemId: string, ownerName: string, over: Partial<SetOwner> = {}): SetOwner => ({
  itemId,
  ownerType: 'character',
  ownerId: `id-${ownerName}`,
  ownerName,
  ownerClass: null,
  folder: '',
  archived: false,
  location: 'inventory',
  locationLabel: 'Inventory',
  ...over,
})

const info = (owners: SetOwner[], name = 'Spirit', categoryLabel = 'Shield'): RunewordInfo => ({
  name,
  category: 'shield',
  categoryLabel,
  owners,
})

const TWO = info([
  owner('i1', 'Azula'),
  owner('i2', 'MuleRw', { archived: true, folder: 'Mules', locationLabel: 'Stash' }),
])

/** promise resolved later, to watch the loading */
function deferred<T>() {
  let resolve!: (v: T) => void
  const promise = new Promise<T>((r) => (resolve = r))
  return { promise, resolve }
}

/** the count of the header: what is seen, then what a screen reader says */
const count = (w: VueWrapper) => [
  w.get('.title > .faint > [aria-hidden="true"]').text(),
  w.get('.title > .faint > .sr-only').text(),
]

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
})

describe('copies of a runeword', () => {
  it('shows nothing and asks for nothing for an item without a runeword', () => {
    const runeword = vi.spyOn(api, 'runeword')
    const w = mount(RunewordPanel, { props: { item: item(false) } })
    expect(w.find('.runeword-panel').exists()).toBe(false)
    expect(runeword).not.toHaveBeenCalled()
  })

  it('tells the loading, then lists the copies of the same family of base, the item shown marked', async () => {
    const pending = deferred<RunewordInfo>()
    const runeword = vi.spyOn(api, 'runeword').mockReturnValue(pending.promise)
    const w = mount(RunewordPanel, { props: { item: item(true), itemId: 'i2' } })
    expect(runeword).toHaveBeenCalledWith('Spirit', 'shield')
    expect(w.get('.runeword-panel').text()).toBe('Loading…')
    pending.resolve(TWO)
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe('Copies')
    // the family of the bases, discreet, before the number
    expect(count(w)).toEqual(['Shield · 2', 'Shield · 2 copies'])
    expect(w.get('.title .note').text()).toBe('Shield ·')
    expect(w.text()).not.toContain('Spirit')
    expect(w.find('.type-icon').exists()).toBe(false)
    expect(w.text()).not.toContain('only copy')
    const rows = w.findAll('.owners li')
    expect(rows.map((r) => [r.text(), r.classes()])).toEqual([
      ['Azula · Inventory', []],
      ['MuleRw · StashMulesArchived in “Mules”', ['self']],
    ])
    expect(rows[1].getComponent(FolderBadge).attributes('title')).toBe('Archived in “Mules”')
    expect(rows[0].find('.badge').exists()).toBe(false)
  })

  it('opens the sheet of the owner on the chosen copy', async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'id-MuleRw', itemId: 'i2' })
  })

  it('lists the owners without a link to them when it is read-only', async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true), readOnly: true } })
    await flushPromises()
    expect(w.findAll('.owners li').map((o) => o.text())).toEqual([
      'Azula · Inventory',
      'MuleRw · StashMulesArchived in “Mules”',
    ])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it('tells the only copy, in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'runeword').mockResolvedValue(info([owner('i1', 'Azula')], 'Esprit', 'Bouclier'))
    const w = mount(RunewordPanel, { props: { item: item(true, 'Esprit') } })
    expect(w.text()).toBe('Chargement…')
    await flushPromises()
    expect(count(w)).toEqual(['Bouclier · 1', 'Bouclier · 1 exemplaire'])
    expect(w.get('.title + .faint').text()).toBe('Seul exemplaire possédé.')
  })

  it('shows the error of the loading and leaves the panel empty', async () => {
    vi.spyOn(api, 'runeword').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.runeword-panel').text()).toBe('')
  })

  it('loads again after a change of the saves', async () => {
    const runeword = vi.spyOn(api, 'runeword')
    runeword.mockResolvedValueOnce(TWO).mockResolvedValueOnce(info([owner('i1', 'Azula')]))
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(runeword).toHaveBeenCalledTimes(2)
    expect(w.findAll('.owners li')).toHaveLength(1)
    expect(count(w)).toEqual(['Shield · 1', 'Shield · 1 copy'])
  })

  it('writes 0 copy in the singular in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'runeword').mockResolvedValue(info([], 'Esprit', 'Bouclier'))
    const w = mount(RunewordPanel, { props: { item: item(true, 'Esprit'), readOnly: true } })
    await flushPromises()
    expect(count(w)).toEqual(['Bouclier · 0', 'Bouclier · 0 exemplaire'])
  })

  it('ignores the answer for a runeword no longer shown, its name or its family changed', async () => {
    const first = deferred<RunewordInfo>()
    const second = deferred<RunewordInfo>()
    const third = deferred<RunewordInfo>()
    const runeword = vi
      .spyOn(api, 'runeword')
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise)
      .mockReturnValueOnce(third.promise)
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await w.setProps({ item: item(true, 'Spirit', 'weapon') })
    await w.setProps({ item: item(true, 'Insight', 'weapon') })
    expect(runeword.mock.calls).toEqual([
      ['Spirit', 'shield'],
      ['Spirit', 'weapon'],
      ['Insight', 'weapon'],
    ])
    first.resolve(TWO)
    second.resolve(info([owner('i5', 'Kara')], 'Spirit', 'Weapon'))
    await flushPromises()
    expect(w.find('.title').exists()).toBe(false)
    third.resolve(info([owner('i9', 'Kara')], 'Insight', 'Weapon'))
    await flushPromises()
    expect(w.findAll('.owners li').map((r) => r.text())).toEqual(['Kara · Inventory'])
  })

  it('empties when the item shown no longer has a runeword', async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    await w.setProps({ item: item(false) })
    expect(w.find('.runeword-panel').exists()).toBe(false)
  })
})
