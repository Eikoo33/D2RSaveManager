/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type SetInfo, type SetMember, type SetOwner, type Status } from '../../../api'
import { store } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import SetPanel from './SetPanel.vue'

const item = (setKey: string | null, setItemId: number | null = null) =>
  ({ code: 'lrg', category: 'shie', quality: 'set', setKey, setItemId }) as DescribedItem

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

const member = (id: number, name: string, owners: SetOwner[]): SetMember => ({
  id,
  name,
  baseName: `Base ${id}`,
  code: 'zzz',
  category: 'ring',
  categoryLabel: 'Ring',
  owners,
})

const SIGHT: SetInfo = {
  key: '3',
  name: "Cathan's Traps",
  members: [
    member(10, "Cathan's Sigil", [
      owner('i1', 'Azula'),
      owner('i2', 'MuleSet', { ownerType: 'stash', archived: true, folder: 'Mules', locationLabel: 'Tab 2' }),
    ]),
    member(11, "Cathan's Seal", []),
    member(12, "Cathan's Visage", [owner('i3', 'Kara', { locationLabel: 'Equipped' })]),
  ],
}

const OTHER: SetInfo = { key: '4', name: "Sigon's Complete Steel", members: [member(20, "Sigon's Gage", [])] }

/** promise resolved later, to watch the loading */
function deferred<T>() {
  let resolve!: (v: T) => void
  let reject!: (e: Error) => void
  const promise = new Promise<T>((r, f) => ([resolve, reject] = [r, f]))
  return { promise, resolve, reject }
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
})

describe('items of a set', () => {
  it('marks the owners that are mules, but not a shared stash of the same name', async () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    vi.spyOn(api, 'set').mockResolvedValue({
      ...SIGHT,
      members: [
        member(10, "Cathan's Sigil", [
          owner('i1', 'MuleSet'),
          owner('i2', 'Azula'),
          owner('i3', 'MuleStash', { ownerType: 'stash' }),
        ]),
      ],
    })
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    expect(w.findAll('.owners li').map((li) => li.findAll('.badge.mule').map((b) => b.text()))).toEqual([
      ['Mule'],
      [],
      [],
    ])
  })

  it('shows nothing and asks for nothing for an item outside a set', () => {
    const set = vi.spyOn(api, 'set')
    const w = mount(SetPanel, { props: { item: item(null) } })
    expect(w.find('.set-panel').exists()).toBe(false)
    expect(set).not.toHaveBeenCalled()
  })

  it('tells the loading, then lists the items of the set, their owners and what is owned', async () => {
    const pending = deferred<SetInfo>()
    const set = vi.spyOn(api, 'set').mockReturnValue(pending.promise)
    const w = mount(SetPanel, { props: { item: item('3', 12), itemId: 'i2' } })
    expect(set).toHaveBeenCalledWith('3')
    expect(w.get('.set-panel').text()).toBe('Loading…')
    pending.resolve(SIGHT)
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe("Cathan's Traps")
    expect(w.get('.title .faint').text()).toBe('2 of 3 owned')
    // a title like the others, not the colour of a set
    expect(w.find('.title .q-set').exists()).toBe(false)
    const members = w.findAll('.member')
    const shown = members.map((m) => [m.get('.m-name').text(), m.get('.m-head .faint').text(), m.classes('current')])
    expect(shown).toEqual([
      ["Cathan's Sigil", 'Base 10', false],
      ["Cathan's Seal", 'Base 11', false],
      ["Cathan's Visage", 'Base 12', true],
    ])
    expect(members[0].get('.type-icon').classes()).toEqual(['type-icon', 'q-set', 'small'])
    expect(members[0].get('.type-icon').attributes('title')).toBe('Ring')
    const owners = members[0].findAll('.owners li')
    expect(owners.map((o) => [o.text(), o.classes()])).toEqual([
      ['Azula · Inventory', []],
      ['MuleSet · Tab 2MulesArchived in “Mules”', ['self']],
    ])
    expect(owners[1].getComponent(FolderBadge).attributes('title')).toBe('Archived in “Mules”')
    expect(owners[0].find('.badge').exists()).toBe(false)
    expect(members[1].find('.owners').exists()).toBe(false)
    expect(members[1].get('.none').text()).toBe('Not owned')
  })

  it('says it in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3') } })
    expect(w.text()).toBe('Chargement…')
    await flushPromises()
    expect(w.get('.title .faint').text()).toBe('2 sur 3 possédés')
    expect(w.get('.none').text()).toBe('Non possédé')
  })

  it.each([
    [1, '1 sur 2 possédé'],
    [0, '0 sur 2 possédé'],
  ])('agrees "possédé" in the singular in French for %i item of the set', async (n, said) => {
    store.status = { language: 'fr' } as Status
    // the last two items of the set: only one owned, or none
    const members = SIGHT.members.slice(1).map((m) => (n ? m : { ...m, owners: [] }))
    vi.spyOn(api, 'set').mockResolvedValue({ ...SIGHT, members })
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    expect(w.get('.title .faint').text()).toBe(said)
  })

  it('opens the sheet of the owner on the chosen item', async () => {
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: 'id-MuleSet', itemId: 'i2' })
  })

  it('lists the items of the set and their owners without a link to them when it is read-only', async () => {
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3', 12), readOnly: true } })
    await flushPromises()
    expect(w.findAll('.member .m-name').map((m) => m.text())).toEqual([
      "Cathan's Sigil",
      "Cathan's Seal",
      "Cathan's Visage",
    ])
    expect(w.findAll('.owners li').map((o) => o.text())).toEqual([
      'Azula · Inventory',
      'MuleSet · Tab 2MulesArchived in “Mules”',
      'Kara · Equipped',
    ])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it('shows the error of the loading and leaves the panel empty', async () => {
    vi.spyOn(api, 'set').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.set-panel').text()).toBe('')
  })

  it('does not ask again for a set already loaded as long as the saves have not changed', async () => {
    const set = vi.spyOn(api, 'set').mockImplementation(async (key) => (key === '3' ? SIGHT : OTHER))
    const w = mount(SetPanel, { props: { item: item('3', 10) } })
    await flushPromises()
    await w.setProps({ item: item('4') })
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe("Sigon's Complete Steel")
    await w.setProps({ item: item('3', 11) })
    expect(w.get('.title > :first-child').text()).toBe("Cathan's Traps")
    expect(w.findAll('.member.current').map((m) => m.get('.m-name').text())).toEqual(["Cathan's Seal"])
    expect(set.mock.calls).toEqual([['3'], ['4']])
  })

  it('keeps the former display while it loads the set again after a change of the saves', async () => {
    const reload = deferred<SetInfo>()
    const set = vi.spyOn(api, 'set').mockResolvedValueOnce(SIGHT).mockReturnValueOnce(reload.promise)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(set).toHaveBeenCalledTimes(2)
    expect(w.get('.title .faint').text()).toBe('2 of 3 owned')
    reload.resolve({ ...SIGHT, members: SIGHT.members.slice(1) })
    await flushPromises()
    expect(w.get('.title .faint').text()).toBe('1 of 2 owned')
  })

  it('ignores the answer for a set no longer shown, and keeps it for later', async () => {
    const first = deferred<SetInfo>()
    const set = vi.spyOn(api, 'set').mockReturnValueOnce(first.promise).mockResolvedValueOnce(OTHER)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await w.setProps({ item: item('4') })
    await flushPromises()
    first.resolve(SIGHT)
    await flushPromises()
    expect(w.get('.title > :first-child').text()).toBe("Sigon's Complete Steel")
    await w.setProps({ item: item('3') })
    expect(w.get('.title > :first-child').text()).toBe("Cathan's Traps")
    expect(set).toHaveBeenCalledTimes(2)
  })

  describe('another set', () => {
    /** the pieces of the set 3 are shown, then an item of the set 4, whose answer is awaited */
    async function otherSet() {
      const answer = deferred<SetInfo>()
      vi.spyOn(api, 'set').mockResolvedValueOnce(SIGHT).mockReturnValueOnce(answer.promise)
      const w = mount(SetPanel, { props: { item: item('3') } })
      await flushPromises()
      await w.setProps({ item: item('4') })
      return { w, answer }
    }

    it('says "Loading…" in place of the pieces of the former set', async () => {
      const { w } = await otherSet()
      expect(w.get('.set-panel').text()).toBe('Loading…')
    })

    it('shows no piece when it cannot be read, and those of the former set again with its item', async () => {
      const { w, answer } = await otherSet()
      answer.reject(new Error('unreadable'))
      await flushPromises()
      expect(w.get('.set-panel').text()).toBe('')
      await w.setProps({ item: item('3') })
      expect(w.get('.title > :first-child').text()).toBe("Cathan's Traps")
      expect(api.set).toHaveBeenCalledTimes(2)
    })
  })

  describe('crossed answers', () => {
    /** set 3 read twice: the item is shown, then the saves change before the first answer */
    async function twoReads() {
      const [older, newer] = [deferred<SetInfo>(), deferred<SetInfo>()]
      const set = vi.spyOn(api, 'set').mockReturnValueOnce(older.promise).mockReturnValueOnce(newer.promise)
      const w = mount(SetPanel, { props: { item: item('3') } })
      store.revision++
      await flushPromises()
      expect(set).toHaveBeenCalledTimes(2)
      return { w, set, older, newer }
    }
    const NEWER = { ...SIGHT, members: SIGHT.members.slice(1) }
    const owned = (w: Awaited<ReturnType<typeof twoReads>>['w']) => w.get('.title .faint').text()

    it('shows and keeps the answer of the last request, when an older one of the same set comes after', async () => {
      const { w, set, older, newer } = await twoReads()
      newer.resolve(NEWER)
      await flushPromises()
      older.resolve(SIGHT)
      await flushPromises()
      expect(owned(w)).toBe('1 of 2 owned')
      set.mockResolvedValueOnce(OTHER)
      await w.setProps({ item: item('4') })
      await flushPromises()
      await w.setProps({ item: item('3') })
      expect(owned(w)).toBe('1 of 2 owned')
      expect(set).toHaveBeenCalledTimes(3)
    })

    it('says "Loading…" until the answer of the last request, an older one of the same set coming first', async () => {
      const { w, older, newer } = await twoReads()
      older.resolve(SIGHT)
      await flushPromises()
      expect(w.get('.set-panel').text()).toBe('Loading…')
      newer.resolve(NEWER)
      await flushPromises()
      expect(owned(w)).toBe('1 of 2 owned')
    })

    it('says nothing of the failure of an older request of the same set', async () => {
      const { w, older } = await twoReads()
      older.reject(new Error('older'))
      await flushPromises()
      expect(store.toasts).toEqual([])
      expect(w.get('.set-panel').text()).toBe('Loading…')
    })

    it('says "Loading…" for the set shown when the answer for another one comes first', async () => {
      const [former, shown] = [deferred<SetInfo>(), deferred<SetInfo>()]
      vi.spyOn(api, 'set').mockReturnValueOnce(former.promise).mockReturnValueOnce(shown.promise)
      const w = mount(SetPanel, { props: { item: item('3') } })
      await w.setProps({ item: item('4') })
      former.resolve(SIGHT)
      await flushPromises()
      expect(w.get('.set-panel').text()).toBe('Loading…')
    })

    it('forgets the answer asked before a change of the saves for a set no longer shown', async () => {
      const former = deferred<SetInfo>()
      const set = vi.spyOn(api, 'set').mockReturnValueOnce(former.promise).mockResolvedValue(OTHER)
      const w = mount(SetPanel, { props: { item: item('3') } })
      await w.setProps({ item: item('4') })
      store.revision++
      await flushPromises()
      former.resolve(SIGHT)
      await flushPromises()
      set.mockResolvedValue(NEWER)
      await w.setProps({ item: item('3') })
      await flushPromises()
      expect(owned(w)).toBe('1 of 2 owned')
    })
  })

  it('empties when the item shown is no longer of a set', async () => {
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    await w.setProps({ item: item(null) })
    expect(w.find('.set-panel').exists()).toBe(false)
    await w.setProps({ item: item('') })
    expect(w.find('.set-panel').exists()).toBe(false)
  })
})
