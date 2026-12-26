import type { ItemRecord } from './api'
import { t } from './i18n'

/** views of the choice of the weapon set (`ViewSelector`): I (0) and II (1), each with its full name on hover */
export const weaponSetOptions = () =>
  ['I', 'II'].map((label, value) => ({ value, label, title: t('layout.weaponSet', { n: label }) }))

/**
 * true when the second weapon set holds something (slots 11 and 12 of the equipment): the layout of the Transfer tab
 * then offers the choice. The sheet of a character offers it even when they are empty
 */
export const hasSecondWeaponSet = (items: ItemRecord[]) =>
  items.some((r) => r.location === 'equipped' && (r.x === 11 || r.x === 12))
