import { reactive } from 'vue'
import { api, ApiError, type DescribedItem, type Status } from './api'

export interface Toast {
  id: number
  kind: 'ok' | 'error' | 'info'
  text: string
  /** the notification stays until the user closes it: it has a close button */
  closable: boolean
  /** button beside the text, such as "Undo" */
  action?: ToastAction
}
export interface ToastAction {
  label: string
  run: () => void
}

/** item whose favourite lists are asked: its id (`ItemRecord.id`), and what to write and to draw of it */
export interface AskedItem {
  id: string
  item: DescribedItem
}

export const store = reactive({
  status: null as Status | null,
  offline: false,
  /** one more after each change, so that the views load again */
  revision: 0,
  toasts: [] as Toast[],
  /** sheet to open in the Characters tab (click on the name of a character or of a stash, anywhere) */
  navigate: null as { kind: 'character' | 'stash'; id: string; itemId?: string } | null,
  /**
   * request to open the Transfer tab on its Favourites sub-tab: a new object at each request. With `item`, it is also
   * the filter of the sub-tab, which shows only the lists of this item until the request is cleared (null); `list` is
   * the name of the list to open
   */
  openFavourites: null as { item?: AskedItem; list?: string } | null,
})

/**
 * Opens the sheet of the owner of an item: a character, or a shared stash.
 * With `itemId`, the item is selected and its place (tab of the stash, group of the character) shown.
 */
export function openOwner(ownerType: string, ownerId: string, itemId?: string) {
  store.navigate = { kind: ownerType === 'stash' ? 'stash' : 'character', id: ownerId, itemId }
}

/** Opens Transfer › Favourites: only the lists of this item when it is given, on this list when it is given. */
export function openFavourites(item?: AskedItem, list?: string) {
  store.openFavourites = { item, list }
}

/** pattern of the mules (setting), null when it is empty or invalid; kept as long as the setting does not change */
let muleCache: { src: string; re: RegExp | null } | null = null
export function muleRegex(): RegExp | null {
  const src = store.status?.muleRegex?.trim() ?? ''
  if (muleCache?.src !== src) {
    let re: RegExp | null = null
    try {
      re = src ? new RegExp(src, 'i') : null
    } catch {
      re = null
    }
    muleCache = { src, re }
  }
  return muleCache.re
}

/** true when the name of the character matches the pattern of the mules */
export function isMule(name: string): boolean {
  return muleRegex()?.test(name) ?? false
}

let toastId = 0

/**
 * shows a notification, taken away after `ms` milliseconds; with `ms` null it stays until it is closed. The button of
 * its `action` takes it away too. Returns its id
 */
export function toast(
  text: string,
  kind: Toast['kind'] = 'ok',
  ms: number | null = 4500,
  action?: ToastAction,
): number {
  const id = ++toastId
  store.toasts.push({ id, kind, text, closable: ms === null, action })
  if (ms !== null) setTimeout(() => closeToast(id), ms)
  return id
}

/** takes the notification `id` away, if it is still there */
export function closeToast(id: number) {
  const i = store.toasts.findIndex((t) => t.id === id)
  if (i >= 0) store.toasts.splice(i, 1)
}

export function toastError(e: unknown) {
  toast(e instanceof Error ? e.message : String(e), 'error', 7000)
}

export async function refreshStatus() {
  try {
    store.status = await api.status()
    localStorage.setItem('lang', store.status.language)
    store.offline = false
  } catch (e) {
    store.offline = e instanceof ApiError && e.code === 'OFFLINE'
  }
}

export function changed() {
  store.revision++
  void refreshStatus()
}

/**
 * Colours of the qualities, inspired by the game: a runeword in its own, a rune (category `rune`) in orange, otherwise
 * the colour of its quality.
 */
export function qualityClass(quality: string, runeword: boolean, category: string): string {
  if (runeword) return 'q-runeword'
  return category === 'rune' ? 'q-rune' : `q-${quality}`
}
