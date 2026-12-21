import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type SetOwner, type Status, type UniqueInfo } from '../api'
import { store } from '../store'
import FolderBadge from './FolderBadge.vue'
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

describe("exemplaires d'un unique", () => {
  it("n'affiche rien et ne demande rien pour un objet qui n'est pas unique", () => {
    const unique = vi.spyOn(api, 'unique')
    const w = mount(UniquePanel, { props: { item: item(null) } })
    expect(w.find('.unique-panel').exists()).toBe(false)
    expect(unique).not.toHaveBeenCalled()
  })

  it("indique le chargement, puis liste les exemplaires et leurs propriétaires, l'objet affiché marqué", async () => {
    const pending = deferred<UniqueInfo>()
    const unique = vi.spyOn(api, 'unique').mockReturnValue(pending.promise)
    const w = mount(UniquePanel, { props: { item: item(122), itemId: 'i2' } })
    expect(unique).toHaveBeenCalledWith(122)
    expect(w.get('.unique-panel').text()).toBe('Loading…')
    pending.resolve(TWO)
    await flushPromises()
    expect(w.get('.name').text()).toBe('The Stone of Jordan')
    expect(w.get('.title > .faint').text()).toBe('2 copies')
    expect(w.get('.name > .type-icon').classes()).toEqual(['type-icon', 'q-unique', 'small'])
    expect(w.get('.name > .type-icon + .q-unique').text()).toBe('The Stone of Jordan')
    expect(w.get('.owners').attributes('style')).toBe('border-left-color: var(--q-unique);')
    expect(w.text()).not.toContain('only copy')
    const rows = w.findAll('.owners li')
    expect(rows.map((r) => [r.text(), r.classes()])).toEqual([
      ['Azula · Inventory', []],
      ['MuleRing · StashMules', ['self']],
    ])
    expect(rows[1].getComponent(FolderBadge).text()).toBe('Mules')
    expect(rows[0].find('.badge').exists()).toBe(false)
  })

  it("ouvre la fiche du propriétaire sur l'exemplaire choisi", async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'id-MuleRing', itemId: 'i2' })
  })

  it('en lecture seule, liste les propriétaires sans lien vers eux', async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122), readOnly: true } })
    await flushPromises()
    expect(w.findAll('.owners li').map((o) => o.text())).toEqual(['Azula · Inventory', 'MuleRing · StashMules'])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it("signale l'exemplaire unique, en français", async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'unique').mockResolvedValue(info([owner('i1', 'Azula')]))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    expect(w.text()).toBe('Chargement…')
    await flushPromises()
    expect(w.get('.title > .faint').text()).toBe('1 exemplaire')
    expect(w.get('.title + .faint').text()).toBe('Seul exemplaire possédé.')
  })

  it("affiche l'erreur du chargement et laisse le panneau vide", async () => {
    vi.spyOn(api, 'unique').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.unique-panel').text()).toBe('')
  })

  it('recharge après une modification des sauvegardes', async () => {
    const unique = vi.spyOn(api, 'unique')
    unique.mockResolvedValueOnce(TWO).mockResolvedValueOnce(info([owner('i1', 'Azula')]))
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(unique).toHaveBeenCalledTimes(2)
    expect(w.findAll('.owners li')).toHaveLength(1)
    expect(w.get('.title > .faint').text()).toBe('1 copy')
  })

  it('met 0 exemplaire au singulier en français', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'unique').mockResolvedValue(info([]))
    const w = mount(UniquePanel, { props: { item: item(122), readOnly: true } })
    await flushPromises()
    expect(w.get('.title > .faint').text()).toBe('0 exemplaire')
  })

  it("ignore la réponse d'un unique qui n'est plus affiché", async () => {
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
    expect(w.get('.name').text()).toBe('Nagelring')
  })

  it("se vide quand l'objet affiché n'est plus un unique", async () => {
    vi.spyOn(api, 'unique').mockResolvedValue(TWO)
    const w = mount(UniquePanel, { props: { item: item(122) } })
    await flushPromises()
    await w.setProps({ item: item(null) })
    expect(w.find('.unique-panel').exists()).toBe(false)
  })
})
