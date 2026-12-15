import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import { type Status } from '../api'
import { store } from '../store'
import UpdateBanner from './UpdateBanner.vue'

const PAGE = 'https://github.com/Eikoo33/D2RSaveManager/releases/tag/1.3'

let fetch: MockInstance<typeof globalThis.fetch>

/** GitHub publie la version `tag` */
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
  store.status = status('1.2.0')
  fetch = vi.spyOn(globalThis, 'fetch')
  published('1.3')
})

describe('bandeau de nouvelle version', () => {
  it("annonce la version publiée plus récente, avec un lien vers sa page et un ✕ pour l'ignorer", async () => {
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

  it('en français', async () => {
    store.status = status('1.2.0', 'fr')
    const w = await open()
    expect(w.text()).toContain('La version 1.3 est disponible.')
    expect(w.get('a').text()).toBe('Télécharger')
    expect(w.get('button').attributes('aria-label')).toBe('Ignorer cette version')
  })

  it('rien quand la version courante est la dernière', async () => {
    published('1.2')
    const w = await open()
    expect(w.find('.banner').exists()).toBe(false)
  })

  it('le ✕ ferme le bandeau et retient la version : il ne revient pas pour elle, mais pour la suivante', async () => {
    const w = await open()
    await w.get('button').trigger('click')
    expect(w.find('.banner').exists()).toBe(false)
    expect(localStorage.getItem('d2r.dismissedVersion')).toBe('1.3')
    w.unmount()

    expect((await open()).find('.banner').exists()).toBe(false)
    published('1.4')
    expect((await open()).get('.banner').text()).toContain('Version 1.4 is available.')
  })

  it('demande une seule fois, dès que le statut donne la version, pas à chaque nouveau statut', async () => {
    store.status = null
    const w = await open()
    expect(fetch).not.toHaveBeenCalled()
    store.status = status('1.2.0')
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(1)
    // statuts suivants, même si le backend a changé de version entre-temps
    store.status = status('1.2.0')
    await flushPromises()
    store.status = status('1.2.1')
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(1)
    expect(w.find('.banner').exists()).toBe(true)
  })
})
