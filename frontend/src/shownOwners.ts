import type { GameMode } from './api'

/**
 * Owners shown in the Transfer tab, remembered in the browser from one launch to the next. Each game mode has its own
 * pair, one owner per side: the owners of two modes are never mixed. An owner is its API id (`CharacterInfo.id` or
 * `StashInfo.id`), kept as it is: the caller checks that it still exists.
 */

/** side of the tab: the owner window on the left or the one on the right */
export type Side = 'left' | 'right'

/** browser key of a side in a game mode */
const storageKey = (mode: GameMode, side: Side) =>
  `d2r.shownOwner.${mode.gameKind}.${mode.hardcore ? 'hardcore' : 'softcore'}.${side}`

/** owner remembered for a side, '' when there is none */
export function shownOwner(mode: GameMode, side: Side): string {
  return localStorage.getItem(storageKey(mode, side)) ?? ''
}

/** remembers the owner chosen for a side; '' when the side shows none */
export function rememberOwner(mode: GameMode, side: Side, owner: string) {
  localStorage.setItem(storageKey(mode, side), owner)
}
