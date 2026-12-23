import { computed, reactive } from 'vue'
import { store } from './store'

/** version made of numbers separated by dots (1.3, 1.2.0); a prerelease (0.9.0-beta) is not one */
const NUMERIC = /^\d+(\.\d+)*$/

/** true when `latest` is strictly greater than `current`, number by number, a missing number counting as 0 */
export function isNewer(latest: string, current: string): boolean {
  if (!NUMERIC.test(latest) || !NUMERIC.test(current)) return false
  const a = latest.split('.').map(Number)
  const b = current.split('.').map(Number)
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const d = (a[i] ?? 0) - (b[i] ?? 0)
    if (d) return d > 0
  }
  return false
}

/** latest published release of the application (never a draft nor a prerelease) */
const LATEST = 'https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest'

export interface Release {
  /** tag of the version (1.3) */
  version: string
  /** page of the version on GitHub */
  url: string
}

/**
 * Latest release published on GitHub, for the running version `current`. A beta version asks nothing. Without a network,
 * on an error of GitHub or an unexpected answer: null, and nothing is shown.
 */
export async function latestRelease(current: string): Promise<Release | null> {
  if (!NUMERIC.test(current)) return null
  try {
    const res = await fetch(LATEST, { headers: { Accept: 'application/vnd.github+json' } })
    if (!res.ok) return null
    const { tag_name: version, html_url: url } = await res.json()
    if (typeof version !== 'string' || !NUMERIC.test(version) || typeof url !== 'string') return null
    return { version, url }
  } catch {
    return null
  }
}

/** state at the load of the page: nothing asked yet */
export const newUpdateCheck = () => ({
  /** the check is over, with or without an answer */
  done: false,
  /** latest published release, null when it could not be read */
  latest: null as Release | null,
})

/** the check of the page, shared by the notice, the About window and the dot of the header */
export const updateCheck = reactive(newUpdateCheck())

/** asks for the latest release; UpdateBanner calls it once per page load */
export async function checkForUpdate(current: string) {
  updateCheck.latest = await latestRelease(current)
  updateCheck.done = true
}

/** published release newer than the running version, ignored or not; null without one */
export const newerRelease = computed(() => {
  const { latest } = updateCheck
  return latest && store.status && isNewer(latest.version, store.status.version) ? latest : null
})

/** what is known of the running version; null as long as the check is not over */
export const versionState = computed<'latest' | 'newer' | 'unchecked' | null>(() => {
  if (!updateCheck.done) return null
  if (!updateCheck.latest) return 'unchecked'
  return newerRelease.value ? 'newer' : 'latest'
})

/** browser key that keeps the ignored version */
const DISMISSED = 'd2r.dismissedVersion'

/** version whose notice was closed, null without one */
export function dismissedVersion(): string | null {
  return localStorage.getItem(DISMISSED)
}

/** keeps the version whose notice is closed: the notice does not come back for it */
export function dismissVersion(version: string) {
  localStorage.setItem(DISMISSED, version)
}
