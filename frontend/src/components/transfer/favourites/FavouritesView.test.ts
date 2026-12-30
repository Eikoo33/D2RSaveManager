/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { api, type BufferedItem, type FavouritesView as View, type Status } from '../../../api'
import { dialog } from '../../../dialogs'
import { entry, GRIP, list, OTHER, page, RING, RUNE, SHAKO, VIEW } from '../../../favourites.fixture'
import { moveBuffer } from '../../../moveBuffer'
import { stubResizeObserver } from '../../../resizeObserver.fixture'
import { openFavourites, store } from '../../../store'
import FavouritesView from './FavouritesView.vue'

enableAutoUnmount(afterEach)

let favourites: ReturnType<typeof vi.spyOn>

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.openFavourites = null
  favourites = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
  moveBuffer.entries = []
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
})

const view = async () => {
  const w = mount(FavouritesView)
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof view>>

const lists = (w: Wrapper) =>
  w.findAll('.lists li').map((li) => li.get('.list-name').text() + ' ' + Number.parseInt(li.get('.count').text()))
const chosen = (w: Wrapper) => w.findAll('.lists li.on').map((li) => li.get('.list-name').text())
const entries = (w: Wrapper) => w.findAll('.entries li')

describe('FavouritesView, lists and items', () => {
  it('shows the lists in their order, with their number of items, the first one chosen', async () => {
    const w = await view()
    expect(favourites).toHaveBeenCalledTimes(1)
    expect(w.get('h2').text()).toBe('Favourite lists')
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
    expect(chosen(w)).toEqual(['Build'])
    expect(w.get('.entries-column .window-title').text()).toBe('Build')
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('says that there is no list yet', async () => {
    favourites.mockResolvedValue({ lists: [] })
    const w = await view()
    expect(w.get('.empty').text()).toBe('No favourite list yet.')
    expect(w.get('.entries-column .window-body').text()).toBe('No list is open.')
  })

  it('chooses another list, empty, and keeps it', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    expect(chosen(w)).toEqual(['runes'])
    expect(w.get('.entries-column .window-title').text()).toBe('runes')
    expect(entries(w)).toHaveLength(0)
    expect(w.get('.list-empty').text()).toBe('This list is empty.')
    store.revision++
    await flushPromises()
    expect(favourites).toHaveBeenCalledTimes(2)
    expect(chosen(w)).toEqual(['runes'])
  })

  it('goes back to the first list when the chosen one is gone', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP])] })
    store.revision++
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('shows the card of the first copy of the hovered item, and closes it when it has none left', async () => {
    const w = await view()
    expect(w.find('.item-card').exists()).toBe(false)
    await entries(w)[1].trigger('mouseenter')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Harlequin Crest')
    const lists = w.get('.item-card .item-favourite-lists')
    expect(lists.findAll('li button').map((b) => b.text())).toEqual(['Build'])
    expect(w.get('.item-card .description').element.nextElementSibling).toBe(lists.element)
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP, entry({ ...SHAKO, copies: [] })])] })
    store.revision++
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
  })

  it('names the owner and the place of the hovered item in the band that moves its card', async () => {
    const w = await view()
    await entries(w)[0].trigger('mouseenter')
    const band = w.get('.item-card .where.grip')
    expect(band.findAll('.lines > div + div').map((d) => d.text())).toEqual([
      'Owner: Eikar (Sorceress)',
      'Location: Personal stash',
      'Inventory size: 1 × 1 cells',
    ])
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
    expect(w.get<HTMLElement>('.item-card').element.style.transform).toBe('translate(20px, 15px)')
  })

  it('reads the buffer, and again at each change of the saves, to mark its items', async () => {
    const crest = { reference: 'r', name: 'Harlequin Crest', itemId: '/Eikar#0badc0de' } as BufferedItem
    const buffer = vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [crest], removed: [], unverified: [] })
    const w = await view()
    expect(entries(w).map((e) => e.findAll('.in-buffer').length)).toEqual([0, 1, 0])
    buffer.mockResolvedValue({ entries: [], removed: [], unverified: [] })
    store.revision++
    await flushPromises()
    expect(w.find('.in-buffer').exists()).toBe(false)
  })

  it('does not show the failure of the reading in its column: the toast of the module is enough', async () => {
    favourites.mockRejectedValueOnce(new Error('backend offline'))
    const w = await view()
    expect(w.find('.lists-column').text()).not.toContain('backend offline')
    expect(w.find('.load-error').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
  })
})

describe('FavouritesView, management of the lists', () => {
  beforeEach(() => {
    dialog.current = null
  })

  it('creates a list with the name typed (without the spaces around it), then chooses it', async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [...VIEW.lists, list('Sets')] })
    const w = await view()
    const button = w.get('.new-list button')
    expect(button.text()).toBe('Create')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('disabled')).toBeDefined()
    expect(w.get('.new-list input').attributes('placeholder')).toBe('Name of the new list')
    expect(w.get('.new-list input').attributes('type')).toBe('text')
    await w.get('.new-list input').setValue('  Sets ')
    expect(button.attributes('disabled')).toBeUndefined()
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(create).toHaveBeenCalledWith('Sets')
    expect(lists(w)).toEqual(['Build 3', 'runes 0', 'Sets 0'])
    expect(chosen(w)).toEqual(['Sets'])
    expect((w.get('.new-list input').element as HTMLInputElement).value).toBe('')
  })

  it('renames a list in place: Enter confirms, the chosen list follows its new name', async () => {
    const rename = vi
      .spyOn(api, 'renameFavouriteList')
      .mockResolvedValue({ lists: [list('Gear', [GRIP, SHAKO, RING]), list('runes')] })
    const w = await view()
    const pen = w.findAll('.lists li')[0].get('button.rename')
    expect(pen.text()).toBe('✎')
    expect(pen.classes()).toContain('ghost')
    expect(pen.attributes('title')).toBe('Rename')
    await pen.trigger('click')
    expect(w.get('input.rename-input').attributes('type')).toBe('text')
    expect(w.findAll('.lists li')[0].classes()).toContain('on')
    const input = w.get('.lists li input.rename-input')
    expect((input.element as HTMLInputElement).value).toBe('Build')
    await input.trigger('click')
    await input.setValue(' Gear ')
    await input.trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(rename).toHaveBeenCalledWith('Build', 'Gear')
    expect(w.find('input.rename-input').exists()).toBe(false)
    expect(lists(w)).toEqual(['Gear 3', 'runes 0'])
    expect(chosen(w)).toEqual(['Gear'])
  })

  it('keeps the chosen list when another one is renamed', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockResolvedValue({ lists: [list('Build', [GRIP]), list('Runes')] })
    const w = await view()
    await w.findAll('.lists li')[1].get('button.rename').trigger('click')
    await w.get('input.rename-input').trigger('click')
    expect(w.findAll('.lists li')[0].classes()).toContain('on')
    await w.get('input.rename-input').setValue('Runes')
    await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('deletes a list after a confirmation; the first list is then chosen', async () => {
    const remove = vi.spyOn(api, 'deleteFavouriteList').mockResolvedValue({ lists: [list('runes')] })
    const w = await view()
    const bin = w.findAll('.lists li')[0].get('button.delete')
    // a bin drawn in the colour of the button (the emoji 🗑 was only a dark block)
    expect(bin.text()).toBe('')
    expect(bin.get('svg.bin').attributes('stroke')).toBe('currentColor')
    expect(bin.classes()).toContain('ghost')
    expect(bin.attributes('title')).toBe('Delete the list')
    await bin.trigger('click')
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Delete the list?',
      message: 'The list Build is deleted; its items stay in their saves.',
      okLabel: 'Delete',
      danger: true,
    })
    expect(chosen(w)).toEqual(['Build'])
    dialog.current!.resolve('')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build')
    expect(lists(w)).toEqual(['runes 0'])
    expect(chosen(w)).toEqual(['runes'])
  })
})

describe('FavouritesView, items of the list', () => {
  it('shows the refusal of the buffer, and does not offer it for an empty list', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await view()
    await w.get('.entries button.pick').trigger('click')
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('No favourite list is named Build.')
    await w.findAll('.lists li')[1].trigger('click')
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  /** the refusal shown above the items of the open list */
  const refusal = (w: Wrapper) => w.find('.entries-column .refused').exists()
  /** the sub-tab, with a refusal shown above the items of the first list */
  async function refused() {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await view()
    await w.get('.entries button.pick').trigger('click')
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    expect(refusal(w)).toBe(true)
    return w
  }

  it('takes the refusal away when the deletion of its list opens another one', async () => {
    vi.spyOn(api, 'deleteFavouriteList').mockResolvedValue({ lists: [list('runes')] })
    const w = await refused()
    await w.findAll('.lists li')[0].get('button.delete').trigger('click')
    dialog.current!.resolve('')
    await flushPromises()
    expect(chosen(w)).toEqual(['runes'])
    expect(refusal(w)).toBe(false)
  })

  it('takes the refusal away when the list just created opens', async () => {
    vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [...VIEW.lists, list('Sets')] })
    const w = await refused()
    await w.get('.new-list input').setValue('Sets')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(chosen(w)).toEqual(['Sets'])
    expect(refusal(w)).toBe(false)
  })

  it('takes the refusal away when a renamed list becomes the first one, and opens', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockResolvedValue({ lists: [list('Alpha'), VIEW.lists[0]] })
    const w = await refused()
    await w.findAll('.lists li')[1].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Alpha')
    await w.get('button.confirm').trigger('click')
    await flushPromises()
    expect(chosen(w)).toEqual(['Alpha'])
    expect(refusal(w)).toBe(false)
  })

  it('takes the refusal away when the open list takes a new name', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockResolvedValue({ lists: [list('Gear', [GRIP]), list('runes')] })
    const w = await refused()
    await w.findAll('.lists li')[0].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Gear')
    await w.get('button.confirm').trigger('click')
    await flushPromises()
    expect(chosen(w)).toEqual(['Gear'])
    expect(refusal(w)).toBe(false)
  })

  it('keeps the refusal when the lists are read again, until a click on the open list', async () => {
    const w = await refused()
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP]), list('runes')] })
    store.revision++
    await flushPromises()
    expect(lists(w)).toEqual(['Build 1', 'runes 0'])
    expect(refusal(w)).toBe(true)
    await w.findAll('.lists li')[0].trigger('click')
    expect(refusal(w)).toBe(false)
  })
})

describe('FavouritesView, lists of an item (openFavourites)', () => {
  const VIEW3: View = {
    lists: [list('Build', [GRIP, SHAKO]), list('Gear', [RING, entry({ ...SHAKO })]), list('runes')],
  }
  const asked = (id: string) => ({ id, item: SHAKO.copies[0].item })
  beforeEach(() => favourites.mockResolvedValue(VIEW3))

  it('shows only the lists that hold the asked item, and highlights it', async () => {
    openFavourites(asked('Archive/Lydia#0badc0de'))
    const w = await view()
    expect(w.get('.holding').text()).toBe('2 of 3 lists hold this item.')
    expect(lists(w)).toEqual(['Build 2', 'Gear 2'])
    expect(chosen(w)).toEqual(['Build'])
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, true])
    await w.findAll('.lists li')[1].trigger('click')
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, true])
  })

  it('keeps the chosen list if it holds the item, otherwise takes the first one that holds it', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    openFavourites(asked('1a2b3c4d'))
    await flushPromises()
    expect(lists(w)).toEqual(['Build 2'])
    expect(chosen(w)).toEqual(['Build'])
    openFavourites(asked('/Eikar#0badc0de'))
    await flushPromises()
    await w.findAll('.lists li')[1].trigger('click')
    openFavourites(asked('Archive/Lydia#0badc0de'))
    await flushPromises()
    expect(chosen(w)).toEqual(['Gear'])
  })

  it('says that an item is in no list, then shows every list when its button is clicked', async () => {
    openFavourites(asked('cafebabe'))
    const w = await view()
    expect(w.findAll('.lists li')).toHaveLength(0)
    expect(w.get('.item-filter').text()).toContain('Lists of Harlequin Crest')
    expect(w.get('.holding').text()).toBe('This item is in no list.')
    expect(w.find('.empty').exists()).toBe(false)
    expect(w.get('.entries-column .window-body').text()).toBe('No list is open.')
    expect(w.get('.add-items input[type=search]').attributes('disabled')).toBeDefined()
    await w.get('button.show-all').trigger('click')
    expect(store.openFavourites).toBeNull()
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0'])
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, false])
  })

  it('opens the asked list among the ones that hold the item, without the refusal of the previous one', async () => {
    openFavourites(asked('/Eikar#0badc0de'), 'Gear')
    const w = await view()
    expect(lists(w)).toEqual(['Build 2', 'Gear 2'])
    expect(chosen(w)).toEqual(['Gear'])
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Not in the list.'))
    await w.get('button.remove').trigger('click')
    await flushPromises()
    openFavourites(asked('/Eikar#0badc0de'), 'Build')
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
    expect(w.find('.entries-column .refused').exists()).toBe(false)
    // the same list asked again, after another one was opened
    await w.findAll('.lists li')[1].trigger('click')
    openFavourites(asked('/Eikar#0badc0de'), 'Build')
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('shows the list just created, which does not hold the item: every list comes back', async () => {
    vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [...VIEW3.lists, list('Sets')] })
    openFavourites(asked('1a2b3c4d'))
    const w = await view()
    await w.get('.new-list input').setValue('Sets')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0', 'Sets 0'])
    expect(chosen(w)).toEqual(['Sets'])
    expect(store.openFavourites).toBeNull()
  })

  it('keeps to the lists of the item when one of them is renamed', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockResolvedValue({ lists: [list('Main', [GRIP, SHAKO]), list('runes')] })
    openFavourites(asked('1a2b3c4d'))
    const w = await view()
    await w.get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Main')
    await w.get('button.confirm').trigger('click')
    await flushPromises()
    expect(lists(w)).toEqual(['Main 2'])
    expect(chosen(w)).toEqual(['Main'])
  })

  it('gives the focus to the lists when its button goes away, the next Tab then reaches the first one', async () => {
    openFavourites(asked('1a2b3c4d'))
    const w = mount(FavouritesView, { attachTo: document.body })
    await flushPromises()
    w.get<HTMLElement>('button.show-all').element.focus()
    await w.get('button.show-all').trigger('click')
    expect(w.find('button.show-all').exists()).toBe(false)
    expect(document.activeElement).toBe(w.get('.lists-column .window-body').element)
  })

  it('shows every list for a request without an item', async () => {
    openFavourites(asked('1a2b3c4d'))
    const w = await view()
    openFavourites()
    await flushPromises()
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0'])
  })
})

describe('FavouritesView, adding from the search', () => {
  /** the item already in the Build list, by one of its copies */
  const HELD = SHAKO.copies[1]

  /** types `q` in the search of the chosen list and lets the delay and the answer go by */
  async function searched(w: Wrapper, q: string) {
    await w.get('.add-items input[type=search]').setValue(q)
    vi.advanceTimersByTime(220)
    await flushPromises()
  }
  const results = (w: Wrapper) => w.findAll('.add-items .result')

  beforeEach(() => {
    vi.useFakeTimers()
    vi.spyOn(api, 'items').mockResolvedValue(page([OTHER, RUNE, HELD]))
  })
  afterEach(() => vi.useRealTimers())

  it('offers the search in the window beside the chosen list, disabled as soon as no list is open', async () => {
    const w = await view()
    expect(w.get('.entries-column + .add-items .window-title').element.textContent).toBe('Add items · to Build')
    await searched(w, 'x')
    favourites.mockResolvedValue({ lists: [] })
    store.revision++
    await flushPromises()
    const field = w.get<HTMLInputElement>('.add-items input[type=search]')
    expect(field.attributes('disabled')).toBeDefined()
    expect(field.element.value).toBe('')
    expect(results(w)).toHaveLength(0)
  })

  it('does not add an item already in the list shown; one of another list is added to it', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const w = await view()
    await searched(w, 'x')
    await results(w)[2].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).not.toHaveBeenCalled()
    await w.findAll('.lists li')[1].trigger('click')
    expect(results(w)[2].find('.mark').exists()).toBe(false)
    await results(w)[2].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('runes', HELD.id)
  })

  it('shows the refusal of the adding in an error toast, like the + of the rows', async () => {
    store.toasts.splice(0)
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new Error('Unknown item.'))
    const w = await view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Unknown item.']])
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  it('shows the card of the result hovered or taken by the keyboard, still there just after the leave', async () => {
    const w = await view()
    const card = () => w.findAll('.item-card .tooltip .name').map((n) => n.text())
    await searched(w, 'x')
    await results(w)[0].trigger('mouseenter')
    await results(w)[0].trigger('mouseleave')
    expect(card()).toEqual(['Arachnid Mesh'])
    await entries(w)[0].trigger('mouseenter')
    expect(card()).toEqual(['Venom Grip'])
    await results(w)[2].trigger('focusin')
    await results(w)[2].trigger('focusout')
    expect(card()).toEqual(['Harlequin Crest'])
    expect(w.findAll('.item-card .item-favourite-lists li button').map((b) => b.text())).toEqual(['Build'])
  })
})

describe('FavouritesView, floating cards', () => {
  /** move of the rows since the opening of the sub-tab */
  let down = 0
  /** boxes of the page: the sub-tab, the rows of the open list in the middle, the results on the right */
  function rect(this: Element): DOMRect {
    if (this.matches('.card-column')) return new DOMRect(0, 0, 300, 400)
    if (this.matches('.favourites-view')) return new DOMRect(0, 100, 1440, 800)
    if (this.matches('.entry')) return new DOMRect(310, 200 + down, 740, 50)
    if (this.matches('.result')) return new DOMRect(1090, 800 + down, 320, 40)
    return new DOMRect()
  }
  let resize: ReturnType<typeof stubResizeObserver>

  beforeEach(() => {
    down = 0
    resize = stubResizeObserver()
    vi.stubGlobal('innerWidth', 1440)
    vi.stubGlobal('innerHeight', 900)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(rect)
    vi.spyOn(api, 'items').mockResolvedValue(page([OTHER, SHAKO.copies[0]]))
  })
  afterEach(() => {
    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  /** the sub-tab in the page, in a `KeepAlive` like the one of Transfer; `shown` false: Move is shown */
  async function opened() {
    const w = mount(
      defineComponent({
        components: { FavouritesView },
        props: { shown: { type: Boolean, default: true } },
        template: '<KeepAlive><FavouritesView v-if="shown" /></KeepAlive>',
      }),
      { attachTo: document.body },
    )
    await flushPromises()
    return w
  }
  type Page = Awaited<ReturnType<typeof opened>>
  const cards = (w: Page) => w.findAll<HTMLElement>('.favourites-view > .item-cards > .item-card')
  const names = (w: Page) => cards(w).map((c) => c.get('.tooltip .name').text())
  const places = (w: Page) => cards(w).map((c) => [c.element.style.left, c.element.style.top])
  const marked = (w: Page) => w.findAll('.shown').map((r) => [r.classes()[0], r.get('.item-name').text()])
  async function hover(w: Page, row: string, i: number) {
    await w.findAll(row)[i].trigger('mouseenter')
    await flushPromises()
  }
  async function search(w: Page) {
    vi.useFakeTimers()
    await w.get('.add-items input[type=search]').setValue('x')
    vi.advanceTimersByTime(220)
    await flushPromises()
  }
  async function click(el: Element) {
    for (const type of ['mousedown', 'click']) el.dispatchEvent(new MouseEvent(type, { bubbles: true }))
    await flushPromises()
  }
  async function escape() {
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await flushPromises()
  }

  it('opens the card on the right of its row, on the left without room there, always inside the page', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    expect(places(w)).toEqual([['1060px', '100px']])
    await search(w)
    await hover(w, '.result', 0)
    // higher than its row, that is near the bottom
    expect(places(w)).toEqual([['780px', '400px']])
  })

  it('replaces the card with the one of the next row, and marks the row of the card shown in gold', async () => {
    const w = await opened()
    await search(w)
    await hover(w, '.entry', 0)
    expect(marked(w)).toEqual([['entry', 'Venom Grip']])
    await hover(w, '.result', 0)
    expect(names(w)).toEqual(['Arachnid Mesh'])
    expect(marked(w)).toEqual([['result', 'Arachnid Mesh']])
    // the same item in the open list and in the results: a single card, both rows marked
    await hover(w, '.entry', 1)
    await hover(w, '.result', 1)
    expect(names(w)).toEqual(['Harlequin Crest'])
    expect(places(w)).toEqual([['1060px', '100px']])
    expect(marked(w)).toEqual([
      ['entry', 'Harlequin Crest'],
      ['result', 'Harlequin Crest'],
    ])
  })

  it('closes the card that is not pinned over an item not found, which has none', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    await cards(w)[0].get('button.pin').trigger('click')
    await hover(w, '.entry', 1)
    expect(names(w)).toEqual(['Venom Grip', 'Harlequin Crest'])
    await hover(w, '.entry', 2)
    expect(names(w)).toEqual(['Venom Grip'])
  })

  it('closes with its cross, with Escape and with a click elsewhere, not with a click on a row', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    await cards(w)[0].get('button.close').trigger('click')
    expect(names(w)).toEqual([])
    await hover(w, '.entry', 0)
    await escape()
    expect(names(w)).toEqual([])
    await hover(w, '.entry', 0)
    await click(w.findAll('.entry')[0].element)
    expect(names(w)).toEqual(['Venom Grip'])
    await click(w.get('.lists-column .window-title').element)
    expect(names(w)).toEqual([])
  })

  it('stays when Escape empties the search that holds a text, then closes', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    const field = w.get<HTMLInputElement>('.add-items input[type=search]')
    await field.setValue('x')
    const press = async () => {
      field.element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
      await flushPromises()
    }
    await press()
    expect([field.element.value, ...names(w)]).toEqual(['', 'Venom Grip'])
    await press()
    expect(names(w)).toEqual([])
  })

  it('follows its row when the windows change their size, and when a refusal pushes the rows down', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    down = 30
    resize.resized(w.get('.layout').element)
    await flushPromises()
    expect(places(w)).toEqual([['1060px', '130px']])
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Not in the list.'))
    down = 60
    await w.findAll('.entry')[1].get('button.remove').trigger('click')
    await flushPromises()
    expect(places(w)).toEqual([['1060px', '160px']])
  })

  it('closes when a list scrolls, unless it is pinned; the scrolling of a card closes nothing', async () => {
    const w = await opened()
    // the event of the browser does not bubble
    const scroll = async (el: Element) => {
      el.dispatchEvent(new Event('scroll'))
      await flushPromises()
    }
    await hover(w, '.entry', 0)
    await cards(w)[0].get('button.pin').trigger('click')
    await hover(w, '.entry', 1)
    await scroll(cards(w)[1].get('.lists').element)
    expect(names(w)).toEqual(['Venom Grip', 'Harlequin Crest'])
    await scroll(w.get('.entries-column .window-body').element)
    expect(names(w)).toEqual(['Venom Grip'])
  })

  describe('when a row is left', () => {
    /** the pointer goes on this element: the browser fires `mouseover` before `mouseenter` */
    async function pointAt(w: Page, selector: string) {
      await w.get(selector).trigger('mouseover')
      await w.get(selector).trigger('mouseenter')
      await flushPromises()
    }
    async function wait(ms: number) {
      vi.advanceTimersByTime(ms)
      await flushPromises()
    }

    it.each([
      ['.entry', 'Venom Grip'],
      ['.result', 'Arachnid Mesh'],
    ])('closes the card of %s 0.5 second after it is left, with the mark of the row', async (row, name) => {
      const w = await opened()
      await search(w)
      await pointAt(w, row)
      await pointAt(w, '.item-card .tooltip')
      await wait(5000)
      expect(names(w)).toEqual([name])
      expect(marked(w)).toEqual([[row.slice(1), name]])
      await pointAt(w, '.lists-column')
      await wait(499)
      expect(names(w)).toEqual([name])
      await wait(1)
      expect(names(w)).toEqual([])
      expect(marked(w)).toEqual([])
      await pointAt(w, row)
      expect(names(w)).toEqual([name])
    })

    it('neither starts nor stops the count when Escape empties the search', async () => {
      const w = await opened()
      vi.useFakeTimers()
      const field = w.get<HTMLInputElement>('.add-items input[type=search]')
      const emptyIt = async () => {
        await field.setValue('x')
        field.element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
        await flushPromises()
        expect(field.element.value).toBe('')
      }
      field.element.focus()
      await pointAt(w, '.entry')
      await emptyIt()
      await wait(5000)
      expect(names(w)).toEqual(['Venom Grip'])
      await pointAt(w, '.lists-column')
      await wait(250)
      await emptyIt()
      await wait(249)
      expect(names(w)).toEqual(['Venom Grip'])
      await wait(1)
      expect(names(w)).toEqual([])
    })

    it('keeps the card of a result while the keyboard focus is on its row', async () => {
      const w = await opened()
      await search(w)
      w.findAll<HTMLElement>('.result button.pick')[0].element.focus()
      await wait(5000)
      expect(names(w)).toEqual(['Arachnid Mesh'])
      w.get<HTMLElement>('.add-items input[type=search]').element.focus()
      await wait(500)
      expect(names(w)).toEqual([])
    })
  })

  it('stays beside its item when the lists are read again', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    const moved = { ...GRIP.copies[0], ownerName: 'Lydia' }
    favourites.mockResolvedValue({ lists: [list('Build', [entry({ copies: [moved] })])] })
    store.revision++
    await flushPromises()
    expect(cards(w)[0].get('.where').text()).toContain('Lydia')
    expect(places(w)).toEqual([['1060px', '100px']])
  })

  it('keeps the card of a search result when the lists are read again', async () => {
    const w = await opened()
    await search(w)
    await hover(w, '.result', 0)
    store.revision++
    await flushPromises()
    expect(names(w)).toEqual(['Arachnid Mesh'])
  })

  it('takes its cards away with the sub-tab, where Escape does not close them, and finds them again', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    await w.setProps({ shown: false })
    await flushPromises()
    expect(document.querySelector('.item-card')).toBeNull()
    await escape()
    await w.setProps({ shown: true })
    await flushPromises()
    expect(names(w)).toEqual(['Venom Grip'])
    expect(places(w)).toEqual([['1060px', '100px']])
  })

  it('keeps a pinned card when another list is opened, and puts it beside the page when it is drawn again', async () => {
    const w = await opened()
    await hover(w, '.entry', 0)
    await cards(w)[0].get('button.pin').trigger('click')
    await click(w.findAll('.lists li')[1].element)
    expect(w.findAll('.entry')).toHaveLength(0)
    expect(places(w)).toEqual([['1060px', '100px']])
    await w.setProps({ shown: false })
    await w.setProps({ shown: true })
    await flushPromises()
    expect(names(w)).toEqual(['Venom Grip'])
    expect(places(w)).toEqual([['0px', '0px']])
  })

  it('watches the size of its windows only as long as it exists', async () => {
    const w = await opened()
    const layout = w.get('.layout').element
    expect(resize.isObserved(layout)).toBe(true)
    w.unmount()
    expect(resize.isObserved(layout)).toBe(false)
  })
})
