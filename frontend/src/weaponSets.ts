import type { ItemRecord } from './api'
import { t } from './i18n'

/** views of the choice of the weapon set (`ViewSelector`): I (0) and II (1), each with its full name on hover */
export const weaponSetOptions = () =>
  ['I', 'II'].map((label, value) => ({ value, label, title: t('layout.weaponSet', { n: label }) }))

/** true when the second weapon set holds something (slots 11 and 12 of the equipment): there is a set to choose */
export const hasSecondWeaponSet = (items: ItemRecord[]) =>
  items.some((r) => r.location === 'equipped' && (r.x === 11 || r.x === 12))
