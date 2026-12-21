import { computed } from 'vue'
import { store } from './store'
import en, { type Key } from './locales/en'
import fr from './locales/fr'

export type { Key }

/** Ce qu'apporte le fichier d'une langue (`locales/<code>.ts`). */
export interface LanguageDef {
  /** nom de la langue dans cette langue, proposé dans les réglages */
  name: string
  /** locale des nombres et des dates (`toLocaleString`) */
  locale: string
  messages: Record<Key, string>
  /** exemples de recherche de l'onglet Objets, quand c'est la langue des objets */
  searchExamples: string[]
  /** unités de taille : octet, kilo, méga, giga */
  byteUnits: [string, string, string, string]
}

/**
 * Langues proposées, dans l'ordre des listes des réglages. Ajouter une langue : un fichier `locales/<code>.ts`
 * (copie de `fr.ts` traduite) et une ligne ici ; le code est celui des réglages du backend.
 */
export const LANGUAGES = { en, fr }

export type Lang = keyof typeof LANGUAGES

function isLang(l: string | null | undefined): l is Lang {
  return l != null && Object.hasOwn(LANGUAGES, l)
}

/** Langue de l'interface : celle des réglages du backend, l'anglais par défaut. */
export const lang = computed<Lang>(() => {
  const l = store.status?.language ?? localStorage.getItem('lang')
  return isLang(l) ? l : 'en'
})

/** Langue des objets : celle des réglages du backend, l'anglais par défaut. */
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

/** texte de l'interface, dans la langue de l'interface */
export function t(key: Key, params?: Record<string, string | number | null>): string {
  return translate(lang.value, key, params)
}

/** clé d'un texte compté qui a sa forme au singulier, la même clé suivie de `One` */
export type CountKey = { [K in Key]: `${K}One` extends Key ? K : never }[Key]

/**
 * Texte compté de l'interface : la forme au singulier (`<clé>One`) quand la langue met ce nombre au singulier,
 * la forme au pluriel sinon. Le français met 0 et 1 au singulier, l'anglais 1 seulement (règles de `Intl`).
 */
export function tCount(key: CountKey, n: number, params?: Record<string, string | number | null>): string {
  const one = new Intl.PluralRules(locale.value).select(n) === 'one'
  return t(one ? (`${key}One` as Key) : key, params)
}

/** texte qui décrit un objet (fiche : palier, durabilité, serti…), dans la langue des objets */
export function tItem(key: Key, params?: Record<string, string | number | null>): string {
  return translate(itemLang.value, key, params)
}

export function formatNumber(n: number): string {
  return n.toLocaleString(locale.value)
}

/** étendue « min–max », une seule valeur quand le minimum égale le maximum */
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

/** jour du calendrier `YYYY-MM-DD` (sans heure ni fuseau), dans le format de date de la langue : 07/12/2026 */
export function formatDay(day: string): string {
  return new Date(`${day}T00:00:00Z`).toLocaleDateString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    timeZone: 'UTC',
  })
}

/** taille lisible dans les unités de la langue : 512 o, 1,2 Ko, 3,4 Mo (B / KB / MB en anglais) */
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

/** longue durée en jours et heures entières, arrondie vers le bas : 3 j 5 h, 2 j, 23 h, « moins d'une heure » */
export function formatDays(ms: number): string {
  const hours = Math.floor(ms / 3_600_000)
  if (hours === 0) return t('duration.underHour')
  const d = Math.floor(hours / 24)
  const h = hours % 24
  if (d === 0) return t('duration.h', { h })
  return t(h === 0 ? 'duration.d' : 'duration.dh', { d: formatNumber(d), h })
}

/** durée lisible : 850 ms, 2,4 s */
export function formatDuration(ms: number): string {
  return ms < 1000
    ? t('duration.ms', { n: ms })
    : t('duration.s', { n: (ms / 1000).toLocaleString(locale.value, { maximumFractionDigits: 1 }) })
}
