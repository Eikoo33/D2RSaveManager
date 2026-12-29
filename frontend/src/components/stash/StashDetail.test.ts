/** @module-tag component */
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BufferedItem, type FavouriteItem, type ItemRecord, type StashDetail } from '../../api'
import { clearPicks, isPicked, togglePick } from '../../selection'
import {
  bufferView,
  currentTab,
  groupTitles,
  ITEMS,
  listed,
  MODERN,
  openTab,
  rec,
  resetStashSheet,
  sheet,
  STASH,
  stashOf,
  tabLabels,
  tabPanel,
  text,
  type W,
} from '../../stashSheet.fixture'
import { store } from '../../store'
import FolderBadge from '../common/owner/FolderBadge.vue'

/** item of the buffer that has this id */
const buffered = (itemId: string, name: string) => ({ reference: `ref|${itemId}`, name, itemId }) as BufferedItem

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)

const tooltip = (w: W) => w.findComponent({ name: 'ItemTooltip' })
/** the items asked next stay unread until the function returned gives them */
function pendingRead() {
  let resolve!: (content: StashDetail) => void
  vi.mocked(api.stash).mockReturnValue(new Promise((r) => (resolve = r)))
  return (items: ItemRecord[]) => {
    resolve(stashOf(items))
    return flushPromises()
  }
}

describe('sheet of the shared stash', () => {
  let scrolled: Element[]

  beforeEach(() => {
    resetStashSheet(ITEMS)
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
  })

  describe('header', () => {
    it.each([
      ['en', 'Stash: 2,500,000'],
      ['fr', 'Coffre : 2 500 000'],
    ] as const)('shows the total gold of the stash in %s', async (language, said) => {
      const w = await sheet()
      store.status = { ...store.status!, language }
      await flushPromises()
      expect(text(w.get('header .gold-line').text())).toBe(said)
    })

    it.each([
      ['en', 1, '1 tab · 1 item'],
      ['fr', 1, '1 onglet · 1 objet'],
      ['fr', 0, '0 onglet · 0 objet'],
    ] as const)('agrees the summary in %s for %i', async (language, n, said) => {
      const w = await sheet({ ...MODERN, tabCount: n, itemCount: n })
      store.status = { ...store.status!, language }
      await flushPromises()
      expect(text(w.get('header .sub').text())).toBe(said)
    })

    it('shows the name, the summary and, on a short line, the date of change, the file in its tooltip', async () => {
      const w = await sheet({ ...MODERN, lastModified: Date.UTC(2026, 11, 19, 12) })
      expect(w.get('header h2').text()).toBe('Softcore')
      expect(text(w.get('header .sub').text())).toBe('5 tabs · 14 items')
      expect(w.get('.files').text()).toMatch(/^modified 12\/19\/2026/)
      expect(w.get('.files').attributes('title')).toBe('SharedStashSoftCoreV2.d2i')
      expect(w.get('header').text()).not.toContain('SharedStashSoftCoreV2.d2i')
      expect(w.find('.partial').exists()).toBe(false)
    })

    it('has no cross: another place is chosen in the locations', async () => {
      const w = await sheet()
      expect(w.find('header button').exists()).toBe(false)
    })

    it('tells a partial reading', async () => {
      const w = await sheet({ ...MODERN, error: 'fin de fichier' })
      expect(w.findComponent(FolderBadge).exists()).toBe(false)
      expect(w.get('p.partial.error-text').text()).toBe('⚠ Partial read: fin de fichier')
    })
  })

  describe('tabs', () => {
    it('opens on the Overview, then has a tab for the items and one per kind of stack, with their counts', async () => {
      const w = await sheet()
      expect(tabLabels(w)).toEqual(['Overview 3', 'Items 3', 'Runes 2', 'Gems 4', 'Materials 5'])
      expect(currentTab(w)).toBe('Overview 3')
    })

    it('in French', async () => {
      const w = await sheet()
      store.status = { ...store.status!, language: 'fr' }
      await flushPromises()
      expect(tabLabels(w)).toEqual(["Vue d'ensemble 3", 'Objets 3', 'Runes 2', 'Gemmes 4', 'Matériaux 5'])
    })

    it('has no Runes, Gems nor Materials in a stash without the tab of the materials', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf(ITEMS.slice(0, 3)))
      expect(tabLabels(await sheet(STASH))).toEqual(['Overview 3', 'Items 3'])
    })

    it('counts nothing while the stash is not read', async () => {
      const read = pendingRead()
      const w = await sheet()
      expect(tabLabels(w)).toEqual(['Overview', 'Items', 'Runes', 'Gems', 'Materials'])
      await read(ITEMS)
      expect(tabLabels(w)[1]).toBe('Items 3')
    })

    it('shows one panel at a time', async () => {
      const w = await sheet()
      for (const [tab, name] of [
        ['Overview', 'StashGrids'],
        ['Items', 'SheetItems'],
        ['Runes', 'StashStacks'],
        ['Gems', 'StashStacks'],
        ['Materials', 'StashStacks'],
      ]) {
        await openTab(w, tab)
        expect(w.findAll('[role="tabpanel"]'), tab).toHaveLength(1)
        expect(w.findComponent({ name }).exists(), tab).toBe(true)
      }
    })

    it('gives each kind of stack its own tab', async () => {
      const w = await sheet()
      const stacks = () => w.findAll('.stack-name').map((s) => s.text())
      await openTab(w, 'Runes')
      expect(stacks()).toEqual(['El Rune', 'Lem Rune'])
      await openTab(w, 'Gems')
      expect(stacks()).toEqual(['Flawless Amethyst', 'Perfect Amethyst', 'Chipped Topaz', 'Perfect Skull'])
    })

    it('goes back to the Overview, nothing chosen, when the stash changes, not when it is read again', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items 3')
      expect(tooltip(w).exists()).toBe(true)
      vi.mocked(api.stash).mockResolvedValue(stashOf([rec('Lance', 'stash-tab-1', {}, { ownerId: '/Other.d2i' })]))
      await w.setProps({ stash: { ...MODERN, id: '/Other.d2i' } })
      await flushPromises()
      expect(currentTab(w)).toBe('Overview 1')
      expect(tooltip(w).exists()).toBe(false)
    })

    it('keeps the text of the filter from one tab to the next', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.get('input.filter').setValue('perfect')
      await openTab(w, 'Gems')
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('perfect')
      expect(w.findAll('.stack-name').map((s) => s.text())).toEqual(['Perfect Amethyst', 'Perfect Skull'])
      await w.get('input.filter').setValue('shako')
      await openTab(w, 'Items')
      expect(listed(w)).toEqual(['Shako'])
    })
  })

  describe('Overview', () => {
    const grids = (w: W) => w.findAllComponents({ name: 'ItemGrid' })
    const drawn = (w: W) => grids(w).map((g) => (g.props('items') as ItemRecord[]).map((r) => r.id))

    it('shows the grids of the normal tabs together, empty ones included, their items fixed', async () => {
      const w = await sheet()
      expect(w.findAll('.panel-title').map((title) => text(title.text()))).toEqual([
        'Tab 1 (3) 97 free',
        'Tab 2 (0) 100 free',
      ])
      expect(drawn(w)).toEqual([['Shako', 'Épée', 'Clé'], []])
      expect(grids(w).map((g) => g.props('movable'))).toEqual([false, false])
    })

    it('chooses the clicked item, chosen too in the Items tab', async () => {
      const w = await sheet()
      grids(w)[0].vm.$emit('select', ITEMS[1])
      await flushPromises()
      expect(grids(w)[0].props('selectedId')).toBe('Épée')
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Épée')
    })

    it('draws the hidden items in the grid of their tab, out of the list and of the counts', async () => {
      const tome = rec('Tome of Town Portal', 'stash-tab-2', {}, { x: 4, y: 5 })
      const tomeCell = { location: 'stash-tab-2', x: 4, y: 5, width: 1, height: 2 }
      // hidden cell without a served item: given to the grid, which hatches it
      const unserved = { location: 'stash-tab-1', x: 0, y: 9, width: 1, height: 1 }
      vi.mocked(api.stash).mockResolvedValue({ items: ITEMS, hiddenCells: [tomeCell, unserved], hiddenItems: [tome] })
      const w = await sheet()
      expect(drawn(w)[1]).toEqual(['Tome of Town Portal'])
      expect(grids(w).map((g) => g.props('hidden'))).toEqual([[unserved], []])
      expect(tabLabels(w)[0]).toBe('Overview 3')
      // a hidden item can be chosen, and stays so when the stash is read again
      grids(w)[1].vm.$emit('select', tome)
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(grids(w)[1].props('selectedId')).toBe('Tome of Town Portal')
      await openTab(w, 'Items')
      expect(listed(w)).not.toContain('Tome of Town Portal')
    })
  })

  describe('item card, floating beside the grids of the Overview', () => {
    const LOST = rec('Lost', 'stash-unknown')
    /** what a browser would measure: the first grid with room on its right, the second one without */
    function rect(this: Element) {
      if (this.matches('.card-column')) return new DOMRect(0, 0, 300, 400)
      if (this.matches('.subtabs')) return new DOMRect(540, 220, 860, 40)
      if (this.matches('.body')) return new DOMRect(540, 260, 860, 600)
      if (this.matches('[role="tabpanel"]')) return new DOMRect(540, 260, 500, 600)
      if (this.matches('.grid')) {
        const first = this === document.querySelector('.grid')
        return new DOMRect(first ? 540 : 880, 350, 280, 280)
      }
      return new DOMRect()
    }
    const RING = rec('Ring', 'stash-tab-2', {}, { x: 5, y: 5 })

    beforeEach(() => {
      vi.stubGlobal('innerWidth', 1440)
      vi.stubGlobal('innerHeight', 900)
      vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(rect)
      vi.mocked(api.stash).mockResolvedValue(stashOf([...ITEMS, RING, LOST]))
    })
    afterEach(() => {
      vi.mocked(Element.prototype.getBoundingClientRect).mockRestore()
      vi.unstubAllGlobals()
      document.body.replaceChildren()
    })

    const overview = () => sheet(MODERN, 'Overview', { attachTo: document.body, real: ['ItemGrid'] })
    const tile = (w: W, name: string) => w.get<HTMLElement>(`.tile[title="${name}"]`)
    const cards = (w: W) => w.findAll<HTMLElement>('.body > .item-cards > .item-card')
    const shown = (w: W) => w.findAllComponents({ name: 'ItemTooltip' }).map((c) => c.props('item').name)
    const place = (w: W) => {
      const { left, top } = cards(w)[0].element.style
      return { left, top }
    }
    const pin = (w: W) => w.getComponent({ name: 'ItemCardColumn' }).vm.$emit('pin')

    it('opens 10 px beside the grid of the item, with its owner and its place', async () => {
      const w = await overview()
      expect(cards(w)).toHaveLength(0)
      await tile(w, 'Shako').trigger('click')
      expect(place(w)).toEqual({ left: '290px', top: '90px' })
      expect(cards(w)[0].classes()).toContain('floating')
      expect(w.get('.where').text()).toContain('Tab 1')
      // no room on the right of the second grid
      await tile(w, 'Ring').trigger('click')
      expect(shown(w)).toEqual(['Ring'])
      expect(place(w)).toEqual({ left: '30px', top: '90px' })
    })

    it('opens beside the whole tab for an item that no grid draws, chosen in the Items tab', async () => {
      const w = await overview()
      await openTab(w, 'Items')
      await w.findAll('.list .item').find((row) => row.text().includes('Lost'))!.trigger('click')
      await openTab(w, 'Overview')
      expect(shown(w)).toEqual(['Lost'])
      expect(place(w)).toEqual({ left: '510px', top: '0px' })
    })

    it('stays when pinned, beside the card of the next item, and when the stash is read again', async () => {
      const w = await overview()
      await tile(w, 'Shako').trigger('click')
      pin(w)
      await tile(w, 'Ring').trigger('click')
      expect(shown(w)).toEqual(['Shako', 'Ring'])
      vi.mocked(api.stash).mockResolvedValue(stashOf(ITEMS))
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(shown(w)).toEqual(['Shako'])
    })

    it('gives way to the docked card on the Items tab, whose cross closes it', async () => {
      const w = await overview()
      await tile(w, 'Shako').trigger('click')
      await openTab(w, 'Items')
      expect(cards(w)).toHaveLength(0)
      expect(shown(w)).toEqual(['Shako'])
      await w.get('.where button.close').trigger('click')
      expect(shown(w)).toEqual([])
      await openTab(w, 'Overview')
      expect(cards(w)).toHaveLength(0)
    })

    it('shows the last pinned card on the Items tab again, once left after its cross', async () => {
      const w = await overview()
      await tile(w, 'Shako').trigger('click')
      pin(w)
      await tile(w, 'Ring').trigger('click')
      await openTab(w, 'Items')
      await w.get('.where button.close').trigger('click')
      expect(shown(w)).toEqual([])
      await openTab(w, 'Overview')
      expect(shown(w)).toEqual(['Shako'])
      await openTab(w, 'Items')
      expect(shown(w)).toEqual(['Shako'])
    })
  })

  describe('scrolling', () => {
    it('scrolls as a whole on the Overview; the lists scroll apart in the height left by the header', async () => {
      const w = await sheet()
      expect(w.get('section.detail').classes()).toContain('scroll')
      expect(w.get('.body').classes()).not.toContain('own-scroll')
      for (const tab of ['Items', 'Runes']) {
        await openTab(w, tab)
        expect(w.get('.body').classes(), tab).toContain('own-scroll')
        expect(w.get('.list').classes(), tab).toContain('scroll')
      }
    })
  })

  describe('loading', () => {
    it('reads the items of the stash', async () => {
      await sheet()
      expect(api.stash).toHaveBeenCalledWith('/SharedStashSoftCoreV2.d2i')
    })

    it('shows "Loading…" during the first reading, in each list', async () => {
      pendingRead()
      const w = await sheet(MODERN, 'Items')
      expect(w.get('.list .empty').text()).toBe('Loading…')
      await openTab(w, 'Runes')
      expect(w.get('.list .empty').text()).toBe('Loading…')
    })

    it('shows "No items" for an empty stash', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf([]))
      const w = await sheet(MODERN, 'Items')
      expect(w.get('.list .empty').text()).toBe('No items')
    })

    it('shows the error of the reading', async () => {
      vi.mocked(api.stash).mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      await sheet()
      expect(store.toasts.map((t) => t.text)).toEqual(['introuvable'])
    })

    it('keeps the list during a new reading, and the chosen item if it is still there', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.findAll('.list .item')[1].trigger('click')
      const read = pendingRead()
      await w.setProps({ stash: { ...MODERN } })
      expect(w.find('.list .empty').exists()).toBe(false)
      await read([...ITEMS])
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Épée' })
    })

    it('closes the card of the item that is no longer in the stash', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.findAll('.list .item')[1].trigger('click')
      vi.mocked(api.stash).mockResolvedValue(stashOf(ITEMS.filter((r) => r.id !== 'Épée')))
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(tooltip(w).exists()).toBe(false)
    })
  })

  describe('list of the Items tab', () => {
    it('describes each item: name, quantity of a stack, base when not the name, else category', async () => {
      const w = await sheet(MODERN, 'Items')
      expect(groupTitles(w)).toEqual(['Tab 1 (3)'])
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Clé ×5'])
      expect(w.findAll('.list .item .item-text .small').map((s) => text(s.text()))).toEqual([
        'Helm',
        'Long Sword',
        'Misc',
      ])
      expect(w.get('.list .item .item-text > span').classes()).toContain('q-unique')
    })

    it('does not tell the quantity of a stack of one item', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf([rec('Clé', 'stash-tab-1', { quantity: 1 })]))
      expect(listed(await sheet(MODERN, 'Items'))).toEqual(['Clé'])
    })

    it('writes the place of each item in its tab', async () => {
      const w = await sheet(MODERN, 'Items')
      expect(w.findAll('.list .item .place').map((p) => p.text())).toEqual([
        'column 1, row 1',
        'column 4, row 2',
        'column 10, row 10',
      ])
    })

    it('groups the items by tab, in the order of their numbers, those of an unknown place at the end', async () => {
      const elsewhere = (id: string, location: string, locationLabel: string) =>
        rec(id, location, {}, { locationLabel })
      vi.mocked(api.stash).mockResolvedValue(
        stashOf([
          elsewhere('Mystère', 'stash-odd', 'Odd'),
          elsewhere('Bâton', 'stash-tab-10', 'Tab 10'),
          rec('Bague', 'stash-tab-2'),
          ...ITEMS,
          elsewhere('Énigme', 'stash-x7', 'Other 7'),
        ]),
      )
      const w = await sheet(MODERN, 'Items')
      expect(groupTitles(w)).toEqual(['Tab 1 (3)', 'Tab 2 (1)', 'Tab 10 (1)', 'Odd (1)', 'Other 7 (1)'])
      expect(tabLabels(w)[1]).toBe('Items 7')
    })

    it('docks the card of the clicked item at the right of the list, with its owner and its place', async () => {
      const w = await sheet(MODERN, 'Items')
      expect(tabPanel(w).classes()).toContain('card-beside')
      expect([...tabPanel(w).element.children].map((e) => e.classList[0])).toEqual(['filtered-list'])
      await w.findAll('.list .item')[1].trigger('click')
      expect([...tabPanel(w).element.children].map((e) => e.classList[0])).toEqual(['filtered-list', 'card-column'])
      expect(w.get('.list .item.sel').text()).toContain('Épée')
      expect(w.get('.card-column .where').text()).toContain('Location: Tab 1')
      expect(w.find('.card-column .where .owner-portrait').exists()).toBe(true)
      for (const name of ['ItemTooltip', 'SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('item')).toMatchObject({ name: 'Épée' })
    })

    it('closes the card with its cross', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.findAll('.list .item')[1].trigger('click')
      await w.get('.card-column button.close').trigger('click')
      expect(tooltip(w).exists()).toBe(false)
      expect(w.find('.list .item.sel').exists()).toBe(false)
    })

    it('goes from one tab of the stash to the next with the arrows, from the filter too', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf([rec('Shako', 'stash-tab-1'), rec('Bague', 'stash-tab-2')]))
      const w = await sheet(MODERN, 'Items')
      for (const name of ['Shako', 'Bague', 'Bague']) {
        await w.get('input.filter').trigger('keydown', { key: 'ArrowDown' })
        expect(tooltip(w).props('item').name).toBe(name)
      }
      expect(scrolled.at(-1)).toBe(w.get('.list .item.sel').element)
    })
  })

  describe('folded groups', () => {
    const TWO_TABS = [...ITEMS, rec('Bague', 'stash-tab-2')]
    const groupButton = (w: W, label: string) =>
      w.findAll('.list button.group-title').find((b) => text(b.text()).startsWith(label + ' '))!
    const FOLDED = 'd2r.collapsedGroups.stash'
    beforeEach(() => {
      vi.mocked(api.stash).mockResolvedValue(stashOf(TWO_TABS))
    })

    it('folds no group by default; a click folds one, remembered apart from the character sheet', async () => {
      const w = await sheet(MODERN, 'Items')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Clé ×5', 'Bague'])
      await groupButton(w, 'Tab 1').trigger('click')
      expect(listed(w)).toEqual(['Bague'])
      expect(JSON.parse(localStorage.getItem(FOLDED)!)).toEqual(['stash-tab-1'])
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('goes on with the arrows from the tab whose title was clicked, nothing chosen', async () => {
      const w = await sheet(MODERN, 'Items')
      await groupButton(w, 'Tab 2').trigger('click')
      await w.get('.list').trigger('keydown', { key: 'ArrowUp' })
      expect(tooltip(w).props('item').name).toBe('Clé')
    })

    it('goes on with the arrows from the folded tab that holds the chosen item', async () => {
      const w = await sheet(MODERN, 'Items')
      await w.findAll('.list .item')[3].trigger('click')
      await groupButton(w, 'Tab 2').trigger('click')
      await w.get('.list').trigger('keydown', { key: 'ArrowUp' })
      expect(tooltip(w).props('item').name).toBe('Clé')
    })

    it('takes the remembered groups again, and unfolds every group during a search', async () => {
      localStorage.setItem(FOLDED, JSON.stringify(['stash-tab-1']))
      const w = await sheet(MODERN, 'Items')
      expect(listed(w)).toEqual(['Bague'])
      await w.get('input.filter').setValue('epee')
      expect(listed(w)).toEqual(['Épée'])
    })

    it('unfolds the group of the item asked by another screen, not remembered, forgotten with the stash', async () => {
      localStorage.setItem(FOLDED, JSON.stringify(['stash-tab-1']))
      const w = await sheet(MODERN, 'Items')
      await w.setProps({ focus: { itemId: 'Clé', seq: 1 } })
      await flushPromises()
      expect(listed(w)).toContain('Clé ×5')
      expect(JSON.parse(localStorage.getItem(FOLDED)!)).toEqual(['stash-tab-1'])
      await w.setProps({ stash: { ...MODERN, id: '/Other.d2i' } })
      await flushPromises()
      await openTab(w, 'Items')
      expect(listed(w)).toEqual(['Bague'])
    })
  })

  describe('item asked by another screen', () => {
    it('is chosen in the Items tab, the filter cleared, and brought into view', async () => {
      const w = await sheet(MODERN, 'Runes')
      await w.get('input.filter').setValue('Shako')
      await w.setProps({ focus: { itemId: 'Clé', seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items 3')
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('')
      expect(w.get('.list .item.sel').text()).toContain('Clé')
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
    })

    it.each([
      ['El Rune', 'Runes 2'],
      ['Chipped Topaz', 'Gems 4'],
      ['Alpha', 'Materials 5'],
    ])('opens the tab of the stack %s, which cannot be chosen', async (itemId, tab) => {
      const w = await sheet()
      await w.setProps({ focus: { itemId, seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe(tab)
      expect(tooltip(w).exists()).toBe(false)
      expect(scrolled).toEqual([])
    })

    it('waits for the reading of another stash to choose it', async () => {
      const w = await sheet()
      const read = pendingRead()
      await w.setProps({ stash: { ...MODERN, id: '/Other.d2i' }, focus: { itemId: 'Épée', seq: 1 } })
      expect(currentTab(w)).toBe('Overview 3')
      await read([...ITEMS])
      expect(w.get('.list .item.sel').text()).toContain('Épée')
    })

    it('ignores an absent item and a request already handled', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'absent', seq: 1 } })
      expect(currentTab(w)).toBe('Overview 3')
      await w.setProps({ focus: { itemId: 'Épée', seq: 2 } })
      await flushPromises()
      await w.findAll('.list .item')[0].trigger('click')
      for (const focus of [{ itemId: 'Épée', seq: 2 }, null]) {
        await w.setProps({ focus })
        expect(w.get('.list .item.sel').text()).toContain('Shako')
      }
    })
  })
})

describe('choice of the items to move, on the shared stash', () => {
  /** item of the API, of the MODERN stash */
  const owned = (id: string, name: string, location: string, label: string, item: Partial<ItemRecord['item']> = {}) =>
    rec(name, location, item, { id, locationLabel: label })
  const STASH_ITEMS = [
    owned('/Shared#1', 'Shako', 'stash-tab-1', 'Tab 1'),
    owned('/Shared#2', 'Épée', 'stash-tab-1', 'Tab 1'),
    owned('/Shared#3', 'Lance', 'stash-tab-2', 'Tab 2'),
    owned('/Shared#4', 'El Rune', 'stash-runes', 'Runes', { code: 'r01', quantity: 3 }),
  ]

  beforeEach(() => resetStashSheet(STASH_ITEMS))
  afterEach(clearPicks)

  const items = () => sheet(MODERN, 'Items')
  const row = (w: W, name: string) => w.findAll('.list .row').find((r) => r.find('.item-text').text().startsWith(name))
  const box = (w: W, name: string) => row(w, name)?.find('input[type="checkbox"]')
  const bar = (w: W) => w.find('.move-selection')

  it('no longer offers the buffer in the selection bar', async () => {
    const w = await items()
    expect(box(w, 'Shako')?.exists()).toBe(true)
    await box(w, 'Shako')!.trigger('click')
    expect(bar(w).findAll('button').map((b) => b.text())).not.toContain('Put in the buffer')
  })

  it('offers a checkbox for the items of the normal tabs, not for the stacks of Runes', async () => {
    const w = await items()
    for (const name of ['Shako', 'Épée', 'Lance']) {
      expect(box(w, name)?.exists(), name).toBe(true)
      expect(box(w, name)!.attributes('aria-label')).toBe('Select for moving')
    }
    await openTab(w, 'Runes')
    expect(w.find('.stacks').exists()).toBe(true)
    expect(w.find('.stacks input[type="checkbox"]').exists()).toBe(false)
  })

  it('picks and marks the item when its box is ticked, without changing the item shown', async () => {
    const w = await items()
    expect(box(w, 'Shako')?.exists()).toBe(true)

    await box(w, 'Shako')!.trigger('click')

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect((box(w, 'Shako')!.element as HTMLInputElement).checked).toBe(true)
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(false)
    expect(w.find('.item.sel').exists()).toBe(false)
  })

  describe('checkboxes shown on hover', () => {
    const list = (w: W) => w.get('.list')

    it('keeps each box in place and reachable with the keyboard, with the classes of the hover', async () => {
      const w = await items()
      expect(box(w, 'Shako')?.exists()).toBe(true)
      expect(row(w, 'Shako')!.classes()).toContain('hover-check-host')
      expect(box(w, 'Shako')!.classes()).toContain('hover-check')
      expect(box(w, 'Shako')!.attributes('tabindex')).toBeUndefined()
      expect((box(w, 'Shako')!.element as HTMLInputElement).disabled).toBe(false)
    })

    it('shows every box as soon as an item of the list is ticked, no longer when none is', async () => {
      const w = await items()
      expect(list(w).classes()).not.toContain('checking')

      await box(w, 'Shako')!.trigger('click')
      expect(list(w).classes()).toContain('checking')

      await box(w, 'Shako')!.trigger('click')
      expect(list(w).classes()).not.toContain('checking')
    })

    it('does not show the boxes for an item ticked elsewhere than in this stash', async () => {
      togglePick({ ...STASH_ITEMS[0], id: '/Other#1', ownerId: '/Other' })
      const w = await items()
      expect(list(w).classes()).not.toContain('checking')
    })

    it('Ctrl+click on the row ticks then unticks the item, without changing the item shown', async () => {
      const w = await items()
      await row(w, 'Shako')!.get('button.item').trigger('click', { ctrlKey: true })

      expect(bar(w).find('.count').text()).toBe('1 item selected')
      expect((box(w, 'Shako')!.element as HTMLInputElement).checked).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)

      await row(w, 'Shako')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('a simple click on the row shows the item, without picking it', async () => {
      const w = await items()
      await row(w, 'Shako')!.get('button.item').trigger('click')
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })
  })

  it('keeps the bar of the selection above the tab shown, whatever it is', async () => {
    const w = await items()
    await box(w, 'Shako')!.trigger('click')
    for (const tab of ['Overview', 'Runes', 'Items']) {
      await openTab(w, tab)
      expect(bar(w).find('.count').text(), tab).toBe('1 item selected')
      expect(bar(w).element.nextElementSibling, tab).toBe(tabPanel(w).element)
    }
    expect((box(w, 'Shako')!.element as HTMLInputElement).checked).toBe(true)
  })

  it('keeps after a new reading the hidden item picked in the Transfer tab', async () => {
    const tome = owned('/Shared#5', 'Tome of Town Portal', 'stash-tab-2', 'Tab 2')
    vi.mocked(api.stash).mockResolvedValue({ items: STASH_ITEMS, hiddenCells: [], hiddenItems: [tome] })
    togglePick(tome)

    await items()

    expect(isPicked(tome.id)).toBe(true)
  })

  it('empties the selection after a new reading where a picked item is gone', async () => {
    const w = await items()
    expect(box(w, 'Lance')?.exists()).toBe(true)
    await box(w, 'Lance')!.trigger('click')

    vi.mocked(api.stash).mockResolvedValue(stashOf(STASH_ITEMS.filter((r) => r.id !== '/Shared#3')))
    await w.setProps({ stash: { ...MODERN } })
    await flushPromises()

    expect(bar(w).exists()).toBe(false)
  })

  it('marks with an orange "⧉", after its name, the item with a duplicated game identifier, and only it', async () => {
    const list = STASH_ITEMS.map((r) => ({ ...r, duplicateId: r.id === '/Shared#2' }))
    vi.mocked(api.stash).mockResolvedValue(stashOf(list))
    const w = await items()
    expect(row(w, 'Épée')!.find('.item-text .duplicate-mark').exists()).toBe(true)
    expect(w.findAll('.list .duplicate-mark')).toHaveLength(1)
  })

  it('does not offer the buffer to a compact item (rune, gem…), but keeps its checkbox', async () => {
    const list = STASH_ITEMS.map((r) => ({ ...r, compact: r.id === '/Shared#3' }))
    vi.mocked(api.stash).mockResolvedValue(stashOf(list))
    const w = await items()
    expect(row(w, 'Lance')!.find('button.buffer-toggle').exists()).toBe(false)
    expect(row(w, 'Lance')!.find('input[type="checkbox"]').exists()).toBe(true)
    expect(row(w, 'Shako')!.find('button.buffer-toggle').exists()).toBe(true)
  })

  describe('buffer, from the row of each item', () => {
    const toggle = (w: W, name: string) => row(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => row(w, name)?.find('.item-text .buffer-mark')

    it('offers a button for each item of the normal tabs, not for the stacks of Runes', async () => {
      const w = await items()
      for (const name of ['Shako', 'Épée', 'Lance']) {
        expect(toggle(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.attributes('aria-label'), name).toBe('Put in the buffer')
      }
      await openTab(w, 'Runes')
      expect(w.find('.stacks button').exists()).toBe(false)
    })

    it('puts the item in the buffer, confirms it and marks it next to its name, the item shown unchanged', async () => {
      const add = vi
        .spyOn(api, 'addToBuffer')
        .mockResolvedValue(bufferView({ entries: [buffered('/Shared#2', 'Épée')] }))
      const w = await items()
      await toggle(w, 'Épée')!.trigger('click')
      await flushPromises()
      expect(add).toHaveBeenCalledWith('/Shared#2')
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Épée put in the buffer']])
      expect(mark(w, 'Épée')!.attributes('title')).toBe('In the buffer')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('removes from the buffer, by its reference, the item that is in it', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await items()
      await toggle(w, 'Shako')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|/Shared#1')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
    })

    it('reads the buffer when the stash opens, and again when the saves change', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const w = await items()
      expect(api.buffer).toHaveBeenCalledOnce()
      expect(mark(w, 'Shako')!.exists()).toBe(true)

      vi.mocked(api.buffer).mockResolvedValue(bufferView())
      store.revision++
      await flushPromises()
      expect(mark(w, 'Shako')!.exists()).toBe(false)
      w.unmount()
    })
  })

  describe('favourites, from the row of each item', () => {
    /** item of a list, held by these items of the sheet */
    const entry = (id: string, ...copies: string[]) =>
      ({ id, copies: copies.map((c) => ({ id: c })) }) as unknown as FavouriteItem
    const LISTS = {
      lists: [
        { name: 'Build', entries: [entry('0000aaaa', '/Shared#1')] },
        { name: 'Runes', entries: [] },
      ],
    }
    const buttons = (w: W, name: string) => row(w, name)!.find('.favourite-buttons')

    beforeEach(() => {
      vi.mocked(api.favourites).mockResolvedValue(LISTS)
      Element.prototype.scrollIntoView = () => {}
    })

    it('shows a star at the end of each row, after the buffer: a golden ★ when the item is in a list', async () => {
      const w = await items()
      // a single reading, although the sheet and its selection bar both follow them
      expect(api.favourites).toHaveBeenCalledOnce()
      const last = row(w, 'Shako')!.element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Shako').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Épée').find('.star').attributes('title')).toBe('Add to a favourite list')
    })

    it('marks with a golden ★, after the mark of the buffer, the name of an item of a list, and only it', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const w = await items()
      const mark = row(w, 'Shako')!.get('.item-text .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(row(w, 'Épée')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('disables it on a compact item', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf(STASH_ITEMS.map((r) => ({ ...r, compact: r.id === '/Shared#3' }))))
      const w = await items()
      expect(buttons(w, 'Lance').find('.star').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Shako').find('.star').attributes('disabled')).toBeUndefined()
    })

    it('opens the menu of the lists, without selecting the item', async () => {
      const w = await items()
      await buttons(w, 'Shako').find('.star').trigger('click')
      expect(buttons(w, 'Shako').find('[role="menu"]').exists()).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('adds the item to the ticked list', async () => {
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await items()
      await buttons(w, 'Épée').find('.star').trigger('click')
      await buttons(w, 'Épée').findAll('.menu input[type="checkbox"]')[1].setValue(true)
      await flushPromises()
      expect(add).toHaveBeenCalledWith('Runes', '/Shared#2')
    })

    it('creates a list and adds the item to it', async () => {
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await items()
      await buttons(w, 'Épée').find('.star').trigger('click')
      await buttons(w, 'Épée').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Épée').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', '/Shared#2')
    })
  })
})
