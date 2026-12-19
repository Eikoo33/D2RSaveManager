import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError, api, type DescribedItem, type GameMode, type ItemPage, type ItemRecord, type Status } from '../api'
import { store } from '../store'
import ItemSearchPicker from './ItemSearchPicker.vue'

const page = (over: Partial<ItemPage> = {}): ItemPage => ({
  total: 0,
  entryTotal: 0,
  page: 0,
  size: 20,
  entries: [],
  categories: [],
  qualities: [],
  owners: [],
  ...over,
})

const rec = (id: string, over: Partial<ItemRecord> = {}, item: Partial<DescribedItem> = {}): ItemRecord =>
  ({
    id,
    item: {
      name: 'Harlequin Crest',
      baseName: 'Shako',
      code: 'uap',
      category: 'helm',
      quality: 'unique',
      runeword: false,
      ...item,
    } as DescribedItem,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    location: 'inventory',
    x: 0,
    compact: false,
    ...over,
  }) as ItemRecord

/** monte le composant, tape `q` et laisse passer la temporisation et la réponse */
async function typed(q: string, props: Record<string, unknown> = {}) {
  const w = mount(ItemSearchPicker, { props })
  await w.get('input[type=search]').setValue(q)
  vi.advanceTimersByTime(220)
  await flushPromises()
  return w
}

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

beforeEach(() => {
  // mode affiché qui a des sauvegardes (le cas d'un mode vide est testé à part)
  store.status = { language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  vi.useFakeTimers()
})

afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('recherche d’objets à ajouter à une liste', () => {
  it('cherche avec le moteur de l’onglet Objets, première page de 20, après 220 ms sans frappe', async () => {
    const items = vi.spyOn(api, 'items').mockResolvedValue(page())
    const w = mount(ItemSearchPicker)
    await w.get('input[type=search]').setValue('sh')
    vi.advanceTimersByTime(100)
    await w.get('input[type=search]').setValue('shako')
    vi.advanceTimersByTime(219)
    expect(items).not.toHaveBeenCalled()
    vi.advanceTimersByTime(1)
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(1)
    expect(items).toHaveBeenCalledWith({ q: 'shako', page: 0, size: 20 })
  })

  it('ne cherche rien tant que le champ est vide (ou blanc), et efface alors les résultats', async () => {
    const items = vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'a', items: [rec('a1')] }] }))
    const w = await typed('shako')
    expect(w.findAll('li.result')).toHaveLength(1)
    await w.get('input[type=search]').setValue('   ')
    vi.advanceTimersByTime(220)
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(1)
    expect(w.findAll('li.result')).toHaveLength(0)
    expect(w.text()).not.toContain('No item matches the search.')
  })

  it("a le texte d'aide de l'onglet Objets, ou celui donné par le parent", () => {
    const input = mount(ItemSearchPicker).get('input[type=search]')
    expect(input.attributes('placeholder')).toBe('Search an item, a property…')
    expect(input.attributes('aria-label')).toBe('Search')
    const other = mount(ItemSearchPicker, { props: { placeholder: 'Add an item…' } }).get('input[type=search]')
    expect(other.attributes('placeholder')).toBe('Add an item…')
  })

  it('montre chaque exemplaire sur sa ligne : icône, nom en couleur de qualité, porteur, lieu', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({
        entries: [
          { key: 'unique:1', items: [rec('a1'), rec('a2', { ownerName: 'MuleA', location: 'stash' })] },
          { key: 'runeword:Spirit', items: [rec('b1', {}, { name: 'Spirit', quality: 'normal', runeword: true })] },
        ],
      }),
    )
    const w = await typed('shako')
    const rows = w.findAll('li.result')
    expect(rows).toHaveLength(3)
    expect(rows[0].find('.type-icon').exists()).toBe(true)
    expect(rows[0].get('.item-name').text()).toBe('Harlequin Crest')
    expect(rows[0].get('.item-name').classes()).toContain('q-unique')
    expect(rows[0].text()).toContain('Azula')
    expect(rows[0].text()).toContain('Inventory')
    expect(rows[1].text()).toContain('MuleA')
    expect(rows[1].text()).toContain('Personal stash')
    expect(rows[2].get('.item-name').classes()).toContain('q-runeword')
  })

  it('nomme le dossier d’archive d’un exemplaire archivé, comme les objets d’une liste', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({
        entries: [
          {
            key: 'unique:1',
            items: [
              rec('a1', { ownerName: 'Lydia' }),
              rec('a2', { ownerName: 'Lydia', folder: 'Archive', archived: true }),
            ],
          },
        ],
      }),
    )
    const w = await typed('shako')
    const places = w.findAll('li.result .place').map((p) => p.text())
    expect(places).toEqual(['Lydia · Inventory', 'Lydia (Archive) · Inventory'])
  })

  it('la ligne est le bouton : un clic émet pick avec son exemplaire', async () => {
    const second = rec('a2', { ownerName: 'MuleA' })
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'unique:1', items: [rec('a1'), second] }] }))
    const w = await typed('shako')
    const pick = w.findAll('li.result')[1].get('button.pick')
    expect(pick.attributes('type')).toBe('button')
    expect(pick.text()).toContain('Harlequin Crest')
    expect(pick.text()).toContain('MuleA')
    expect(pick.attributes('title')).toBe('Add to a favourite list')
    expect(pick.attributes('aria-haspopup')).toBeUndefined()
    expect(pick.attributes('aria-disabled')).toBeUndefined()
    expect(pick.find('.mark').exists()).toBe(false)
    await pick.trigger('click')
    expect(w.emitted('pick')).toEqual([[second]])
  })

  it('une ligne marquée par le parent porte ✓ et sa raison, sans être grisée, et son clic n’émet rien', async () => {
    const a1 = rec('a1')
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [a1, rec('a2')] }] }))
    const marked = (r: ItemRecord) => (r.id === 'a1' ? 'Already there' : null)
    const w = await typed('shako', { marked })
    const [held, free] = w.findAll('button.pick')
    expect(held.attributes('disabled')).toBeUndefined()
    expect(held.attributes('aria-disabled')).toBe('true')
    expect(held.attributes('title')).toBe('Already there')
    expect(held.get('.mark').text()).toBe('✓ Already there')
    expect(free.find('.mark').exists()).toBe(false)
    expect(free.attributes('title')).toBe('Add to a favourite list')
    await held.trigger('click')
    expect(w.emitted('pick')).toBeUndefined()
    await free.trigger('click')
    expect(w.emitted('pick')).toHaveLength(1)
    expect(w.emitted('pick')![0]).not.toContain(a1)
  })

  it('émet hover avec l’exemplaire survolé ou pris par le clavier, puis null quand il est quitté', async () => {
    const first = rec('a1')
    const compact = rec('r1', { compact: true }, { name: 'Ber Rune' })
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [first, compact] }] }))
    const w = await typed('shako')
    const [a1, r1] = w.findAll('li.result')
    await a1.trigger('mouseenter')
    await a1.trigger('mouseleave')
    await r1.trigger('mouseenter')
    await a1.trigger('focusin')
    await a1.trigger('focusout')
    expect(w.emitted('hover')).toEqual([[null], [first], [null], [compact], [first], [null]])
  })

  it('émet hover null à chaque nouvelle recherche (la ligne survolée a pu disparaître)', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [rec('a1')] }] }))
    const w = await typed('shako')
    expect(w.emitted('hover')).toEqual([[null]])
  })

  it('par défaut, un objet compact ne peut pas être ajouté : sa ligne désactivée, avec la raison', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ entries: [{ key: 'item:r', items: [rec('r1', { compact: true }, { name: 'Ber Rune' })] }] }),
    )
    const pick = (await typed('ber')).get('button.pick')
    expect(pick.attributes('disabled')).toBeDefined()
    expect(pick.attributes('title')).toBe('Cannot be a favourite')
  })

  it('le parent donne ses raisons de refus, qui remplacent celle par défaut', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ entries: [{ key: 'x', items: [rec('a1'), rec('a2'), rec('r1', { compact: true })] }] }),
    )
    const exclude = (r: ItemRecord) => (r.id === 'a1' ? 'Hidden' : null)
    const w = await typed('shako', { exclude })
    const [a1, a2, r1] = w.findAll('button.pick')
    expect(a1.attributes('disabled')).toBeDefined()
    expect(a1.attributes('title')).toBe('Hidden')
    expect(a2.attributes('disabled')).toBeUndefined()
    expect(r1.attributes('disabled')).toBeUndefined()
    expect(r1.attributes('title')).toBe('Add to a favourite list')
  })

  it('dit quand aucun objet ne correspond', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(page())
    const w = await typed('zzz')
    expect(w.get('.empty').text()).toBe('No item matches the search.')
  })

  it('mode affiché sans aucune sauvegarde : le dit en nommant le mode', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [ROTW] }
    vi.spyOn(api, 'items').mockResolvedValue(page())
    const w = await typed('zzz')
    expect(w.get('.empty').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it("montre l'erreur de la recherche en texte d'erreur, et l'efface à la recherche suivante", async () => {
    const items = vi.spyOn(api, 'items').mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Invalid search'))
    const w = await typed('"')
    expect(w.get('.error-text').text()).toBe('Invalid search')
    expect(w.find('.empty').exists()).toBe(false)
    items.mockResolvedValue(page({ entries: [{ key: 'a', items: [rec('a1')] }] }))
    await w.get('input[type=search]').setValue('shako')
    vi.advanceTimersByTime(220)
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.findAll('li.result')).toHaveLength(1)
  })

  it('ignore la réponse d’une recherche dépassée par une plus récente', async () => {
    let first!: (p: ItemPage) => void
    let firstFail!: (e: Error) => void
    const items = vi
      .spyOn(api, 'items')
      .mockReturnValueOnce(new Promise((ok) => (first = ok)))
      .mockReturnValueOnce(new Promise((_, ko) => (firstFail = ko)))
      .mockResolvedValueOnce(page({ entries: [{ key: 'b', items: [rec('b1', {}, { name: 'Shako' })] }] }))
    const w = mount(ItemSearchPicker)
    for (const q of ['sha', 'shak', 'shako']) {
      await w.get('input[type=search]').setValue(q)
      vi.advanceTimersByTime(220)
    }
    await flushPromises()
    first(page({ entries: [{ key: 'a', items: [rec('a1')] }] }))
    firstFail(new Error('late failure'))
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(3)
    expect(w.findAll('li.result')).toHaveLength(1)
    expect(w.get('.item-name').text()).toBe('Shako')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('en français', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ entries: [{ key: 'x', items: [rec('a1'), rec('r1', { compact: true })] }] }),
    )
    const w = await typed('shako')
    expect(w.get('input[type=search]').attributes('placeholder')).toBe('Rechercher un objet, une propriété…')
    const [a1, r1] = w.findAll('button.pick')
    expect(a1.attributes('title')).toBe('Ajouter à une liste de favoris')
    expect(r1.attributes('title')).toBe('Ne peut pas être un favori')
    vi.spyOn(api, 'items').mockResolvedValue(page())
    await w.get('input[type=search]').setValue('zzz')
    vi.advanceTimersByTime(220)
    await flushPromises()
    expect(w.get('.empty').text()).toBe('Aucun objet ne correspond à la recherche.')
  })
})
