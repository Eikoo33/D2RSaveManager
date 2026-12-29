import type { ItemRecord } from './api'
import { inLine, levelText, t } from './i18n'

/** numbers of the weapon sets, by their index: those of the tabs of the game */
const WEAPON_SETS = ['I', 'II']

/** views of the choice of the weapon set (`ViewSelector`): I (0) and II (1), each with its full name on hover */
export const weaponSetOptions = () =>
  WEAPON_SETS.map((label, value) => ({ value, label, title: t('layout.weaponSet', { n: label }) }))

/** a text followed by its weapon set, I (0) or II (1): "Right hand (weapon set II)" */
export const withSet = (text: string, set: number) =>
  `${text} (${inLine(t('layout.weaponSet', { n: WEAPON_SETS[set]! }))})`

/** level of a skill that the weapon set I (0) or II (1) gives: "lvl 32 (weapon set II)" */
export const levelInSet = (level: number, set: number) => withSet(levelText(level), set)

/** true when the weapon set II holds something (slots 11 and 12 of the equipment) */
export const hasSecondWeaponSet = (items: ItemRecord[]) =>
  items.some((r) => r.location === 'equipped' && (r.x === 11 || r.x === 12))
