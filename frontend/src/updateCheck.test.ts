import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { dismissedVersion, dismissVersion, isNewer, latestRelease } from './updateCheck'

describe('comparaison des versions', () => {
  it('compare nombre par nombre, les nombres absents valant 0', () => {
    expect(isNewer('1.3', '1.2.0')).toBe(true)
    expect(isNewer('1.10', '1.9.0')).toBe(true)
    expect(isNewer('1.2.1', '1.2')).toBe(true)
    expect(isNewer('2', '1.9.9')).toBe(true)
    expect(isNewer('1.3', '1.3.0')).toBe(false)
    expect(isNewer('1.3.0', '1.3')).toBe(false)
    expect(isNewer('1.2', '1.3.0')).toBe(false)
    expect(isNewer('1.9', '1.10.0')).toBe(false)
  })

  it("une étiquette ou une version qui n'est pas faite de nombres séparés par des points ne signale rien", () => {
    expect(isNewer('v1.3', '1.2.0')).toBe(false)
    expect(isNewer('1.3-rc', '1.2.0')).toBe(false)
    expect(isNewer('', '1.2.0')).toBe(false)
    expect(isNewer('1..3', '1.2.0')).toBe(false)
    expect(isNewer('1.3', '1.2.0-beta')).toBe(false)
  })
})

const LATEST = 'https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest'

/** réponse simulée de GitHub */
function answer(body: unknown, status = 200) {
  return vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(JSON.stringify(body), { status }))
}

describe('dernière version publiée', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error')
    vi.spyOn(console, 'warn')
  })
  afterEach(() => {
    // aucune erreur n'est jamais affichée, même dans la console
    expect(console.error).not.toHaveBeenCalled()
    expect(console.warn).not.toHaveBeenCalled()
  })

  it('demande la dernière version à GitHub et la rend quand elle est plus récente', async () => {
    const fetch = answer({ tag_name: '1.3', html_url: 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3' })
    expect(await latestRelease('1.2.0')).toEqual({
      version: '1.3',
      url: 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3',
    })
    expect(fetch).toHaveBeenCalledExactlyOnceWith(LATEST, { headers: { Accept: 'application/vnd.github+json' } })
  })

  it('ne rend rien quand la version publiée est la même ou plus ancienne', async () => {
    answer({ tag_name: '1.2', html_url: 'https://github.com/x' })
    expect(await latestRelease('1.2.0')).toBeNull()
  })

  it('une version bêta ne demande rien', async () => {
    const fetch = answer({ tag_name: '1.3', html_url: 'https://github.com/x' })
    expect(await latestRelease('1.4.0-beta')).toBeNull()
    expect(fetch).not.toHaveBeenCalled()
  })

  it('sans réseau, sur une erreur de GitHub ou une réponse inattendue, ne rend rien', async () => {
    vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('Failed to fetch'))
    expect(await latestRelease('1.2.0')).toBeNull()
    answer({ message: 'API rate limit exceeded' }, 403)
    expect(await latestRelease('1.2.0')).toBeNull()
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response('<html>', { status: 200 }))
    expect(await latestRelease('1.2.0')).toBeNull()
    answer(null)
    expect(await latestRelease('1.2.0')).toBeNull()
    answer({ tag_name: 13, html_url: 'https://github.com/x' })
    expect(await latestRelease('1.2.0')).toBeNull()
    answer({ tag_name: '1.3' })
    expect(await latestRelease('1.2.0')).toBeNull()
  })
})

describe('version ignorée', () => {
  beforeEach(() => localStorage.clear())

  it('retient dans le navigateur la version ignorée', () => {
    expect(dismissedVersion()).toBeNull()
    dismissVersion('1.3')
    expect(localStorage.getItem('d2r.dismissedVersion')).toBe('1.3')
    expect(dismissedVersion()).toBe('1.3')
  })
})
