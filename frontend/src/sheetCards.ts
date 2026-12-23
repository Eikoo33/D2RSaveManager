import { computed, ref, type Ref } from 'vue'
import type { ItemRecord } from './api'
import { useFloatingCards } from './floatingCards'
import { rereadItem } from './rereadItem'

/**
 * Item cards of a sheet, of a character or of a shared stash, over `useFloatingCards`: floating on the tabs that draw
 * the items, beside the grid or the doll that holds their item, otherwise beside the whole layout (an item that it does
 * not draw: belt, weapon set not shown, unknown place…), or beside the tab when it has no layout (Character and
 * Mercenary tabs of a mule); docked beside the list on the Items tab, for the chosen item only.
 * `body` places the floating cards and holds the tabs; they never open above `bar`, the bar of the tabs.
 */
export function useSheetCards(body: Ref<HTMLElement | null>, bar: Ref<HTMLElement | null>) {
  const { cards, front, open, close, hold, refresh, bind } = useFloatingCards<ItemRecord>({
    origin: () => body.value!,
    bar: () => bar.value!,
    opener: (id) => [...body.value!.querySelectorAll<HTMLElement>('.tile')].find((tile) => tile.dataset.itemId === id),
    anchor: (tile) =>
      tile?.closest('.grid') ??
      body.value!.querySelector('.layout-panels') ??
      body.value!.querySelector('[role="tabpanel"]')!,
    // a tile or a link opens a card; a tab of the sheet keeps the chosen item, which every tab shares
    keep: '.tile, .link, .subtabs',
  })
  /** the docked card was closed by its cross: the Items tab shows none, not even another pinned one, until a choice */
  const undocked = ref(false)
  /** chosen item, shared by every tab: the one of the card focused last. Choosing an item opens its card */
  const selected = computed<ItemRecord | null, ItemRecord>({
    get: () => (undocked.value ? null : front.value && front.value.item),
    set: (item) => {
      undocked.value = false
      open(item)
    },
  })

  return {
    cards,
    selected,
    /** cross of the docked card: closes the card of its item, pinned or not */
    closeDocked() {
      close(front.value!)
      undocked.value = true
    },
    /** another tab is shown: the item of the card in front is the chosen one again */
    tabChanged() {
      undocked.value = false
    },
    /** before a new reading of the items that takes the floating cards away */
    hold,
    /** the items have been read again: each card shows its item as it is now, or closes. Those of another owner all close */
    reread: (items: ItemRecord[]) => refresh((r) => rereadItem(r, items)),
    bind,
  }
}
