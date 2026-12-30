/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type FavouriteItem,
  type FavouritesView,
  type ItemRecord,
  type Status,
} from '../../api'
import { favourites } from '../../favourites'
import { moveBuffer } from '../../moveBuffer'
import { store } from '../../store'
import OverlayCardActions from './OverlayCardActions.vue'

enableAutoUnmount(afterEach)

const crest = (over: Partial<ItemRecord> = {}) =>
  ({
    id: '1a2b3c4d',
    item: { name: 'Harlequin Crest' },
    ownerId: '/Eikar',
    location: 'equipped',
    compact: false,
    ...over,
  }) as ItemRecord

const buffered = { reference: '/Eikar.d2s|character|10-34|1|aa', itemId: '1a2b3c4d' } as BufferedItem
const bufferOf = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

/** list that holds the items of these ids */
const list = (name: string, ...ids: string[]) => ({
  name,
  entries: ids.map((id) => ({ id: `game-${id}`, copies: [{ id }] }) as FavouriteItem),
})
const view = (...lists: FavouritesView['lists']): FavouritesView => ({ lists })
const star = (w: VueWrapper) => w.get('button.favourite')
const lines = (w: VueWrapper) => w.findAll('.menu [role=menuitemcheckbox]')

async function show(item = crest()) {
  const w = mount(OverlayCardActions, { props: { item }, attachTo: document.body })
  await flushPromises()
  return w
}
const bufferButton = (w: VueWrapper) => w.get('button.buffer')
async function press(w: VueWrapper, selector: string) {
  await w.get(selector).trigger('click')
  await flushPromises()
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  Object.assign(moveBuffer, { entries: [], unverified: [], notices: [], loadError: null })
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferOf())
  Object.assign(favourites, { lists: [], loadError: null })
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  Element.prototype.scrollIntoView = vi.fn()
})

describe('button of the buffer', () => {
  it('puts the item in the buffer, which the button then says', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferOf({ entries: [buffered] }))
    const w = await show()
    expect(bufferButton(w).text()).toBe('Put in the buffer')
    expect(bufferButton(w).attributes('aria-pressed')).toBe('false')
    await press(w, 'button.buffer')
    expect(add.mock.calls).toEqual([['1a2b3c4d']])
    expect(bufferButton(w).text()).toBe('In the buffer')
    expect(bufferButton(w).attributes('aria-pressed')).toBe('true')
    expect(bufferButton(w).attributes('title')).toBe('Remove from the buffer')
  })

  it('removes the item already in the buffer, by its reference', async () => {
    vi.mocked(api.buffer).mockResolvedValue(bufferOf({ entries: [buffered] }))
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferOf())
    const w = await show()
    expect(bufferButton(w).text()).toBe('In the buffer')
    await press(w, 'button.buffer')
    expect(remove.mock.calls).toEqual([[buffered.reference]])
    expect(bufferButton(w).text()).toBe('Put in the buffer')
  })

  it('speaks the language of the interface', async () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(bufferButton(await show()).text()).toBe('Mettre dans le tampon')
  })

  it('follows the buffer at each change of the saves', async () => {
    const w = await show()
    vi.mocked(api.buffer).mockResolvedValue(bufferOf({ entries: [buffered] }))
    store.revision++
    await flushPromises()
    expect(bufferButton(w).text()).toBe('In the buffer')
  })

  it.each([
    ['a compact item, which does not leave its file', { compact: true }],
    ['an item of the belt', { location: 'belt' }],
  ])('does not exist for %s', async (_, over) => {
    expect((await show(crest(over))).find('button.buffer').exists()).toBe(false)
  })
})

describe('button of the favourite lists', () => {
  beforeEach(() => void vi.mocked(api.favourites).mockResolvedValue(view(list('Build'), list('Runes', '9'))))

  it('opens the lists under the buttons, and adds the item to the one ticked', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(view(list('Build', '1a2b3c4d'), list('Runes', '9')))
    const w = await show()
    expect(star(w).text()).toBe('☆ Favourite')
    expect(star(w).attributes('title')).toBe('Add to a favourite list')
    expect(star(w).attributes('aria-expanded')).toBe('false')
    expect(w.find('.menu').exists()).toBe(false)
    await press(w, 'button.favourite')
    expect(star(w).attributes('aria-expanded')).toBe('true')
    expect(lines(w).map((l) => l.text())).toEqual(['Build0 items', 'Runes1 item'])
    await lines(w)[0].get('input').setValue(true)
    await flushPromises()
    expect(add.mock.calls).toEqual([['Build', '1a2b3c4d']])
    expect(w.find('.menu').exists()).toBe(false)
    expect(star(w).text()).toBe('★ Favourite')
    expect(star(w).attributes('title')).toBe('In: Build')
  })

  it('removes the item from the list unticked, by its identifier in this list', async () => {
    vi.mocked(api.favourites).mockResolvedValue(view(list('Build', '1a2b3c4d')))
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(view(list('Build')))
    const w = await show()
    await press(w, 'button.favourite')
    await lines(w)[0].get('input').setValue(false)
    await flushPromises()
    expect(remove.mock.calls).toEqual([['Build', 'game-1a2b3c4d']])
    expect(star(w).text()).toBe('☆ Favourite')
  })

  // the window of the card never takes the keyboard from the game: a field would receive no key
  it('has no field in its menu, so no way to create a list', async () => {
    const w = await show()
    await press(w, 'button.favourite')
    expect(lines(w)).toHaveLength(2)
    expect(w.findAll('.menu form, .menu input[type=text]')).toHaveLength(0)
  })

  it.each([
    ['en', 'No favourite list yet. Create one in the application.'],
    ['fr', "Aucune liste de favoris. Créez-en une dans l'application."],
  ])('says in place of the menu that there is no list and where to create one (%s)', async (language, text) => {
    store.status = { language } as Status
    vi.mocked(api.favourites).mockResolvedValue(view())
    const w = await show()
    expect(w.find('.no-list').exists()).toBe(false)
    await press(w, 'button.favourite')
    expect(w.get('.no-list').text()).toBe(text)
    expect(w.find('.menu').exists()).toBe(false)
    await press(w, 'button.favourite')
    expect(w.find('.no-list').exists()).toBe(false)
  })

  it('reads the lists again when its menu opens: one may have been created in the application', async () => {
    vi.mocked(api.favourites).mockResolvedValue(view())
    const w = await show()
    vi.mocked(api.favourites).mockResolvedValue(view(list('New')))
    await press(w, 'button.favourite')
    expect(lines(w).map((l) => l.text())).toEqual(['New0 items'])
    await press(w, 'button.favourite')
    expect(api.favourites).toHaveBeenCalledTimes(2)
  })

  it('does not say that there is no list when the lists could not be read', async () => {
    vi.mocked(api.favourites).mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await show()
    await press(w, 'button.favourite')
    expect(w.find('.no-list').exists()).toBe(false)
    expect(w.get('.error-text').text()).toBe('Unreadable')
  })

  it('closes its menu on a second click, and on Escape, which does not reach the overlay', async () => {
    const fold = vi.fn()
    window.addEventListener('keydown', fold)
    const w = await show()
    await press(w, 'button.favourite')
    await press(w, 'button.favourite')
    expect(w.find('.menu').exists()).toBe(false)
    await press(w, 'button.favourite')
    await w.get('.menu input').trigger('keydown', { key: 'Escape' })
    expect(w.find('.menu').exists()).toBe(false)
    window.removeEventListener('keydown', fold)
    expect(fold).not.toHaveBeenCalled()
  })

  it('has no link to manage the lists: the overlay has no view for it', async () => {
    const w = await show()
    await press(w, 'button.favourite')
    expect(w.find('.menu .manage').exists()).toBe(false)
  })

  it('is disabled on a compact item, and says why', async () => {
    const w = await show(crest({ compact: true }))
    expect(star(w).attributes('disabled')).toBeDefined()
    expect(star(w).attributes('title')).toBe('Cannot be a favourite')
  })
})

describe('refusals and failures', () => {
  const errors = (w: VueWrapper) => w.findAll('.error-text').map((e) => e.text())
  const full = new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.')
  const answerStatus = async () => {
    store.status = { ...store.status! }
    await flushPromises()
  }

  it('says in the card why the buffer refuses the item, and names it', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(full)
    const w = await show()
    await press(w, 'button.buffer')
    expect(errors(w)).toEqual(['Harlequin Crest: The item is already in the buffer.'])
  })

  it('reads the buffer and the lists again after a refusal: another window may have changed them', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(full)
    const w = await show()
    vi.mocked(api.buffer).mockResolvedValue(bufferOf({ entries: [buffered] }))
    vi.mocked(api.favourites).mockResolvedValue(view(list('Build', '1a2b3c4d')))
    await press(w, 'button.buffer')
    expect(bufferButton(w).text()).toBe('In the buffer')
    expect(star(w).text()).toBe('★ Favourite')
    expect(errors(w)).toHaveLength(1)
  })

  it('leaves the refusal at the next action, and when the saves change', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockRejectedValue(full)
    const w = await show()
    await press(w, 'button.buffer')
    store.revision++
    await flushPromises()
    expect(errors(w)).toEqual([])
    await press(w, 'button.buffer')
    expect(errors(w)).toHaveLength(1)
    add.mockResolvedValue(bufferOf({ entries: [buffered] }))
    await press(w, 'button.buffer')
    expect(errors(w)).toEqual([])
  })

  it('says why a list refuses the item', async () => {
    vi.mocked(api.favourites).mockResolvedValue(view(list('Build')))
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'List not found: Build'))
    const w = await show()
    await press(w, 'button.favourite')
    await lines(w)[0].get('input').setValue(true)
    await flushPromises()
    expect(errors(w)).toEqual(['List not found: Build'])
  })

  it('says once that the backend does not answer', async () => {
    const stopped = new ApiError(0, 'OFFLINE', 'Backend unreachable')
    vi.mocked(api.buffer).mockRejectedValue(stopped)
    vi.mocked(api.favourites).mockRejectedValue(stopped)
    expect(errors(await show())).toEqual(['Backend unreachable'])
  })

  it.each([
    ['the buffer', 'buffer'],
    ['the lists', 'favourites'],
  ] as const)('reads %s again at the next status after a failure, and then not any more', async (_, route) => {
    vi.mocked(api[route]).mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await show()
    expect(errors(w)).toEqual(['Unreadable'])
    await answerStatus()
    expect(errors(w)).toEqual([])
    await answerStatus()
    expect(api.buffer).toHaveBeenCalledTimes(route === 'buffer' ? 2 : 1)
    expect(api.favourites).toHaveBeenCalledTimes(route === 'favourites' ? 2 : 1)
  })

  // the backend tells it once, to the first page that reads the buffer: the application would not say it any more
  it('says which items have left the buffer, until the message is closed', async () => {
    const gone = { reference: 'r', name: 'Lore', reason: 'MISSING', message: 'The item is no longer in the saves.' }
    vi.mocked(api.buffer).mockResolvedValueOnce({ ...bufferOf(), removed: [gone] } as unknown as BufferView)
    const w = await show()
    expect(w.findAll('.notice span').map((n) => n.text())).toEqual([
      'Removed from the buffer: Lore. The item is no longer in the saves.',
    ])
    await press(w, '.notice button')
    expect(w.find('.notice').exists()).toBe(false)
  })

  it('says nothing of a reference that the buffer keeps without checking it', async () => {
    const locked = { reference: 'r', name: 'Lore', file: 'Eikar.d2s' }
    vi.mocked(api.buffer).mockResolvedValue({ ...bufferOf(), unverified: [locked] } as unknown as BufferView)
    expect((await show()).find('.notice').exists()).toBe(false)
  })
})
