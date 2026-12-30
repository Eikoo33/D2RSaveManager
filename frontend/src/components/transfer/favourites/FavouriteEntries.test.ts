/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { h, KeepAlive, ref } from 'vue'
import {
  api,
  type BufferedItem,
  type FavouriteItem,
  type FavouriteLastSeen,
  type FavouritesBufferResult,
  type Status,
} from '../../../api'
import { dialog } from '../../../dialogs'
import { favourites } from '../../../favourites'
import { entry, GRIP, list, RING, SHAKO, VIEW } from '../../../favourites.fixture'
import { stubIntersectionObserver } from '../../../intersectionObserver.fixture'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
import ButtonIcon from '../../common/ButtonIcon.vue'
import SelectAllButton from '../../common/SelectAllButton.vue'
import FavouriteEntries from './FavouriteEntries.vue'

enableAutoUnmount(afterEach)

const refusal = ref<string | null>(null)

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  favourites.lists = VIEW.lists
  refusal.value = null
  dialog.current = null
  store.navigate = null
})

/** the window of the first list of the module, whose parent keeps the refusal */
const view = () =>
  mount(() =>
    h(FavouriteEntries, {
      list: favourites.lists[0],
      refusal: refusal.value,
      'onUpdate:refusal': (r: string | null) => (refusal.value = r),
    }),
  )
type Wrapper = ReturnType<typeof view>
const entries = (w: Wrapper) => w.findAll('.entries li')
/** the button that ticks an item found */
const tick = (w: Wrapper, i: number) => entries(w)[i].get('button.pick')
/** names of the ticked items */
const ticked = (w: Wrapper) => w.findAll('.entries li.picked .name.item-name').map((n) => n.text())

describe('FavouriteEntries, parts of the window', () => {
  it('scrolls the items alone, under the name of the list, "Put in the buffer" in the foot', () => {
    const w = mount(FavouriteEntries, { props: { list: VIEW.lists[0] } })
    expect([...w.element.children].map((e) => e.classList[0])).toEqual(['window-title', 'window-body', 'window-foot'])
    expect(w.get('.window-title').text()).toBe('Build')
    expect(w.find('.window-body .entries').exists()).toBe(true)
    expect(w.find('.window-foot .to-buffer').exists()).toBe(true)
  })

  it('stays without an open list: says so, its foot empty', () => {
    const w = mount(FavouriteEntries)
    expect(w.get('.window-title').text()).toBe('Favourite list')
    expect(w.get('.window-body').text()).toBe('No list is open.')
    expect(w.get('.window-foot').text()).toBe('')
    expect(w.find('.to-buffer').exists()).toBe(false)
  })

  it('says in French that no list is open', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(mount(FavouriteEntries).get('.window-body').text()).toBe('Aucune liste n’est ouverte.')
  })
})

describe('FavouriteEntries, items shown', () => {
  it('gives the image of a tall item the height of its size, like the tiles of the buffer', () => {
    const w = mount(FavouriteEntries, { props: { list: list('Build', [{ ...GRIP, invHeight: 3 }]) } })
    expect(w.get('.entry .type-icon').attributes('style')).toContain('height: 48px')
  })

  it('shows each item: image, name in the colour of its quality, copies, or "Not found"', async () => {
    const w = view()
    const [grip, shako, ring] = entries(w)
    expect(grip.get('.type-icon').classes()).toContain('q-unique')
    expect(grip.get('.type-icon img').attributes('src')).toMatch(/\.png$/)
    expect(grip.get('.name').classes()).toContain('q-unique')
    expect(grip.get('.name').text()).toBe('Venom Grip')
    expect(grip.findAll('.copy').map((c) => c.text())).toEqual(['Eikar · Personal stash'])
    expect(grip.find('.times').exists()).toBe(false)
    expect(grip.find('.duplicate-mark').exists()).toBe(false)
    expect(grip.classes()).not.toContain('missing')

    expect(shako.get('.times').text()).toBe('×2')
    expect(shako.find('.duplicate-mark').exists()).toBe(true)
    expect(shako.findAll('.copy').map((c) => c.text())).toEqual([
      'Eikar · Inventory',
      'Lydia (Archive) · Equipment — Head',
    ])

    expect(ring.classes()).toContain('missing')
    expect(ring.get('.not-found').text()).toBe('Not found')
    expect(ring.findAll('.copy')).toHaveLength(0)
  })

  it('opens the owner of a copy on the item, from its link', async () => {
    const w = view()
    const links = entries(w)[1].findAll('.copy .owner-link')
    expect(links.map((l) => l.get('.name').text())).toEqual(['Eikar', 'Lydia (Archive)'])
    await links[1].trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Archive/Lydia', itemId: 'Archive/Lydia#0badc0de' })
    expect(entries(w)[2].find('.owner-link').exists()).toBe(false)
  })

  it('says which copy of a duplicated item goes to the buffer, on the row and in the hint of its tick', () => {
    const note = 'Duplicated identifier: the first copy goes to the buffer'
    const [grip, shako, ring] = entries(view())
    expect(shako.get('.first-copy').text()).toBe(note)
    expect(shako.get('button.pick').attributes('title')).toBe(note)
    expect(grip.get('button.pick').attributes('title')).toBeUndefined()
    expect([grip, ring].some((e) => e.find('.first-copy').exists())).toBe(false)
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(entries(view())[1].get('.first-copy').text()).toBe(
      'Identifiant en double : le premier exemplaire va au tampon',
    )
  })

  it('gives the last place where an item not found was seen', async () => {
    const lastSeen: FavouriteLastSeen = {
      ownerType: 'character',
      ownerId: 'Season 1/Lydia',
      ownerName: 'Lydia',
      folder: 'Season 1',
      archived: true,
      location: 'equipped',
      x: 6,
      y: 0,
    }
    favourites.lists = [list('Build', [{ ...RING, lastSeen }])]
    const w = view()
    expect(entries(w)[0].get('.not-found').text()).toBe(
      'Not found — last seen: Lydia (Season 1) · Equipment — Right ring',
    )
  })

  it.each([
    ['en', 'No longer in the saves, or hidden by ⚙ Settings. ⟳ rereads the saves.', 'Remove from the list'],
    ['fr', 'Absent des sauvegardes, ou masqué par ⚙ Réglages. ⟳ relit les sauvegardes.', 'Retirer de la liste'],
  ])('says why an item may not be found, and removes it with a written button (%s)', async (language, why, label) => {
    store.status = { language, itemLanguage: 'en' } as Status
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', [GRIP])] })
    const [grip, , ring] = entries(view())
    expect(ring.get('.not-found + .why').text()).toBe(why)
    expect(grip.find('.why').exists()).toBe(false)
    const button = ring.get('button.remove')
    expect(button.text()).toBe(label)
    expect(button.getComponent(ButtonIcon).props('name')).toBe('remove')
    expect(button.classes()).toContain('small')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    dialog.current!.resolve('')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build', 'deadbeef')
  })

  it('writes the names in the font of the item names of the Items tab', async () => {
    const w = view()
    expect(entries(w).every((e) => e.get('.name').classes().includes('item-name'))).toBe(true)
  })

  it('shows the own image of an item not found from its snapshot', async () => {
    favourites.lists = [list('Build', [entry({ code: 'hax', category: 'weap', uniqueId: 0 })])]
    const w = view()
    expect(entries(w)[0].get('img').attributes('src')).toMatch(/\/uniques\/thegnasher\.png$/)
  })

  it('highlights the items that have a copy with the asked id, and only them', () => {
    const highlighted = (askedId?: string) =>
      mount(FavouriteEntries, { props: { list: VIEW.lists[0], askedId } })
        .findAll('.entry')
        .map((e) => e.classes().includes('target'))
    expect(highlighted('Archive/Lydia#0badc0de')).toEqual([false, true, false])
    expect(highlighted()).toEqual([false, false, false])
  })

  it('marks the row of the item whose card is shown', () => {
    const w = mount(FavouriteEntries, { props: { list: VIEW.lists[0], shownId: '/Eikar#0badc0de' } })
    expect(entries(w).map((e) => e.classes().includes('shown'))).toEqual([false, true, false])
    expect(entries(w).map((e) => e.attributes('aria-current'))).toEqual([undefined, 'true', undefined])
  })

  it('carries on each row the id of its first copy, none on the row of an item not found', () => {
    const ids = entries(view()).map((e) => e.attributes('data-item-id'))
    expect(ids).toEqual(['1a2b3c4d', '/Eikar#0badc0de', undefined])
  })

  it('signals the hovering of each item, found or not', async () => {
    const w = view()
    await entries(w)[1].trigger('mouseenter')
    await entries(w)[2].trigger('mouseenter')
    expect(w.getComponent(FavouriteEntries).emitted('hover')).toEqual([[SHAKO], [RING]])
  })
})

describe('FavouriteEntries, long list', () => {
  /** items whose identifier and only copy have the same id */
  const items = (ids: string[]) => ids.map((id) => entry({ id, copies: [{ ...GRIP.copies[0], id }] }))
  const LONG = Array.from({ length: 50 }, (_, n) => `i${n}`)
  let end: ReturnType<typeof stubIntersectionObserver>
  beforeEach(() => {
    end = stubIntersectionObserver()
    favourites.lists = [list('Build', items(LONG))]
  })
  afterEach(() => vi.unstubAllGlobals())
  /** the user comes near the last row drawn */
  async function goDown() {
    end.seen()
    await flushPromises()
  }

  it('draws its first rows, then more on the way down; its numbers count them all', async () => {
    const w = view()
    await flushPromises()
    expect(w.findAll('.entry')).toHaveLength(20)
    expect(w.get('.summary').text()).toContain('50 items · 50 found')
    await goDown()
    expect(w.findAll('.entry')).toHaveLength(40)
    await goDown()
    expect(w.findAll('.entry')).toHaveLength(50)
  })

  /** the window, 40 rows drawn and scrolled */
  async function openedFarDown() {
    const w = view()
    await flushPromises()
    await goDown()
    const scrolled = w.get('.window-body').element
    scrolled.scrollTop = 900
    return { w, scrolled }
  }

  it('starts another list from its top', async () => {
    const { w } = await openedFarDown()
    favourites.lists = [list('Other', items(LONG.map((id) => `other ${id}`)))]
    await flushPromises()
    expect(w.get('.window-body').element.scrollTop).toBe(0)
    expect(w.findAll('.entry')).toHaveLength(20)
  })

  const isWhereItWas = (w: Wrapper, scrolled: Element) => {
    expect(w.get('.window-body').element).toBe(scrolled)
    expect(scrolled.scrollTop).toBe(900)
    expect(w.findAll('.entry')).toHaveLength(40)
  }

  it('keeps its rows and its place when the lists are read again', async () => {
    const { w, scrolled } = await openedFarDown()
    favourites.lists = [list('Build', items(LONG.slice(1)))]
    await flushPromises()
    isWhereItWas(w, scrolled)
    expect(w.get('.summary').text()).toContain('49 items')
  })

  it('keeps its place when an item is removed far down, then put back at its position', async () => {
    const { w, scrolled } = await openedFarDown()
    const without = LONG.filter((id) => id !== 'i30')
    vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', items(without))] })
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: [list('Build', items(LONG))] })
    const ids = () => w.findAll('.entry').map((e) => e.attributes('data-item-id'))
    await w.findAll('.entry')[30].get('button.remove').trigger('click')
    await flushPromises()
    expect(ids()).toEqual(without.slice(0, 40))
    isWhereItWas(w, scrolled)
    store.toasts.at(-1)!.action!.run()
    await flushPromises()
    expect(add).toHaveBeenCalledExactlyOnceWith('Build', 'i30', 30)
    expect(ids()).toEqual(LONG.slice(0, 40))
    isWhereItWas(w, scrolled)
  })

  it('counts the items not found beyond the rows drawn, and outlines the asked one once it is drawn', async () => {
    const entries = [...items(LONG.slice(0, 49)), entry({ id: 'lost' })]
    const w = mount(FavouriteEntries, { props: { list: list('Build', entries), askedId: 'i30' } })
    await flushPromises()
    expect(w.get('.summary').text()).toContain('50 items · 49 found · 1 not found')
    expect(w.find('.target').exists()).toBe(false)
    await goDown()
    expect(w.get('.target').attributes('data-item-id')).toBe('i30')
  })

  it('ticks with "Select all" the items whose row is not drawn yet: it counts them and sends their ids', async () => {
    const lost = [...items(LONG), entry({ id: 'lost' })]
    favourites.lists = [list('Build', lost)]
    const answer = { added: [], alreadyInBuffer: [], notFound: [], firstCopyOnly: [] }
    const put = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue({
      favourites: { lists: [list('Build', lost)] },
      buffer: { entries: [], removed: [], unverified: [] },
      ...answer,
    })
    const w = view()
    await flushPromises()
    await w.get('.select-actions button').trigger('click')
    expect(w.findAll('.entry.picked')).toHaveLength(20)
    expect(w.get('button.to-buffer').text()).toBe('Put in the buffer (50)')
    // a row drawn later is ticked too
    await goDown()
    expect(w.findAll('.entry.picked')).toHaveLength(40)
    await w.get('button.to-buffer').trigger('click')
    expect(put).toHaveBeenCalledExactlyOnceWith('Build', LONG)
    await flushPromises()
    expect(w.find('.entry.picked').exists()).toBe(false)
  })

  it('keeps its place when it is renamed', async () => {
    const { w, scrolled } = await openedFarDown()
    favourites.lists = [list('Best', items(LONG))]
    await flushPromises()
    expect(w.get('.window-title').text()).toBe('Best')
    isWhereItWas(w, scrolled)
  })
})

describe('FavouriteEntries, numbers and foot', () => {
  const shown = (entries: FavouriteItem[], language = 'en') => {
    store.status = { language, itemLanguage: 'en' } as Status
    const w = mount(FavouriteEntries, { props: { list: list('Build', entries) } })
    return { summary: w.find('.window-body .summary'), foot: w.get('.window-foot .to-buffer-help').text() }
  }

  it.each([
    [
      'en',
      '3 items · 2 found · 1 not found · In the order they were added.',
      'Click the items to put in the buffer.',
    ],
    [
      'fr',
      '3 objets · 2 trouvés · 1 introuvable · Dans l’ordre de leur ajout.',
      'Cliquez sur les objets à mettre dans le tampon.',
    ],
  ])('sums up the list above its items, and says how to fill the buffer (%s)', (language, summary, foot) => {
    const w = shown([GRIP, SHAKO, RING], language)
    expect(w.summary.text()).toBe(summary)
    expect(w.foot).toBe(foot)
  })

  it.each([
    ['en', '1 item · 1 found'],
    ['fr', '1 objet · 1 trouvé'],
  ])('writes the singular, and nothing about the items not found when there is none (%s)', (language, start) => {
    const w = shown([GRIP], language)
    expect(w.summary.text().split(' · ').slice(0, -1).join(' · ')).toBe(start)
  })

  it.each([
    ['en', 'No item of this list is found in the saves.'],
    ['fr', 'Aucun objet de cette liste n’est trouvé dans les sauvegardes.'],
  ])('writes why "Put in the buffer" is disabled (%s)', (language, reason) => {
    expect(shown([RING], language).foot).toBe(reason)
    const empty = shown([], language)
    expect(empty.foot).toBe(reason)
    expect(empty.summary.exists()).toBe(false)
  })
})

describe('FavouriteEntries, actions on the items', () => {
  beforeEach(() => {
    moveBuffer.entries = []
    moveBuffer.notices = []
    store.toasts = []
  })

  it('puts the first copy of an item in the buffer, or takes it out, with the button of its row', async () => {
    const buffered = { reference: 'ref|crest', name: 'Harlequin Crest', itemId: '/Eikar#0badc0de' } as BufferedItem
    const add = vi
      .spyOn(api, 'addToBuffer')
      .mockResolvedValue({ entries: [buffered], removed: [], unverified: [] })
    const w = view()
    const toggles = entries(w).map((e) => e.findAll('button.buffer-toggle').length)
    expect(toggles).toEqual([1, 1, 0])
    const toggle = () => entries(w)[1].get('button.buffer-toggle + button.remove').element.previousElementSibling!
    expect(toggle().getAttribute('title')).toBe('Put in the buffer')
    ;(toggle() as HTMLElement).click()
    await flushPromises()
    expect(add).toHaveBeenCalledExactlyOnceWith('/Eikar#0badc0de')
    expect(toggle().getAttribute('title')).toBe('Remove from the buffer')
  })

  it.each([
    ['en', 'Lydia (Archive) · Equipment — Head', 'In the buffer'],
    ['fr', 'Lydia (Archive) · Équipement — Tête', 'Dans le tampon'],
  ])('writes "In the buffer" on the place of the copy that is in it (%s)', (language, place, mark) => {
    store.status = { language, itemLanguage: 'en' } as Status
    moveBuffer.entries = [{ reference: 'r', name: 'Harlequin Crest', itemId: 'Archive/Lydia#0badc0de' } as BufferedItem]
    const [grip, shako] = entries(view())
    const [first, second] = shako.findAll('.copy')
    expect(first.find('.in-buffer').exists()).toBe(false)
    expect(second.get('.owner-link').text()).toBe(place)
    expect(second.get('.in-buffer').text()).toBe(mark)
    expect(grip.find('.in-buffer').exists()).toBe(false)
  })

  it('removes an item from the list with ✕', async () => {
    const remove = vi
      .spyOn(api, 'removeFavourite')
      .mockResolvedValue({ lists: [list('Build', [GRIP, RING]), list('runes')] })
    const w = view()
    const cross = entries(w)[1].get('button.remove')
    expect(cross.text()).toBe('✕')
    expect(cross.classes()).toContain('ghost')
    expect(cross.attributes('title')).toBe('Remove from the list')
    await cross.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build', '0badc0de')
    expect(entries(w).map((e) => e.get('.name').text())).toEqual(['Venom Grip', 'Bul-Kathos Wedding Band'])
  })

  it.each([
    [
      'en',
      'Remove this item from the list?',
      'It is not found in the saves: this cannot be undone.',
      'Remove from the list',
    ],
    [
      'fr',
      'Retirer cet objet de la liste ?',
      'Il est introuvable dans les sauvegardes : ce retrait ne peut pas être annulé.',
      'Retirer de la liste',
    ],
  ])('asks before the removal of an item not found, never for the others (%s)', async (...texts) => {
    const [language, title, message, okLabel] = texts
    store.status = { language, itemLanguage: 'en' } as Status
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(VIEW)
    const w = view()
    await entries(w)[2].get('button.remove').trigger('click')
    expect(dialog.current).toMatchObject({ kind: 'confirm', title, message, okLabel, danger: true })
    dialog.current!.resolve(null)
    await flushPromises()
    expect(remove).not.toHaveBeenCalled()
    await entries(w)[0].get('button.remove').trigger('click')
    expect(dialog.current).toBeNull()
    expect(remove).toHaveBeenCalledExactlyOnceWith('Build', '1a2b3c4d')
  })

  it('removes the item from the list it was asked for, even when another one is opened meanwhile', async () => {
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(VIEW)
    const w = view()
    await entries(w)[2].get('button.remove').trigger('click')
    favourites.lists = [list('runes')]
    await flushPromises()
    dialog.current!.resolve('')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build', 'deadbeef')
  })

  describe('undo of a removal', () => {
    const after = { lists: [list('Build', [GRIP, RING]), list('runes')] }
    /** removes the Harlequin Crest, second of its list, and gives the notification that offers to undo it */
    async function removed(w: Wrapper) {
      vi.spyOn(api, 'removeFavourite').mockResolvedValue(after)
      await entries(w)[1].get('button.remove').trigger('click')
      await flushPromises()
      return store.toasts.at(-1)!
    }
    const names = (w: Wrapper) => entries(w).map((e) => e.get('.name').text())

    it.each([
      ['en', 'Harlequin Crest removed from Build', 'Undo'],
      ['fr', 'Harlequin Crest retiré de Build', 'Annuler'],
    ])('is offered for as long as any message (%s)', async (language, text, label) => {
      vi.useFakeTimers()
      store.status = { language, itemLanguage: 'en' } as Status
      const message = await removed(view())
      expect([message.kind, message.text, message.action!.label, message.closable]).toEqual(['ok', text, label, false])
      vi.advanceTimersByTime(4499)
      expect(store.toasts).toHaveLength(1)
      vi.advanceTimersByTime(1)
      expect(store.toasts).toEqual([])
      vi.useRealTimers()
    })

    it('puts the item back at its place, by its first copy; the numbers and the marks follow', async () => {
      moveBuffer.entries = [{ reference: 'r', name: SHAKO.name, itemId: '/Eikar#0badc0de' } as BufferedItem]
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
      const w = view()
      const { action } = await removed(w)
      expect(names(w)).toEqual(['Venom Grip', 'Bul-Kathos Wedding Band'])
      expect(w.get('.summary').text()).toContain('2 items · 1 found')
      expect(w.find('.in-buffer').exists()).toBe(false)
      action!.run()
      await flushPromises()
      // the id of a copy, not the identifier of the favourite: two items share this one
      expect(add).toHaveBeenCalledExactlyOnceWith('Build', '/Eikar#0badc0de', 1)
      expect(names(w)).toEqual(['Venom Grip', 'Harlequin Crest', 'Bul-Kathos Wedding Band'])
      expect(w.get('.summary').text()).toContain('3 items · 2 found')
      expect(w.findAll('.in-buffer')).toHaveLength(1)
    })

    it('is not offered for a refused removal, nor for an item not found', async () => {
      const remove = vi.spyOn(api, 'removeFavourite').mockRejectedValueOnce(new Error('Not in the list.'))
      const w = view()
      await entries(w)[0].get('button.remove').trigger('click')
      await flushPromises()
      expect(store.toasts).toEqual([])
      remove.mockResolvedValue({ lists: [list('Build', [GRIP, SHAKO])] })
      await entries(w)[2].get('button.remove').trigger('click')
      dialog.current!.resolve('')
      await flushPromises()
      expect(names(w)).toHaveLength(2)
      expect(store.toasts).toEqual([])
    })

    it('writes its refusal above the items of the list', async () => {
      vi.spyOn(api, 'addFavourite').mockRejectedValue(new Error('This item is hidden.'))
      const w = view()
      const { action } = await removed(w)
      action!.run()
      await flushPromises()
      expect(w.get('.refused.error-text').text()).toBe('This item is hidden.')
      expect(store.toasts.filter((m) => m.kind === 'error')).toEqual([])
    })

    it('puts the item back in its own list when another one is open, whose items do not change', async () => {
      const w = view()
      const { action } = await removed(w)
      const add = vi.spyOn(api, 'addFavourite')
      favourites.lists = [list('runes', [GRIP]), after.lists[0]]
      await flushPromises()
      add.mockResolvedValueOnce({ lists: [list('runes', [GRIP]), VIEW.lists[0]] })
      action!.run()
      await flushPromises()
      expect(add).toHaveBeenCalledWith('Build', '/Eikar#0badc0de', 1)
      expect(w.get('.window-title').text()).toBe('runes')
      expect(names(w)).toEqual(['Venom Grip'])
      expect(favourites.lists[1].entries).toHaveLength(3)
      // a refusal does not belong to the list that is open
      add.mockRejectedValueOnce(new Error('No favourite list is named Build.'))
      action!.run()
      await flushPromises()
      expect(w.find('.refused').exists()).toBe(false)
      expect(store.toasts.at(-1)).toMatchObject({ kind: 'error', text: 'No favourite list is named Build.' })
    })

    it('tells its refusal in a message when the sub-tab is no longer shown', async () => {
      vi.spyOn(api, 'addFavourite').mockRejectedValue(new Error('This item is hidden.'))
      const shown = ref(true)
      const w = mount(() =>
        h(KeepAlive, () => (shown.value ? h(FavouriteEntries, { list: favourites.lists[0] }) : h('p'))),
      )
      const { action } = await removed(w)
      shown.value = false
      await flushPromises()
      action!.run()
      await flushPromises()
      expect(store.toasts.at(-1)).toMatchObject({ kind: 'error', text: 'This item is hidden.' })
      shown.value = true
      await flushPromises()
      expect(w.find('.refused').exists()).toBe(false)
    })
  })

  it('shows the refusal of the removal above the items', async () => {
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Not in the list.'))
    const w = view()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('Not in the list.')
    // out of the part that scrolls
    expect(w.find('.window-title + .refused + .window-body').exists()).toBe(true)
  })

  describe('ticks', () => {
    /** the buttons "Select all" and "Unselect all" */
    const all = (w: Wrapper) => w.findAllComponents(SelectAllButton)
    const disabled = (w: Wrapper) =>
      [...all(w).map((b) => b.element), w.get('button.to-buffer').element].map((b) => (b as HTMLButtonElement).disabled)

    it('ticks an item found by a click, and unticks it by a second one; nothing is ticked at first', async () => {
      const w = view()
      expect(ticked(w)).toEqual([])
      await tick(w, 1).trigger('click')
      expect(ticked(w)).toEqual(['Harlequin Crest'])
      expect(tick(w, 1).attributes('aria-pressed')).toBe('true')
      await tick(w, 1).trigger('click')
      expect(ticked(w)).toEqual([])
    })

    it('offers no tick on an item not found', () => {
      expect(entries(view()).map((e) => e.find('button.pick').exists())).toEqual([true, true, false])
    })

    it('ticks every item found, unticks everything, by the buttons at the end of the summary', async () => {
      const w = view()
      const labels = w.findAll('.summary + .select-actions button').map((b) => b.text())
      expect(labels).toEqual(['Select all', 'Unselect all'])
      expect(all(w).map((b) => b.attributes('title'))).toEqual([undefined, 'Untick every selected item'])
      expect(disabled(w)).toEqual([false, true, true])
      await all(w)[0].trigger('click')
      expect(ticked(w)).toEqual(['Venom Grip', 'Harlequin Crest'])
      expect(disabled(w)).toEqual([true, false, false])
      await all(w)[1].trigger('click')
      expect(ticked(w)).toEqual([])
    })

    it('leaves the links and the buttons of a row their role: none is in the tick, none ticks the row', async () => {
      vi.spyOn(api, 'addToBuffer').mockRejectedValue(new Error('Refused.'))
      vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Refused.'))
      const w = view()
      const row = entries(w)[0]
      expect(tick(w, 0).find('.owner-link, button').exists()).toBe(false)
      for (const control of ['.owner-link', '.buffer-toggle', 'button.remove']) await row.get(control).trigger('click')
      await flushPromises()
      expect(ticked(w)).toEqual([])
    })

    it('says beside the button what to do, then how many items go', async () => {
      const w = view()
      const help = () => w.get('.to-buffer-help').text()
      expect(help()).toBe('Click the items to put in the buffer.')
      await tick(w, 0).trigger('click')
      await tick(w, 1).trigger('click')
      expect(help()).toBe('Puts the 2 ticked items in the buffer of the Move sub-tab. The list does not change.')
      expect(w.get('button.to-buffer').text()).toBe('Put in the buffer (2)')
    })

    it('unticks everything when another list opens', async () => {
      const w = view()
      await tick(w, 0).trigger('click')
      favourites.lists = [list('Sets', [GRIP])]
      await flushPromises()
      expect(ticked(w)).toEqual([])
    })
  })

  it('puts the ticked items in the buffer by the module, without a toast', async () => {
    const buffered = { reference: 'ref|grip', name: 'Venom Grip', itemId: '1a2b3c4d' } as BufferedItem
    const toBuffer = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue({
      favourites: { lists: [list('Build', [GRIP])] },
      buffer: { entries: [buffered], removed: [], unverified: [] },
      added: ['Venom Grip'],
      alreadyInBuffer: [],
      notFound: [],
      firstCopyOnly: [],
    })
    const w = view()
    const put = w.get('.window-foot button.to-buffer')
    expect(put.text()).toBe('Put in the buffer')
    expect(put.classes()).not.toContain('ghost')
    const icon = put.getComponent(ButtonIcon)
    expect(icon.props('name')).toBe('buffer')
    expect(icon.element.parentElement).toBe(put.element)
    await tick(w, 0).trigger('click')
    await put.trigger('click')
    await flushPromises()
    expect(toBuffer).toHaveBeenCalledWith('Build', ['1a2b3c4d'])
    expect(ticked(w)).toEqual([])
    expect(moveBuffer.entries).toEqual([buffered])
    expect(entries(w)).toHaveLength(1)
    expect(w.get('.outcome').text()).toContain('Put in the buffer: Venom Grip.')
    expect(store.toasts).toEqual([])
  })

  describe('result of the sending', () => {
    const RESULT: FavouritesBufferResult = {
      favourites: VIEW,
      buffer: { entries: [], removed: [], unverified: [] },
      added: ['Venom Grip', 'Harlequin Crest'],
      alreadyInBuffer: ['Arachnid Mesh'],
      notFound: ['Bul-Kathos Wedding Band'],
      firstCopyOnly: ['Harlequin Crest'],
    }
    const outcome = (w: Wrapper) => w.findAll('.outcome p').map((p) => p.text())
    async function sent(w: Wrapper) {
      if (ticked(w).length === 0) await tick(w, 0).trigger('click')
      await w.get('button.to-buffer').trigger('click')
      await flushPromises()
    }

    it.each([
      [
        'en',
        [
          'Put in the buffer: Venom Grip, Harlequin Crest.',
          'Already in the buffer: Arachnid Mesh.',
          'Not found: Bul-Kathos Wedding Band.',
          'First copy only (duplicated identifier): Harlequin Crest.',
        ],
        'Not found: Bul-Kathos Wedding Band, Shako.',
        'Open Move',
      ],
      [
        'fr',
        [
          'Mis dans le tampon : Venom Grip, Harlequin Crest.',
          'Déjà dans le tampon : Arachnid Mesh.',
          'Introuvable : Bul-Kathos Wedding Band.',
          'Premier exemplaire seulement (identifiant en double) : Harlequin Crest.',
        ],
        'Introuvables : Bul-Kathos Wedding Band, Shako.',
        'Ouvrir Déplacer',
      ],
    ])('stays written above the foot, one line per outcome (%s)', async (language, lines, several, open) => {
      store.status = { language, itemLanguage: 'en' } as Status
      vi.spyOn(api, 'favouritesToBuffer')
        .mockResolvedValueOnce(RESULT)
        .mockResolvedValueOnce({
          ...RESULT,
          added: [],
          alreadyInBuffer: [],
          firstCopyOnly: [],
          notFound: [RING.name, 'Shako'],
        })
      const w = view()
      expect(w.find('.outcome').exists()).toBe(false)
      await sent(w)
      expect(outcome(w)).toEqual(lines)
      expect(w.find('.window-body + .outcome + .window-foot').exists()).toBe(true)
      expect(w.get('.outcome').attributes('role')).toBe('status')
      const button = w.get('.outcome button.open-move')
      expect(button.text()).toBe(open)
      expect(button.getComponent(ButtonIcon).props('name')).toBe('openScreen')
      await button.trigger('click')
      expect(w.getComponent(FavouriteEntries).emitted('openMove')).toHaveLength(1)
      await sent(w)
      expect(outcome(w)).toEqual([several])
    })

    it('goes with its cross, and with the next sending, even refused', async () => {
      vi.spyOn(api, 'favouritesToBuffer')
        .mockResolvedValueOnce(RESULT)
        .mockResolvedValueOnce(RESULT)
        .mockRejectedValueOnce(new Error('No favourite list is named Build.'))
      const w = view()
      await sent(w)
      const cross = w.get('.outcome button.close')
      expect(cross.classes()).toContain('ghost')
      expect(cross.attributes('title')).toBe('Close the message')
      await cross.trigger('click')
      expect(w.find('.outcome').exists()).toBe(false)
      await sent(w)
      expect(w.find('.outcome').exists()).toBe(true)
      await sent(w)
      expect(w.find('.outcome').exists()).toBe(false)
      expect(w.get('.refused').text()).toBe('No favourite list is named Build.')
      expect(ticked(w)).toEqual(['Venom Grip'])
    })

    it('goes when another list is opened, not when the lists are read again', async () => {
      vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(RESULT)
      const w = view()
      await sent(w)
      favourites.lists = [list('Build', [GRIP]), list('runes')]
      await flushPromises()
      expect(w.find('.outcome').exists()).toBe(true)
      favourites.lists = [list('runes')]
      await flushPromises()
      expect(w.find('.outcome').exists()).toBe(false)
      favourites.lists = VIEW.lists
      await flushPromises()
      expect(w.find('.outcome').exists()).toBe(false)
    })

    it.each([
      ['another list', [list('runes')]],
      ['no list', []],
    ])('is not written when %s is open at the time of the answer', async (_, after) => {
      let answer = (_: FavouritesBufferResult) => {}
      vi.spyOn(api, 'favouritesToBuffer').mockReturnValue(new Promise((resolve) => (answer = resolve)))
      const w = view()
      await sent(w)
      favourites.lists = after
      await flushPromises()
      answer({ ...RESULT, favourites: { lists: after } })
      await flushPromises()
      expect(w.find('.outcome').exists()).toBe(false)
    })
  })

  it('does not offer the buffer for a list none of whose items is found', async () => {
    favourites.lists = [list('Lost', [RING])]
    const w = view()
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
    expect(w.get('.to-buffer-help').text()).toBe('No item of this list is found in the saves.')
  })
})
