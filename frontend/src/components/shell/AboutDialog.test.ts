/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { type Status } from '../../api'
import { store } from '../../store'
import { newUpdateCheck, updateCheck } from '../../updateCheck'
import AboutDialog from './AboutDialog.vue'
// same resolution as the src of the template: '/favicon.svg' in the build, its content inlined under Vitest
import favicon from '/favicon.svg'

const open = () => mount(AboutDialog, { attachTo: document.body })

enableAutoUnmount(afterEach)

const RELEASES = 'https://github.com/Eikoo33/D2RSaveManager/releases'

/** the check is over: GitHub gave the version `latest`, or nothing */
const checked = (latest: string | null) =>
  Object.assign(updateCheck, {
    done: true,
    latest: latest && { version: latest, url: `${RELEASES}/tag/${latest}` },
  })

/** address, target and rel of a link */
const target = (a: { attributes: (name: string) => string | undefined }) =>
  ['href', 'target', 'rel'].map((name) => a.attributes(name))

beforeEach(() => {
  Object.assign(updateCheck, newUpdateCheck())
  store.status = { language: 'en', version: '1.2.0' } as Status
})

describe('about', () => {
  it('shows the logo, the name and the version', () => {
    const w = open()
    expect(w.get('h3').text()).toBe('About')
    const logo = w.get('header img')
    expect(logo.attributes('src')).toBe(favicon)
    expect(logo.attributes('alt')).toBe('')
    expect(logo.attributes('aria-hidden')).toBe('true')
    expect(w.get('header .name').text()).toBe('D2R Save Manager')
    expect(w.get('header .version').text()).toBe('Version 1.2.0')
  })

  it('sorts its links in two groups, one per line with a hint, the user guide first', () => {
    const w = open()
    const groups = w.findAll('.links').map((list) => [
      w.get(`#${list.attributes('aria-labelledby')}`).text(),
      ...list.findAll('li').map((li) => [li.get('a').text(), li.get('.where').text()]),
    ])
    expect(groups).toEqual([
      [
        'Help',
        ['User guide (PDF)', 'downloads the guide, in English'],
        ['Report a problem or ask a question', 'GitHub issues'],
      ],
      [
        'Sources and licenses',
        ['License: Apache-2.0', 'the full text'],
        ['Third-party components and their licenses', 'game data and images'],
        ['GitHub repository', 'the source code'],
        ['Releases', 'every version and its installer'],
      ],
    ])
  })

  it('downloads the user guide', () => {
    const guide = open().get('.links a')
    expect(guide.attributes('href')).toBe('/user-guide.pdf')
    expect(guide.attributes('download')).toBe('D2R-Save-Manager-user-guide.pdf')
    expect(guide.attributes('target')).toBeUndefined()
    expect(guide.find('svg').exists()).toBe(false)
  })

  it('leads to the text of the licences and to the pages of the repository, in a new tab', () => {
    const links = open().findAll('.links a').slice(1)
    const repository = 'https://github.com/Eikoo33/D2RSaveManager'
    expect(links.map(target)).toEqual(
      [
        `${repository}/issues`,
        `${repository}/blob/main/LICENSE`,
        `${repository}#sources-and-licences`,
        repository,
        RELEASES,
      ].map((href) => [href, '_blank', 'noopener']),
    )
    // each one with the decorative mark of an external link
    for (const a of links) expect(a.get('svg').attributes('aria-hidden')).toBe('true')
  })

  it('says that the running version is the latest', () => {
    checked('1.2')
    const w = open()
    expect(w.get('.state').classes()).toContain('latest')
    expect(w.get('.state').text()).toBe('This is the latest version.')
    expect(w.get('.state svg').attributes('aria-hidden')).toBe('true')
    expect(w.find('.state a').exists()).toBe(false)
  })

  it('gives the newer version, with its download and the page of what each version changes', () => {
    checked('1.3')
    const state = open().get('.state')
    expect(state.classes()).toContain('newer')
    expect(state.get('.said').text()).toBe('Version 1.3 is available. Releases: what each version changes')
    expect(target(state.get('.said a'))).toEqual([RELEASES, '_blank', 'noopener'])
    const download = state.get('a.button.primary')
    expect(download.text()).toBe('Download')
    expect(target(download)).toEqual([`${RELEASES}/tag/1.3`, '_blank', 'noopener'])
  })

  it('says that the latest version could not be checked, and where to see it', () => {
    checked(null)
    const state = open().get('.state')
    expect(state.classes()).toContain('unchecked')
    expect(state.text()).toBe('The latest version could not be checked. See Releases for the versions published.')
    expect(target(state.get('a'))).toEqual([RELEASES, '_blank', 'noopener'])
    expect(state.find('.button').exists()).toBe(false)
  })

  it('says nothing of the latest version before the end of the check', () => {
    expect(open().find('.state').exists()).toBe(false)
  })

  it.each([
    ['1.2', "C'est la dernière version."],
    ['1.3', 'La version 1.3 est disponible. Versions publiées : ce que change chaque versionTélécharger'],
    [null, "La dernière version n'a pas pu être vérifiée. La page Versions publiées donne la liste des versions."],
  ])('writes its state in French when the latest version is %s', (latest, said) => {
    store.status = { language: 'fr', version: '1.2.0' } as Status
    checked(latest)
    expect(open().get('.state').text()).toBe(said)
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
    expect(w.findAll('.links li').map((li) => [li.get('a').text(), li.get('.where').text()])).toEqual([
      ['Guide utilisateur (PDF, en anglais)', 'télécharge le guide'],
      ['Signaler un problème ou poser une question', 'tickets GitHub'],
      ['Licence : Apache-2.0', 'le texte complet'],
      ['Composants tiers et leurs licences', 'données et images du jeu'],
      ['Dépôt GitHub', 'le code source'],
      ['Versions publiées', 'chaque version et son installateur'],
    ])
    expect(w.findAll('h4').map((title) => title.text())).toEqual(['Aide', 'Sources et licences'])
    expect(w.get('.actions button').text()).toBe('Fermer')
  })
})
