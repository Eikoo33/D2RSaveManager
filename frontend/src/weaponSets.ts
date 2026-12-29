import type { ItemRecord } from './api'
import { inLine, levelText, t } from './i18n'

/** numbers of the weapon sets, by their index */
export const WEAPON_SETS = ['I', 'II']

/** views of the choice of the weapon set (`ViewSelector`): I (0) and II (1), each with its full name on hover */
export const weaponSetOptions = () =>
  WEAPON_SETS.map((label, value) => ({ value, label, title: t('layout.weaponSet', { n: label }) }))

/** weapon set I (0) or II (1) inside a line, named as in the rest of the interface */
export const weaponSetName = (set: number) => inLine(t('layout.weaponSet', { n: WEAPON_SETS[set]! }))

/** level of a skill that the weapon set I (0) or II (1) gives: "lvl 32 (weapon set II)" */
export const levelInSet = (level: number, set: number) => `${levelText(level)} (${weaponSetName(set)})`

/**
 * true when the second weapon set holds something (slots 11 and 12 of the equipment): the layout of the Transfer tab
 * then offers the choice. The sheet of a character offers it even when they are empty
 */
export const hasSecondWeaponSet = (items: ItemRecord[]) =>
  items.some((r) => r.location === 'equipped' && (r.x === 11 || r.x === 12))
