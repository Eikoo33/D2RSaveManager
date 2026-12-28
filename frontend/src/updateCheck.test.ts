/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { type Status } from './api'
import { store } from './store'
import {
  checkForUpdate,
  dismissedVersion,
  dismissVersion,
  isNewer,
  latestRelease,
  newerRelease,
  newUpdateCheck,
  updateCheck,
  versionState,
} from './updateCheck'

describe('comparison of the versions', () => {
  it('compares number by number, a missing number counting as 0', () => {
    expect(isNewer('1.3', '1.2.0')).toBe(true)
    expect(isNewer('1.10', '1.9.0')).toBe(true)
    expect(isNewer('1.2.1', '1.2')).toBe(true)
    expect(isNewer('2', '1.9.9')).toBe(true)
    expect(isNewer('1.3', '1.3.0')).toBe(false)
    expect(isNewer('1.3.0', '1.3')).toBe(false)
    expect(isNewer('1.2', '1.3.0')).toBe(false)
    expect(isNewer('1.9', '1.10.0')).toBe(false)
  })

  it('reports nothing for a tag or a version that is not made of numbers separated by dots', () => {
    expect(isNewer('v1.3', '1.2.0')).toBe(false)
    expect(isNewer('1.3-rc', '1.2.0')).toBe(false)
    expect(isNewer('', '1.2.0')).toBe(false)
    expect(isNewer('1..3', '1.2.0')).toBe(false)
    expect(isNewer('1.3', '1.2.0-beta')).toBe(false)
  })
})

const LATEST = 'https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest'

/** simulated answer of GitHub */
function answer(body: unknown, status = 200) {
  return vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(JSON.stringify(body), { status }))
}

describe('latest published release', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error')
    vi.spyOn(console, 'warn')
  })
  afterEach(() => {
    // no error is ever shown, not even in the console
    expect(console.error).not.toHaveBeenCalled()
    expect(console.warn).not.toHaveBeenCalled()
  })

  it('asks GitHub for the latest release and gives it', async () => {
    const fetch = answer({ tag_name: '1.3', html_url: 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3' })
    expect(await latestRelease('1.2.0')).toEqual({
      version: '1.3',
      url: 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3',
    })
    expect(fetch).toHaveBeenCalledExactlyOnceWith(LATEST, { headers: { Accept: 'application/vnd.github+json' } })
  })

  it('gives it as well when it is the running version', async () => {
    answer({ tag_name: '1.2', html_url: 'https://github.com/x' })
    expect(await latestRelease('1.2.0')).toEqual({ version: '1.2', url: 'https://github.com/x' })
  })

  it('asks nothing for a beta version', async () => {
    const fetch = answer({ tag_name: '1.3', html_url: 'https://github.com/x' })
    expect(await latestRelease('0.9.0-beta')).toBeNull()
    expect(fetch).not.toHaveBeenCalled()
  })

  it('gives nothing without a network, on an error of GitHub or an unexpected answer', async () => {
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
    // a tag that cannot be compared
    answer({ tag_name: 'v1.3', html_url: 'https://github.com/x' })
    expect(await latestRelease('1.2.0')).toBeNull()
  })
})

describe('ignored version', () => {
  beforeEach(() => localStorage.clear())

  it('keeps the ignored version in the browser', () => {
    expect(dismissedVersion()).toBeNull()
    dismissVersion('1.3')
    expect(localStorage.getItem('d2r.dismissedVersion')).toBe('1.3')
    expect(dismissedVersion()).toBe('1.3')
  })
})

describe('state of the running version', () => {
  const PAGE = 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3'
  const running = (version: string) => (store.status = { version } as Status)

  beforeEach(() => {
    Object.assign(updateCheck, newUpdateCheck())
    running('1.2.0')
  })

  it('is not known before the end of the check', () => {
    expect(versionState.value).toBeNull()
    expect(newerRelease.value).toBeNull()
  })

  it('is newer when a newer release is published', async () => {
    answer({ tag_name: '1.3', html_url: PAGE })
    await checkForUpdate('1.2.0')
    expect(versionState.value).toBe('newer')
    expect(newerRelease.value).toEqual({ version: '1.3', url: PAGE })
  })

  it('is latest when the published release is the running one', async () => {
    answer({ tag_name: '1.2', html_url: PAGE })
    await checkForUpdate('1.2.0')
    expect(versionState.value).toBe('latest')
    expect(newerRelease.value).toBeNull()
  })

  it('is unchecked without an answer', async () => {
    answer({}, 500)
    await checkForUpdate('1.2.0')
    expect(versionState.value).toBe('unchecked')
  })

  it('is unchecked for a beta version', async () => {
    await checkForUpdate('1.3.0-beta')
    expect(versionState.value).toBe('unchecked')
  })

  it('follows the running version: an update installed while the page is open is the latest', async () => {
    answer({ tag_name: '1.3', html_url: PAGE })
    await checkForUpdate('1.2.0')
    running('1.3.0')
    expect(versionState.value).toBe('latest')
    expect(newerRelease.value).toBeNull()
  })

  it('reports no newer release while the running version is unknown', async () => {
    answer({ tag_name: '1.3', html_url: PAGE })
    await checkForUpdate('1.2.0')
    store.status = null
    expect(newerRelease.value).toBeNull()
  })
})
