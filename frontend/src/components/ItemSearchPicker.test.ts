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

/** mounts the component, types `q`, then lets the delay and the answer go by */
async function typed(q: string, props: Record<string, unknown> = {}) {
  const w = mount(ItemSearchPicker, { props })
  await w.get('input[type=search]').setValue(q)
  vi.advanceTimersByTime(220)
  await flushPromises()
  return w
}

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

beforeEach(() => {
  // mode shown that has saves (the case of an empty mode has its own test)
  store.status = { language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  vi.useFakeTimers()
})

afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('search of items to add to a list', () => {
  it('searches with the engine of the Items tab, first page of 20, after 220 ms without typing', async () => {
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

  it('searches nothing while the field is empty (or blank), and then clears the results', async () => {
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

  it('has the placeholder of the Items tab, or the one given by the parent', () => {
    const input = mount(ItemSearchPicker).get('input[type=search]')
    expect(input.attributes('placeholder')).toBe('Search an item, a property…')
    const other = mount(ItemSearchPicker, { props: { placeholder: 'Add an item…' } }).get('input[type=search]')
    expect(other.attributes('placeholder')).toBe('Add an item…')
  })

  it('writes the label of the field above it, and what to type as long as it is empty', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(page({ total: 1, entries: [{ key: 'a', items: [rec('a1')] }] }))
    const w = mount(ItemSearchPicker)
    expect(w.get('label:has(input[type=search]) .field-label').text()).toBe('Search')
    expect(w.get('.help').text()).toBe('Type a name or a property.')
    await w.get('input[type=search]').setValue('shako')
    expect(w.find('.help').exists()).toBe(false)
    vi.advanceTimersByTime(220)
    await flushPromises()
    // emptied, the field keeps its results until the search starts again
    await w.get('input[type=search]').setValue('')
    expect(w.find('.help').exists()).toBe(false)
    vi.advanceTimersByTime(220)
    await flushPromises()
    expect(w.find('.help').exists()).toBe(true)
    await w.setProps({ disabled: true })
    expect(w.find('.help').exists()).toBe(false)
  })

  it('counts the results found, even beyond the first page, once the search has answered', async () => {
    const items = vi.spyOn(api, 'items')
    const counted = async (total: number) => {
      items.mockResolvedValue(page({ total, entries: [{ key: 'a', items: [rec('a1')] }] }))
      return (await typed('shako')).get('.result-count').text()
    }
    expect(await counted(1)).toBe('1 result')
    expect(await counted(4)).toBe('4 results')
    expect(await counted(1234)).toBe('1,234 results')
    expect(mount(ItemSearchPicker).find('.result-count').exists()).toBe(false)
  })

  it('has a button "+ Add" beside the row, never inside it: a click emits pick with its copy, once', async () => {
    const second = rec('a2')
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [rec('a1'), second] }] }))
    const w = await typed('shako')
    const add = w.findAll('li.result')[1].get('button.pick + button.add')
    expect(add.attributes('type')).toBe('button')
    expect(add.text()).toBe('+ Add')
    expect(add.attributes('title')).toBe('Add to a favourite list')
    expect(add.classes()).not.toContain('ghost')
    // reached with the keyboard, like the row
    expect(add.attributes('tabindex')).toBeUndefined()
    await add.trigger('click')
    expect(w.emitted('pick')).toEqual([[second]])
    expect(w.find('button button').exists()).toBe(false)
  })

  it('offers no "+ Add" on a marked row, and a disabled one on a refused row', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ entries: [{ key: 'x', items: [rec('a1'), rec('r1', { compact: true })] }] }),
    )
    const w = await typed('shako', { marked: (r: ItemRecord) => (r.id === 'a1' ? 'Already there' : null) })
    const [marked, refused] = w.findAll('li.result')
    expect(marked.find('button.add').exists()).toBe(false)
    expect(refused.get('button.add').attributes('disabled')).toBeDefined()
    expect(refused.get('button.add').attributes('title')).toBe('Cannot be a favourite')
  })

  it('can be disabled by the parent, as long as there is nothing to add to', async () => {
    const w = mount(ItemSearchPicker)
    const disabled = () => w.get('input[type=search]').attributes('disabled') !== undefined
    expect(disabled()).toBe(false)
    await w.setProps({ disabled: true })
    expect(disabled()).toBe(true)
  })

  it('shows each copy on its row: icon, name in the colour of its quality, owner, place', async () => {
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

  it('names the archive folder of an archived copy, like the items of a list', async () => {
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

  it('makes the row a button: a click emits pick with its copy', async () => {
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

  it('gives a row marked by the parent ✓ and its reason, without greying it, and its click emits nothing', async () => {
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

  it('emits hover with the copy hovered or taken by the keyboard, then null when it is left', async () => {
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

  it('carries on each row the id of its copy, also on the row of a refused item', async () => {
    const compact = rec('r1', { compact: true }, { name: 'Ber Rune' })
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [rec('a1'), compact] }] }))
    const w = await typed('shako')
    expect(w.findAll('li.result').map((li) => li.attributes('data-item-id'))).toEqual(['a1', 'r1'])
  })

  it('emits hover null at each new search (the hovered row may be gone)', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(page({ entries: [{ key: 'x', items: [rec('a1')] }] }))
    const w = await typed('shako')
    expect(w.emitted('hover')).toEqual([[null]])
  })

  it('refuses a compact item by default: its row is disabled, with the reason', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ entries: [{ key: 'item:r', items: [rec('r1', { compact: true }, { name: 'Ber Rune' })] }] }),
    )
    const pick = (await typed('ber')).get('button.pick')
    expect(pick.attributes('disabled')).toBeDefined()
    expect(pick.attributes('title')).toBe('Cannot be a favourite')
  })

  it('takes the reasons of refusal of the parent, which replace the default one', async () => {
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

  it('says when no item matches', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(page())
    const w = await typed('zzz')
    expect(w.get('.empty').text()).toBe('No item matches the search.')
  })

  it('says that the mode shown has no save, and names the mode', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [ROTW] }
    vi.spyOn(api, 'items').mockResolvedValue(page())
    const w = await typed('zzz')
    expect(w.get('.empty').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it('shows the error of the search as an error text, and clears it at the next search', async () => {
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

  it('ignores the answer of a search overtaken by a more recent one', async () => {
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

  it('is translated into French', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.spyOn(api, 'items').mockResolvedValue(
      page({ total: 2, entries: [{ key: 'x', items: [rec('a1'), rec('r1', { compact: true })] }] }),
    )
    expect(mount(ItemSearchPicker).get('.help').text()).toBe('Saisissez un nom ou une propriété.')
    const w = await typed('shako')
    expect(w.get('.field-label').text()).toBe('Recherche')
    expect(w.get('.result-count').text()).toBe('2 résultats')
    expect(w.get('button.add').text()).toBe('+ Ajouter')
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
