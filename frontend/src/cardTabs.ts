import { computed, ref, type Ref } from 'vue'

/** what a tab of the card of an item shows: its copies, its rolls, or the pieces of its set */
export type CardTab = 'copies' | 'rolls' | 'set'

/** tab chosen last on a card of the application, for the next card that opens: a floating card holds a single item */
export const lastCardTab = ref<CardTab>()

/**
 * Open tab of the card of an item, in the application and in the overlay. `tabs()` gives those that have something to
 * show, in order: the first one is open until the user chooses another. The choice stays when the card takes another
 * item, or for the time that its tab is gone. `last`: tab that the card starts with, and that receives its choice. The
 * cards already open keep their own tab. Without it, like in the overlay, a new card starts with its first tab.
 * `role`: what a tab shows is a panel for the screen readers; without a bar, it is a part of the card like the others.
 */
export function useCardTabs(tabs: () => CardTab[], last: Ref<CardTab | undefined> = ref()) {
  const chosen = ref(last.value)
  const open = computed({
    get: () => tabs().find((tab) => tab === chosen.value) ?? tabs()[0],
    set: (tab) => (last.value = chosen.value = tab),
  })
  const role = computed(() => (tabs().length > 1 ? 'tabpanel' : undefined))
  return { open, role }
}
