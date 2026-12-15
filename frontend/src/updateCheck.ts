/** version faite de nombres séparés par des points (1.3, 1.2.0) ; une pré-version (0.9.0-beta) n'en est pas une */
const NUMERIC = /^\d+(\.\d+)*$/

/** vrai si `latest` est strictement plus grande que `current`, nombre par nombre, les nombres absents valant 0 */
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

/** dernière version publiée de l'application (jamais un brouillon ni une pré-version) */
const LATEST = 'https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest'

export interface Release {
  /** étiquette de la version (1.3) */
  version: string
  /** page de la version sur GitHub */
  url: string
}

/**
 * Version publiée sur GitHub plus récente que `current`, sinon null. Une version bêta ne demande rien ; sans réseau,
 * sur une erreur de GitHub ou une réponse inattendue, null sans rien afficher.
 */
export async function latestRelease(current: string): Promise<Release | null> {
  if (!NUMERIC.test(current)) return null
  try {
    const res = await fetch(LATEST, { headers: { Accept: 'application/vnd.github+json' } })
    if (!res.ok) return null
    const { tag_name: version, html_url: url } = await res.json()
    if (typeof version !== 'string' || typeof url !== 'string') return null
    return isNewer(version, current) ? { version, url } : null
  } catch {
    return null
  }
}

/** clé du navigateur qui retient la version ignorée (✕ du bandeau) */
const DISMISSED = 'd2r.dismissedVersion'

/** version dont le bandeau a été fermé, null si aucune */
export function dismissedVersion(): string | null {
  return localStorage.getItem(DISMISSED)
}

/** retient la version dont le bandeau est fermé : il ne revient pas pour elle */
export function dismissVersion(version: string) {
  localStorage.setItem(DISMISSED, version)
}
