import type { ItemRecord } from './api'
import { t } from './i18n'
import { slotName } from './ownerLabel'

/** locations whose items have a column and a row, counted from 0: the grids of a character, the tabs of a stash */
const GRID = /^(inventory|stash|cube|stash-tab-\d+)$/

/**
 * place of an item in its group, on its row in a sheet: its slot when a character or its mercenary wears it, its column
 * and its row in a grid; nothing elsewhere (belt, corpse, golem, stacks of a shared stash…)
 */
export function itemPlace({ location, x, y }: ItemRecord): string {
  if (location === 'equipped' || location === 'mercenary') return slotName(x) ?? ''
  return GRID.test(location) ? t('detail.place', { x: x + 1, y: y + 1 }) : ''
}
