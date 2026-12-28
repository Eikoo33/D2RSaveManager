import { reactive } from 'vue'
import { sizeText } from './freeSpace'

/** view of the panel of the overlay that has a tab */
export type OverlayTab = 'search' | 'mules' | 'lists'
/** part of the view Lists */
export type ListsPart = 'favourites' | 'buffer'

/**
 * What the panel of the overlay shows. It lives as long as the page, not as the panel: the same view is still there when
 * the panel shows again.
 */
export const overlayPanelView = reactive({
  tab: 'search' as OverlayTab,
  /** size of an item whose room is looked for on the mules (`sizeText`): the last one chosen */
  size: sizeText(2, 3),
  part: 'favourites' as ListsPart,
  /** name of the favourite list chosen, null before any choice */
  list: null as string | null,
})

/** opens the free room of the mules, for this size when it is given, otherwise for the last one */
export const showRoom = (size = overlayPanelView.size) => void Object.assign(overlayPanelView, { tab: 'mules', size })
/** opens a part of the view Lists */
export const showLists = (part: ListsPart) => void Object.assign(overlayPanelView, { tab: 'lists', part })
