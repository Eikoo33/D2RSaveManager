import { computed } from 'vue'
import { store } from './store'
import en, { type Key } from './locales/en'
import fr from './locales/fr'

export type { Key }

/** What the file of a language brings (`locales/<code>.ts`). */
export interface LanguageDef {
  /** name of the language in that language, offered in the settings */
  name: string
  /** locale of the numbers and of the dates (`toLocaleString`) */
  locale: string
  messages: Record<Key, string>
  /** search examples of the Items tab, when it is the language of the items */
  searchExamples: string[]
  /** size units: byte, kilo, mega, giga */
  byteUnits: [string, string, string, string]
}

/**
 * Languages offered, in the order of the lists of the settings. To add a language: a file `locales/<code>.ts` (a
 * translated copy of `fr.ts`) and a line here; the code is the one of the settings of the backend.
 */
export const LANGUAGES = { en, fr }

export type Lang = keyof typeof LANGUAGES

function isLang(l: string | null | undefined): l is Lang {
  return l != null && Object.hasOwn(LANGUAGES, l)
}

/** Language of the interface: the one of the settings of the backend, English by default. */
export const lang = computed<Lang>(() => {
  const l = store.status?.language ?? localStorage.getItem('lang')
  return isLang(l) ? l : 'en'
})

/** Language of the items: the one of the settings of the backend, English by default. */
export const itemLang = computed<Lang>(() => {
  const l = store.status?.itemLanguage
  return isLang(l) ? l : 'en'
})

export const locale = computed(() => LANGUAGES[lang.value].locale)

function translate(l: Lang, key: Key, params?: Record<string, string | number | null>): string {
  let s = LANGUAGES[l].messages[key] ?? key
  if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v ?? ''))
  return s
}

/** text of the interface, in the language of the interface */
export function t(key: Key, params?: Record<string, string | number | null>): string {
  return translate(lang.value, key, params)
}

/** key of a counted text that has its singular form, the same key followed by `One` */
export type CountKey = { [K in Key]: `${K}One` extends Key ? K : never }[Key]

/**
 * Counted text: the singular form (`<key>One`) when the language puts this number in the singular, the plural form
 * otherwise. French puts 0 and 1 in the singular, English 1 only (rules of `Intl`).
 */
function translateCount(l: Lang, key: CountKey, n: number, params?: Record<string, string | number | null>): string {
  const one = new Intl.PluralRules(LANGUAGES[l].locale).select(n) === 'one'
  return translate(l, one ? (`${key}One` as Key) : key, params)
}

/** counted text of the interface, in the language of the interface */
export function tCount(key: CountKey, n: number, params?: Record<string, string | number | null>): string {
  return translateCount(lang.value, key, n, params)
}

/** text that describes an item (card: tier, durability…; status icons), in the language of the items */
export function tItem(key: Key, params?: Record<string, string | number | null>): string {
  return translate(itemLang.value, key, params)
}

/** counted text that describes an item (sockets), in the language of the items */
export function tItemCount(key: CountKey, n: number, params?: Record<string, string | number | null>): string {
  return translateCount(itemLang.value, key, n, params)
}

export function formatNumber(n: number): string {
  return n.toLocaleString(locale.value)
}

/** level inside a line: "lvl 32", whose number never goes alone to the next line */
export const levelText = (n: number) => t('chars.level', { n: formatNumber(n) }).replace(' ', '\u00a0')

/** a text of the interface inside a line: only its first letter is lowered, the number of a weapon set keeps its own */
export const inLine = (text: string) => text[0]!.toLocaleLowerCase(locale.value) + text.slice(1)

/** range “min–max”, a single value when the minimum equals the maximum */
export function formatRange(min: number, max: number): string {
  return min === max ? formatNumber(min) : t('stats.damage.range', { min: formatNumber(min), max: formatNumber(max) })
}

export function formatDate(ms: number): string {
  if (!ms) return ''
  return new Date(ms).toLocaleString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

/** local time of an instant, with its seconds: 15:04:09, 03:04:09 PM */
export function formatTime(ms: number): string {
  return new Date(ms).toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit', second: '2-digit' })
}

/** local time of an instant, without its seconds: 15:04, 03:04 PM */
export function formatHour(ms: number): string {
  return new Date(ms).toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit' })
}

/** local day of an instant, in the date format of the language: 07/12/2026 */
export function formatDayOf(ms: number): string {
  return new Date(ms).toLocaleDateString(locale.value, { day: '2-digit', month: '2-digit', year: 'numeric' })
}

/** day of the calendar `YYYY-MM-DD` (no time nor time zone), in the date format of the language: 07/12/2026 */
export function formatDay(day: string): string {
  return new Date(`${day}T00:00:00Z`).toLocaleDateString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    timeZone: 'UTC',
  })
}

/** readable size in the units of the language: 512 B, 1.2 KB, 3.4 MB (o / Ko / Mo in French) */
export function formatBytes(n: number): string {
  const units = LANGUAGES[lang.value].byteUnits
  let v = n
  let u = 0
  while (v >= 1024 && u < units.length - 1) {
    v /= 1024
    u++
  }
  return `${v.toLocaleString(locale.value, { maximumFractionDigits: u === 0 ? 0 : 1 })} ${units[u]}`
}

/** long duration in days and whole hours, rounded down: 3 d 5 h, 2 d, 23 h, “less than an hour” */
export function formatDays(ms: number): string {
  const hours = Math.floor(ms / 3_600_000)
  if (hours === 0) return t('duration.underHour')
  const d = Math.floor(hours / 24)
  const h = hours % 24
  if (d === 0) return t('duration.h', { h })
  return t(h === 0 ? 'duration.d' : 'duration.dh', { d: formatNumber(d), h })
}

/** readable duration: 850 ms, 2.4 s */
export function formatDuration(ms: number): string {
  return ms < 1000
    ? t('duration.ms', { n: ms })
    : t('duration.s', { n: (ms / 1000).toLocaleString(locale.value, { maximumFractionDigits: 1 }) })
}
