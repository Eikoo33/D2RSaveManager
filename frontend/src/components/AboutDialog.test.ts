import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { type Status } from '../api'
import { store } from '../store'
import AboutDialog from './AboutDialog.vue'
// même résolution que le src du template : '/favicon.svg' au build, son contenu en ligne sous Vitest
import favicon from '/favicon.svg'

const open = () => mount(AboutDialog, { attachTo: document.body })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', version: '1.2.0' } as Status
})

describe('à propos', () => {
  it('affiche le nom, la version, la licence, les liens du dépôt et la mention des composants tiers', () => {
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
    // liens présentés en boutons encadrés compacts, avec une marque de lien externe décorative
    for (const a of w.findAll('a')) {
      expect(a.classes()).toEqual(expect.arrayContaining(['button', 'small']))
      expect(a.get('.external').attributes('aria-hidden')).toBe('true')
    }
    expect(w.get('.third-party').text()).toBe(
      'The third-party components used and their licenses are listed in the GitHub repository.',
    )
  })

  it('sans statut (backend injoignable), ne montre pas de version', () => {
    store.status = null
    const w = open()
    expect(w.get('.name').text()).toBe('D2R Save Manager')
    expect(w.find('.version').exists()).toBe(false)
  })

  it('se ferme par son bouton Fermer, encadré, qui a le focus à l’ouverture', async () => {
    const w = open()
    await flushPromises()
    const close = w.get('.actions button')
    expect(close.text()).toBe('Close')
    expect(close.classes()).not.toContain('ghost')
    expect(document.activeElement).toBe(close.element)
    await close.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('se ferme par Échap ou un clic sur le fond, pas par un clic dans la fenêtre', async () => {
    const w = open()
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.actions button').trigger('keydown', { key: 'Escape' })
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('affiche ses textes en français', () => {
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
