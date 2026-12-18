import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type LogView, type Status } from '../api'
import { store } from '../store'
import LogPanel from './LogPanel.vue'

/** journal du backend, de la plus ancienne à la plus récente */
const VIEW: LogView = {
  entries: [
    { time: '2026-12-18 13:20:56.508', level: 'INFO', category: 'scan', message: 'Scan done', details: [] },
    {
      time: '2026-12-18 13:21:02.114',
      level: 'ERROR',
      category: 'git',
      message: 'git push failed',
      details: ['fatal: unable to access', 'remote: denied'],
    },
    { time: '2026-12-18 13:21:05.000', level: 'WARN', category: 'move', message: 'Item skipped', details: [] },
  ],
  categories: ['git', 'move', 'scan'],
}

async function open() {
  const w = mount(LogPanel, { attachTo: document.body })
  await flushPromises()
  return w
}

type Wrapper = Awaited<ReturnType<typeof open>>
const rows = (w: Wrapper) =>
  w.findAll('tbody tr.entry').map((r) => r.findAll('td').map((c) => c.text().replace(/\s+/g, ' ')))
const selects = (w: Wrapper) => w.findAll('select')

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  vi.spyOn(api, 'logs').mockResolvedValue(VIEW)
})

describe('journal', () => {
  it("lit les dernières lignes à l'ouverture et les affiche en quatre colonnes, la plus récente en haut", async () => {
    const w = await open()
    expect(api.logs).toHaveBeenCalledWith({ level: 'debug', category: '' })
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['Time', 'Level', 'Category', 'Message'])
    expect(rows(w)).toEqual([
      ['2026-12-18 13:21:05.000', 'Warning', 'move', 'Item skipped'],
      ['2026-12-18 13:21:02.114', 'Error', 'git', 'git push failed Details (2)'],
      ['2026-12-18 13:20:56.508', 'Information', 'scan', 'Scan done'],
    ])
  })

  it("colore l'erreur en rouge d'erreur et l'avertissement en jaune, pas l'information", async () => {
    const w = await open()
    const level = (i: number) => w.findAll('tbody tr.entry')[i].findAll('td')[1].classes()
    expect(level(0)).toContain('warn')
    expect(level(1)).toContain('error-text')
    expect(level(2)).not.toContain('warn')
    expect(level(2)).not.toContain('error-text')
  })

  it('replie les lignes de suite sous leur entrée et les déplie par un bouton encadré', async () => {
    const w = await open()
    const button = w.get('tbody tr.entry button')
    expect(button.classes()).not.toContain('ghost')
    expect(button.classes()).toContain('small')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(w.find('tbody tr.details').exists()).toBe(false)
    await button.trigger('click')
    expect(button.attributes('aria-expanded')).toBe('true')
    const details = w.findAll('tbody tr')
    expect(details[2].classes()).toContain('details')
    expect(details[2].text()).toBe('fatal: unable to access\nremote: denied')
    await button.trigger('click')
    expect(w.find('tbody tr.details').exists()).toBe(false)
  })

  it('filtre par niveau minimal, nommé comme tel, et par catégorie, proposées par le backend', async () => {
    const w = await open()
    const [level, category] = selects(w)
    expect(level.findAll('option').map((o) => [o.attributes('value'), o.text()])).toEqual([
      ['error', 'Error only'],
      ['warn', 'Warning and more serious'],
      ['info', 'Information and more serious'],
      ['debug', 'Debug and more serious'],
    ])
    expect(w.get('p.hierarchy').classes()).toContain('faint')
    expect(w.get('p.hierarchy').text()).toBe(
      'Levels, from the most to the least serious: Error > Warning > Information > Debug.',
    )
    expect(category.findAll('option').map((o) => [o.attributes('value'), o.text()])).toEqual([
      ['', 'All categories'],
      ['git', 'git'],
      ['move', 'move'],
      ['scan', 'scan'],
    ])
    await level.setValue('warn')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'warn', category: '' })
    await category.setValue('git')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'warn', category: 'git' })
    expect(w.findAll('label > span').map((s) => s.text())).toEqual(['Minimum level', 'Category'])
  })

  it('relit le journal par Actualiser et replie les lignes de suite', async () => {
    const w = await open()
    await w.get('tbody tr.entry button').trigger('click')
    const refresh = w.findAll('.filters button').find((b) => b.text() === 'Refresh')!
    // taille normale, à la hauteur des listes de filtres, comme « Select all » de l'onglet Personnages
    expect(refresh.classes()).not.toContain('ghost')
    expect(refresh.classes()).not.toContain('small')
    await refresh.trigger('click')
    await flushPromises()
    expect(api.logs).toHaveBeenCalledTimes(2)
    expect(w.find('tbody tr.details').exists()).toBe(false)
  })

  it('ouvre le dossier des journaux par un bouton à texte encadré', async () => {
    const openFolder = vi.spyOn(api, 'openLogFolder').mockResolvedValue(undefined)
    const w = await open()
    const button = w.findAll('.filters button').find((b) => b.text() === 'Open the logs folder')!
    expect(button.classes()).not.toContain('ghost')
    expect(button.classes()).not.toContain('small')
    await button.trigger('click')
    await flushPromises()
    expect(openFolder).toHaveBeenCalledOnce()
    expect(store.toasts).toEqual([])
  })

  it("signale l'échec de l'ouverture du dossier", async () => {
    vi.spyOn(api, 'openLogFolder').mockRejectedValue(new ApiError(500, 'ERROR', 'Explorer failed'))
    const w = await open()
    await w.findAll('.filters button')[1].trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Explorer failed']])
  })

  it('dit quand il n’y a aucune ligne', async () => {
    vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    expect(w.find('table').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe('No lines')
  })

  it('affiche le chargement en cours', () => {
    vi.spyOn(api, 'logs').mockReturnValue(new Promise(() => {}))
    const w = mount(LogPanel)
    expect(w.get('.empty').text()).toBe('Loading…')
  })

  it("affiche l'erreur de lecture en texte d'erreur, puis l'efface à la lecture suivante", async () => {
    vi.spyOn(api, 'logs').mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    expect(w.get('p.error-text').text()).toBe('Could not read the log: Backend unreachable')
    expect(w.find('table').exists()).toBe(false)
    await w.findAll('.filters button')[0].trigger('click')
    await flushPromises()
    expect(w.find('p.error-text').exists()).toBe(false)
    expect(rows(w)).toHaveLength(3)
  })

  it('les affiche en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['Heure', 'Niveau', 'Catégorie', 'Message'])
    expect(w.findAll('.filters button').map((b) => b.text())).toEqual([
      'Actualiser',
      'Ouvrir le dossier des journaux',
    ])
    expect(w.findAll('label > span').map((s) => s.text())).toEqual(['Niveau minimal', 'Catégorie'])
    expect(selects(w)[0].findAll('option').map((o) => o.text())).toEqual([
      'Erreur seulement',
      'Avertissement et plus graves',
      'Information et plus graves',
      'Débogage et plus graves',
    ])
    expect(w.get('p.hierarchy').text()).toBe(
      'Niveaux, du plus grave au moins grave : Erreur > Avertissement > Information > Débogage.',
    )
    expect(selects(w)[1].findAll('option')[0].text()).toBe('Toutes les catégories')
    expect(w.get('tbody tr.entry button').text()).toBe('Détails (2)')
  })

  it('les affiche en français, vide ou en erreur', async () => {
    store.status = { language: 'fr' } as Status
    const logs = vi.spyOn(api, 'logs').mockResolvedValueOnce({ entries: [], categories: [] })
    const w = await open()
    expect(w.get('.empty').text()).toBe('Aucune ligne')
    logs.mockRejectedValueOnce(new Error('Panne'))
    await w.findAll('.filters button')[0].trigger('click')
    await flushPromises()
    expect(w.get('p.error-text').text()).toBe('Impossible de lire le journal : Panne')
  })
})
