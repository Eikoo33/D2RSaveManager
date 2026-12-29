/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type SetOwner, type Status, type UniqueInfo } from '../../../api'
import { store } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import UniquePanel from './UniquePanel.vue'

const item = (uniqueId: number | null) =>
  ({ code: 'rin', category: 'ring', categoryLabel: 'Ring', quality: 'unique', uniqueId }) as DescribedItem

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

const info = (owners: SetOwner[], name = 'The Stone of Jordan'): UniqueInfo => ({
  id: 122,
  name,
  baseName: 'Ring',
  owners,
})

const TWO = info([
  owner('i1', 'Azula'),
  owner('i2', 'MuleRing', { archived: true, folder: 'Mules', locationLabel: 'Stash' }),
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

describe('copies of a unique', () => {
  it('shows nothing and asks for nothing for an item that is not a unique', () => {
    const unique = vi.spyOn(api, 'unique')
    const w = mount(UniquePanel, { props: { item: item(null) } })
    expect(w.find('.unique-panel').exists()).toBe(false)
    expect(unique).not.toHaveBeenCalled()
  })

  it('keeps the copies shown while the saves that changed are read again, then shows the new ones', async () => {
    const reread = deferred<UniqueInfo>()
    vi.spyOn(api, 'unique').mockResolvedValueOnce(TWO).mockReturnValueOnce(reread.promise)
    const w = mount(UniquePanel, { props: { item: item(122), itemId: 'i2' } })
    await flushPromises()
    const row = w.get('.owners li').element
    store.revision++
    await flushPromises()
    expect(w.findAll('.owners li').map((r) => r.text())).toEqual([
      'Azula · Inventory',
      'MuleRing · StashMulesArchived in “Mules”',
    ])
    reread.resolve(info([owner('i1', 'Azula', { locationLabel: 'Cube' })]))
    await flushPromises()
    expect(w.findAll('.owners li').map((r) => r.text())).toEqual(['Azula · Cube'])
    expect(w.get('.owners li').element).toBe(row)
  })

  it('tells the loading, then lists the copies and their owners, the item shown marked', async () => {
    const pending = deferred<UniqueInfo>()
    const unique = vi.spyOn(api, 'unique').mockReturnValue(pending.promise)
    const w = mount(UniquePanel, { props: { item: item(122), itemId: 'i2' } })
    expect(unique).toHaveBeenCalledWith(122)
    expect(w.get('.unique-panel').text()).toBe('Loading…')
    pending.resolve(TWO)
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe('Copies')
    expect(count(w)).toEqual(['2', '2 copies'])
    // the name and the image of the item are in its description, above
    expect(w.text()).not.toContain('The Stone of Jordan')
    expect(w.find('.type-icon').exists()).toBe(false)
    expect(w.text()).not.toContain('only copy')
    const rows = w.findAll('.owners li')
    expect(rows.map((r) => [r.text(), r.classes()])).toEqual([
      ['Azula · Inventory', []],
      ['MuleRing · StashMulesArchived in “Mules”', ['self']],
    ])
    expect(rows[1].getComponent(FolderBadge).attributes('title')).toBe('Archived in “Mules”')
    expect(rows[0].find('.badge').exists()).toBe(false)
  })

  it('opens the sheet of the owner on the chosen copy', async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'id-MuleRing', itemId: 'i2' })
  })

  it('lists the owners without a link to them when it is read-only', async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122), readOnly: true } })
    await flushPromises()
    expect(w.findAll('.owners li').map((o) => o.text())).toEqual([
      'Azula · Inventory',
      'MuleRing · StashMulesArchived in “Mules”',
    ])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it('tells the only copy, in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'unique').mockResolvedValue(info([owner('i1', 'Azula')]))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    expect(w.text()).toBe('Chargement…')
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe('Exemplaires')
    expect(count(w)).toEqual(['1', '1 exemplaire'])
    expect(w.get('.title + .faint').text()).toBe('Seul exemplaire possédé.')
  })

  it('shows the error of the loading and leaves the panel empty', async () => {
    vi.spyOn(api, 'unique').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.unique-panel').text()).toBe('')
  })

  it('loads again after a change of the saves', async () => {
    const unique = vi.spyOn(api, 'unique')
    unique.mockResolvedValueOnce(TWO).mockResolvedValueOnce(info([owner('i1', 'Azula')]))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(unique).toHaveBeenCalledTimes(2)
    expect(w.findAll('.owners li')).toHaveLength(1)
    expect(count(w)).toEqual(['1', '1 copy'])
  })

  it('writes 0 copy in the singular in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'unique').mockResolvedValue(info([]))
    const w = mount(UniquePanel, { props: { item: item(122), readOnly: true } })
    await flushPromises()
    expect(count(w)).toEqual(['0', '0 exemplaire'])
  })

  it('ignores the answer for a unique that is no longer shown', async () => {
    const first = deferred<UniqueInfo>()
    const second = deferred<UniqueInfo>()
    vi.spyOn(api, 'unique').mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise)
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await w.setProps({ item: item(7) })
    first.resolve(TWO)
    await flushPromises()
    expect(w.find('.title').exists()).toBe(false)
    second.resolve(info([owner('i9', 'Kara')], 'Nagelring'))
    await flushPromises()
    expect(w.findAll('.owners li').map((r) => r.text())).toEqual(['Kara · Inventory'])
  })

  it('empties when the item shown is no longer a unique', async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    await w.setProps({ item: item(null) })
    expect(w.find('.unique-panel').exists()).toBe(false)
  })
})
