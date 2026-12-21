import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type RunewordInfo, type SetOwner, type Status } from '../api'
import { store } from '../store'
import FolderBadge from './FolderBadge.vue'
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

describe("exemplaires d'un mot runique", () => {
  it("n'affiche rien et ne demande rien pour un objet sans mot runique", () => {
    const runeword = vi.spyOn(api, 'runeword')
    const w = mount(RunewordPanel, { props: { item: item(false) } })
    expect(w.find('.runeword-panel').exists()).toBe(false)
    expect(runeword).not.toHaveBeenCalled()
  })

  it("indique le chargement, puis liste les exemplaires de la même famille de base, l'objet affiché marqué", async () => {
    const pending = deferred<RunewordInfo>()
    const runeword = vi.spyOn(api, 'runeword').mockReturnValue(pending.promise)
    const w = mount(RunewordPanel, { props: { item: item(true), itemId: 'i2' } })
    expect(runeword).toHaveBeenCalledWith('Spirit', 'shield')
    expect(w.get('.runeword-panel').text()).toBe('Loading…')
    pending.resolve(TWO)
    await flushPromises()
    expect(w.get('.name').text()).toBe('Spirit')
    expect(w.get('.title > .faint').text()).toBe('Shield · 2 copies')
    expect(w.get('.name > .type-icon').classes()).toEqual(['type-icon', 'q-runeword', 'small'])
    expect(w.get('.name > .type-icon + .q-runeword').text()).toBe('Spirit')
    expect(w.get('.owners').attributes('style')).toBe('border-left-color: var(--q-runeword);')
    expect(w.text()).not.toContain('only copy')
    const rows = w.findAll('.owners li')
    expect(rows.map((r) => [r.text(), r.classes()])).toEqual([
      ['Azula · Inventory', []],
      ['MuleRw · StashMules', ['self']],
    ])
    expect(rows[1].getComponent(FolderBadge).text()).toBe('Mules')
    expect(rows[0].find('.badge').exists()).toBe(false)
  })

  it("ouvre la fiche du propriétaire sur l'exemplaire choisi", async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    await w.findAll('.owner-link')[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'id-MuleRw', itemId: 'i2' })
  })

  it('en lecture seule, liste les propriétaires sans lien vers eux', async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true), readOnly: true } })
    await flushPromises()
    expect(w.findAll('.owners li').map((o) => o.text())).toEqual(['Azula · Inventory', 'MuleRw · StashMules'])
    expect(w.find('.owner-link').exists()).toBe(false)
    await w.findAll('.owner')[1].trigger('click')
    expect(store.navigate).toBeNull()
  })

  it("signale l'exemplaire unique, en français", async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'runeword').mockResolvedValue(info([owner('i1', 'Azula')], 'Esprit', 'Bouclier'))
    const w = mount(RunewordPanel, { props: { item: item(true, 'Esprit') } })
    expect(w.text()).toBe('Chargement…')
    await flushPromises()
    expect(w.get('.title > .faint').text()).toBe('Bouclier · 1 exemplaire')
    expect(w.get('.title + .faint').text()).toBe('Seul exemplaire possédé.')
  })

  it("affiche l'erreur du chargement et laisse le panneau vide", async () => {
    vi.spyOn(api, 'runeword').mockRejectedValue(new Error('Backend injoignable'))
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(w.get('.runeword-panel').text()).toBe('')
  })

  it('recharge après une modification des sauvegardes', async () => {
    const runeword = vi.spyOn(api, 'runeword')
    runeword.mockResolvedValueOnce(TWO).mockResolvedValueOnce(info([owner('i1', 'Azula')]))
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(runeword).toHaveBeenCalledTimes(2)
    expect(w.findAll('.owners li')).toHaveLength(1)
    expect(w.get('.title > .faint').text()).toBe('Shield · 1 copy')
  })

  it('met 0 exemplaire au singulier en français', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'runeword').mockResolvedValue(info([], 'Esprit', 'Bouclier'))
    const w = mount(RunewordPanel, { props: { item: item(true, 'Esprit'), readOnly: true } })
    await flushPromises()
    expect(w.get('.title > .faint').text()).toBe('Bouclier · 0 exemplaire')
  })

  it("ignore la réponse d'un mot runique qui n'est plus affiché, qu'il change de nom ou de famille", async () => {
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
    expect(w.get('.name').text()).toBe('Insight')
  })

  it("se vide quand l'objet affiché n'a plus de mot runique", async () => {
    vi.spyOn(api, 'runeword').mockResolvedValue(TWO)
    const w = mount(RunewordPanel, { props: { item: item(true) } })
    await flushPromises()
    await w.setProps({ item: item(false) })
    expect(w.find('.runeword-panel').exists()).toBe(false)
  })
})
