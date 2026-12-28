import { reactive } from 'vue'

/** view of the panel of the overlay that has a tab */
export type OverlayTab = 'search' | 'lists'
/** part of the view Lists */
export type ListsPart = 'favourites' | 'buffer'

/**
 * What the panel of the overlay shows. It lives as long as the page, not as the panel: the same view is still there when
 * the panel shows again.
 */
export const overlayPanelView = reactive({
  tab: 'search' as OverlayTab,
  part: 'favourites' as ListsPart,
  /** name of the favourite list chosen, null before any choice */
  list: null as string | null,
})

/** opens a part of the view Lists */
export const showLists = (part: ListsPart) => void Object.assign(overlayPanelView, { tab: 'lists', part })
