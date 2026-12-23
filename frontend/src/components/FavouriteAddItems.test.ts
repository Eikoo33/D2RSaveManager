import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type Status } from '../api'
import { OTHER, page, RUNE, SHAKO, VIEW } from '../favourites.fixture'
import { store } from '../store'
import FavouriteAddItems from './FavouriteAddItems.vue'

enableAutoUnmount(afterEach)

/** the search of the items to add to the first list of `VIEW` */
const view = () => mount(FavouriteAddItems, { props: { list: VIEW.lists[0] } })
type Wrapper = ReturnType<typeof view>

/** types `q` in the search and lets the delay and the answer go by */
async function searched(w: Wrapper, q: string) {
  await w.get('.add-items input[type=search]').setValue(q)
  vi.advanceTimersByTime(220)
  await flushPromises()
}
const results = (w: Wrapper) => w.findAll('.add-items .result')

describe('FavouriteAddItems, adding from the search', () => {
  /** the item already in the Build list, by one of its copies */
  const HELD = SHAKO.copies[1]

  beforeEach(() => {
    store.status = { language: 'en', itemLanguage: 'en' } as Status
    vi.useFakeTimers()
    vi.spyOn(api, 'items').mockResolvedValue(page([OTHER, RUNE, HELD]))
  })
  afterEach(() => vi.useRealTimers())

  it('refuses only a compact item; an item already in the list shown is marked ✓, without being greyed', async () => {
    const w = view()
    await searched(w, 'x')
    expect(results(w).map((r) => [r.get('.item-name').text(), r.get('button.pick').attributes('title')])).toEqual([
      ['Arachnid Mesh', 'Add to a favourite list'],
      ['Ber Rune', 'Cannot be a favourite'],
      ['Harlequin Crest', 'Already in the list'],
    ])
    const disabled = results(w).map((r) => r.get('button.pick').attributes('disabled') !== undefined)
    expect(disabled).toEqual([false, true, false])
    expect(results(w).map((r) => r.find('.mark').exists())).toEqual([false, false, true])
    expect(results(w)[2].get('.mark').text()).toBe('✓ Already in the list')
  })

  it('adds a result to the list shown directly on a click, without a menu', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const w = view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('Build', OTHER.id)
    expect(w.find('[role="menu"]').exists()).toBe(false)
  })

  it('says "Déjà dans la liste" in the mark, in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = view()
    await searched(w, 'x')
    expect(results(w)[2].get('.mark').text()).toBe('✓ Déjà dans la liste')
  })

  it('signals the result hovered, then that it is left; each row carries the id of its copy', async () => {
    const w = view()
    await searched(w, 'x')
    const before = w.emitted('hover')!.length
    const row = results(w)[2]
    expect(row.attributes('data-item-id')).toBe(HELD.id)
    await row.trigger('mouseenter')
    await row.trigger('mouseleave')
    expect(w.emitted('hover')!.slice(before)).toEqual([[HELD], [null]])
  })
})
