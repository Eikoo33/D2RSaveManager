import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import { type Status } from '../api'
import { store } from '../store'
import { newUpdateCheck, updateCheck } from '../updateCheck'
import UpdateBanner from './UpdateBanner.vue'

const PAGE = 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3'

let fetch: MockInstance<typeof globalThis.fetch>

/** GitHub publishes the version `tag` */
function published(tag: string) {
  fetch.mockImplementation(() =>
    Promise.resolve(new Response(JSON.stringify({ tag_name: tag, html_url: PAGE }), { status: 200 })),
  )
}

const status = (version: string, language = 'en') => ({ version, language }) as Status

async function open() {
  const w = mount(UpdateBanner)
  await flushPromises()
  return w
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  Object.assign(updateCheck, newUpdateCheck())
  store.status = status('1.2.0')
  fetch = vi.spyOn(globalThis, 'fetch')
  published('1.3')
})

describe('notice of a new version', () => {
  it('announces the newer release, with a link to its page and a ✕ to ignore it', async () => {
    const w = await open()
    const banner = w.get('.banner.update')
    expect(banner.text()).toContain('Version 1.3 is available.')
    const link = banner.get('a')
    expect([link.text(), link.attributes('href'), link.attributes('target'), link.attributes('rel')]).toEqual([
      'Download',
      PAGE,
      '_blank',
      'noopener',
    ])
    const close = banner.get('button')
    expect(close.classes()).toContain('ghost')
    expect([close.text(), close.attributes('aria-label'), close.attributes('title')]).toEqual([
      '✕',
      'Ignore this version',
      'Ignore this version',
    ])
  })

  it('reads in French', async () => {
    store.status = status('1.2.0', 'fr')
    const w = await open()
    expect(w.text()).toContain('La version 1.3 est disponible.')
    expect(w.get('a').text()).toBe('Télécharger')
    expect(w.get('button').attributes('aria-label')).toBe('Ignorer cette version')
  })

  it('shows nothing when the running version is the latest', async () => {
    published('1.2')
    const w = await open()
    expect(w.find('.banner').exists()).toBe(false)
  })

  it('closes with the ✕ and keeps the version: it does not come back for it, but for the next one', async () => {
    const w = await open()
    await w.get('button').trigger('click')
    expect(w.find('.banner').exists()).toBe(false)
    expect(localStorage.getItem('d2r.dismissedVersion')).toBe('1.3')
    w.unmount()

    expect((await open()).find('.banner').exists()).toBe(false)
    published('1.4')
    expect((await open()).get('.banner').text()).toContain('Version 1.4 is available.')
  })

  it('asks once, as soon as the status gives the version, not at each new status', async () => {
    store.status = null
    const w = await open()
    expect(fetch).not.toHaveBeenCalled()
    store.status = status('1.2.0')
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(1)
    // next statuses, even when the backend has changed its version in between
    store.status = status('1.2.0')
    await flushPromises()
    store.status = status('1.2.1')
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(1)
    expect(w.find('.banner').exists()).toBe(true)
  })
})
