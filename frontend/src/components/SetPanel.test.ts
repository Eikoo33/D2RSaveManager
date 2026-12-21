import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type SetInfo, type SetMember, type SetOwner, type Status } from '../api'
import { store } from '../store'
import FolderBadge from './FolderBadge.vue'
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

/** promesse à résoudre plus tard, pour observer le chargement */
function deferred<T>() {
  let resolve!: (v: T) => void
  const promise = new Promise<T>((r) => (resolve = r))
  return { promise, resolve }
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
})

describe("objets d'un set", () => {
  it("n'affiche rien et ne demande rien hors objet de set", () => {
    const set = vi.spyOn(api, 'set')
    const w = mount(SetPanel, { props: { item: item(null) } })
    expect(w.find('.set-panel').exists()).toBe(false)
    expect(set).not.toHaveBeenCalled()
  })

  it('indique le chargement, puis liste les objets du set, leurs propriétaires et ce qui est possédé', async () => {
    const pending = deferred<SetInfo>()
    const set = vi.spyOn(api, 'set').mockReturnValue(pending.promise)
    const w = mount(SetPanel, { props: { item: item('3', 12), itemId: 'i2' } })
    expect(set).toHaveBeenCalledWith('3')
    expect(w.get('.set-panel').text()).toBe('Loading…')
    pending.resolve(SIGHT)
    await flushPromises()
    expect(w.get('.title .q-set').text()).toBe("Cathan's Traps")
    expect(w.get('.title .faint').text()).toBe('2 of 3 owned')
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
      ['MuleSet · Tab 2Mules', ['self']],
    ])
    expect(owners[1].getComponent(FolderBadge).text()).toBe('Mules')
    expect(owners[0].find('.badge').exists()).toBe(false)
    expect(members[1].find('.owners').exists()).toBe(false)
    expect(members[1].get('.none').text()).toBe('Not owned')
  })

  it('le dit en français', async () => {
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
  ])('accorde « possédé » au singulier en français pour %i objet du set', async (n, said) => {
    store.status = { language: 'fr' } as Status
    // les deux derniers objets du set : un seul possédé, ou aucun
    const members = SIGHT.members.slice(1).map((m) => (n ? m : { ...m, owners: [] }))
    vi.spyOn(api, 'set').mockResolvedValue({ ...SIGHT, members })
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    expect(w.get('.title .faint').text()).toBe(said)
  })

  it("ouvre la fiche du propriétaire sur l'objet choisi", async () => {
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: 'id-MuleSet', itemId: 'i2' })
  })

  it('en lecture seule, liste les objets du set et leurs propriétaires sans lien vers eux', async () => {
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
      'MuleSet · Tab 2Mules',
      'Kara · Equipped',
    ])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it("affiche l'erreur du chargement et laisse le panneau vide", async () => {
    vi.spyOn(api, 'set').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.set-panel').text()).toBe('')
  })

  it("ne redemande pas un set déjà chargé tant que les sauvegardes n'ont pas changé", async () => {
    const set = vi.spyOn(api, 'set').mockImplementation(async (key) => (key === '3' ? SIGHT : OTHER))
    const w = mount(SetPanel, { props: { item: item('3', 10) } })
    await flushPromises()
    await w.setProps({ item: item('4') })
    await flushPromises()
    expect(w.get('.title .q-set').text()).toBe("Sigon's Complete Steel")
    await w.setProps({ item: item('3', 11) })
    expect(w.get('.title .q-set').text()).toBe("Cathan's Traps")
    expect(w.findAll('.member.current').map((m) => m.get('.m-name').text())).toEqual(["Cathan's Seal"])
    expect(set.mock.calls).toEqual([['3'], ['4']])
  })

  it("garde l'ancien affichage pendant qu'il recharge le set après une modification des sauvegardes", async () => {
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

  it("ignore la réponse d'un set qui n'est plus affiché, et la garde pour plus tard", async () => {
    const first = deferred<SetInfo>()
    const set = vi.spyOn(api, 'set').mockReturnValueOnce(first.promise).mockResolvedValueOnce(OTHER)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await w.setProps({ item: item('4') })
    await flushPromises()
    first.resolve(SIGHT)
    await flushPromises()
    expect(w.get('.title .q-set').text()).toBe("Sigon's Complete Steel")
    await w.setProps({ item: item('3') })
    expect(w.get('.title .q-set').text()).toBe("Cathan's Traps")
    expect(set).toHaveBeenCalledTimes(2)
  })

  it("se vide quand l'objet affiché n'est plus d'un set", async () => {
    vi.spyOn(api, 'set').mockResolvedValue(SIGHT)
    const w = mount(SetPanel, { props: { item: item('3') } })
    await flushPromises()
    await w.setProps({ item: item(null) })
    expect(w.find('.set-panel').exists()).toBe(false)
    await w.setProps({ item: item('') })
    expect(w.find('.set-panel').exists()).toBe(false)
  })
})
