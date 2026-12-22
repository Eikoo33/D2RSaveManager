import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { type Status } from '../api'
import { store } from '../store'
import AboutDialog from './AboutDialog.vue'
// same resolution as the src of the template: '/favicon.svg' in the build, its content inlined under Vitest
import favicon from '/favicon.svg'

const open = () => mount(AboutDialog, { attachTo: document.body })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', version: '1.2.0' } as Status
})

describe('about', () => {
  it('shows the name, the version, the licence, the links of the repository and the note on the third parties', () => {
    const w = open()
    expect(w.get('h3').text()).toBe('About')
    const logo = w.get('header img')
    expect(logo.attributes('src')).toBe(favicon)
    expect(logo.attributes('alt')).toBe('')
    expect(logo.attributes('aria-hidden')).toBe('true')
    expect(w.get('header .name').text()).toBe('D2R Save Manager')
    const version = w.get('header .version')
    expect(version.text()).toBe('Version 1.2.0')
    expect(version.classes()).toContain('badge')
    expect(w.get('.license').text()).toBe('License: Apache-2.0')
    expect(
      w.findAll('a').map((a) => [a.text(), a.attributes('href'), a.attributes('target'), a.attributes('rel')]),
    ).toEqual([
      ['GitHub repository', 'https://github.com/Eikoo33/D2RSaveManager', '_blank', 'noopener'],
      ['Releases', 'https://github.com/Eikoo33/D2RSaveManager/releases', '_blank', 'noopener'],
      [
        'Report a problem or ask a question',
        'https://github.com/Eikoo33/D2RSaveManager/issues',
        '_blank',
        'noopener',
      ],
    ])
    // links shown as small framed buttons, with a decorative mark of an external link
    for (const a of w.findAll('a')) {
      expect(a.classes()).toEqual(expect.arrayContaining(['button', 'small']))
      expect(a.get('.external').attributes('aria-hidden')).toBe('true')
    }
    expect(w.get('.third-party').text()).toBe(
      'The third-party components used and their licenses are listed in the GitHub repository.',
    )
  })

  it('shows no version without a status (backend unreachable)', () => {
    store.status = null
    const w = open()
    expect(w.get('.name').text()).toBe('D2R Save Manager')
    expect(w.find('.version').exists()).toBe(false)
  })

  it('closes with its framed Close button, which has the focus when the window opens', async () => {
    const w = open()
    await flushPromises()
    const close = w.get('.actions button')
    expect(close.text()).toBe('Close')
    expect(close.classes()).not.toContain('ghost')
    expect(document.activeElement).toBe(close.element)
    await close.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('closes with Escape or a click on the veil, not with a click in the window', async () => {
    const w = open()
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.actions button').trigger('keydown', { key: 'Escape' })
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('shows its texts in French', () => {
    store.status = { language: 'fr', version: '1.2.0' } as Status
    const w = open()
    expect(w.get('h3').text()).toBe('À propos')
    expect(w.get('.license').text()).toBe('Licence : Apache-2.0')
    expect(w.findAll('a').map((a) => a.text())).toEqual([
      'Dépôt GitHub',
      'Versions publiées',
      'Signaler un problème ou poser une question',
    ])
    expect(w.get('.third-party').text()).toBe(
      'Les composants tiers utilisés et leurs licences sont listés dans le dépôt GitHub.',
    )
    expect(w.get('.actions button').text()).toBe('Fermer')
  })
})
