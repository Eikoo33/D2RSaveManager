/** @module-tag component */
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type ItemRecord, type Status } from '../../api'
import {
  ITEMS,
  MODERN,
  openTab,
  rec,
  resetStashSheet,
  sheet,
  stashOf,
  tabPanel,
  text,
  type W,
} from '../../stashSheet.fixture'
import { store } from '../../store'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)

const RING = rec('Ring', 'stash-tab-2', { properties: ['+10% Enhanced Damage'] }, { x: 5, y: 5 })
const filterField = (w: W) => tabPanel(w).get<HTMLInputElement>('input[type="search"]')
async function type(w: W, words: string) {
  await filterField(w).setValue(words)
}
/** items dimmed in the grids */
const dimmed = (w: W) => w.findAllComponents({ name: 'ItemGrid' })[0].props('dimmed')
const said = (w: W) => tabPanel(w).findAll('.filter-line .help-line').map((p) => text(p.text()))

describe('Overview of a shared stash', () => {
  beforeEach(() => resetStashSheet([...ITEMS, RING]))

  describe('filter', () => {
    it('dims the tiles that do not match, hidden items included; the text is the one of the Items tab', async () => {
      const tome = rec('Tome', 'stash-tab-2', {}, { x: 4, y: 5 })
      vi.mocked(api.stash).mockResolvedValue({ ...stashOf([...ITEMS, RING]), hiddenItems: [tome] })
      const w = await sheet()
      expect(filterField(w).attributes('placeholder')).toBe('Filter items…')
      expect(dimmed(w)).toEqual([])
      await type(w, 'shako')
      expect(dimmed(w)).toEqual(['Épée', 'Clé', 'Ring', 'Tome'])
      await openTab(w, 'Items')
      expect(filterField(w).element.value).toBe('shako')
    })

    it('says how many items are found and in which tabs, in their order', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf([RING, ...ITEMS]))
      const w = await sheet()
      expect(said(w)).toEqual([])
      await type(w, 'enhanced damage')
      expect(said(w)).toEqual(['2 items found: Tab 1, Tab 2. The others are dimmed.'])
      await type(w, 'shako')
      expect(said(w)).toEqual(['1 item found: Tab 1. The others are dimmed.'])
    })

    it('in French', async () => {
      store.status = { language: 'fr' } as Status
      const w = await sheet(MODERN, "Vue d'ensemble")
      await type(w, 'enhanced damage')
      expect(said(w)).toEqual(['2 objets trouvés : Tab 1, Tab 2. Les autres sont estompés.'])
      await type(w, 'shako')
      expect(said(w)).toEqual(['1 objet trouvé : Tab 1. Les autres sont estompés.'])
    })

    it('says that nothing matches, but not before the stash is read', async () => {
      let give!: (items: ItemRecord[]) => void
      vi.mocked(api.stash).mockReturnValue(new Promise((r) => (give = (items) => r(stashOf(items)))))
      const w = await sheet()
      await type(w, 'nothing like this')
      expect(said(w)).toEqual([])
      give(ITEMS)
      await flushPromises()
      expect(said(w)).toEqual(['No items'])
    })
  })

  it('explains the marks of the tiles between the filter and the grids, without the unmet requirements', async () => {
    const w = await sheet()
    const parts = [...tabPanel(w).element.children].map((e) => e.classList[0])
    expect(parts).toEqual(['filter-line', 'legend-row', 'stash-grids'])
    const legend = text(w.get('.legend-row').text())
    expect(legend).toMatch(/^Legend/)
    expect(legend).not.toContain('Requirements')
  })
})
