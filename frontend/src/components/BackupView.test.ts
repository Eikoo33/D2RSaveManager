import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type BackupOverview, type Status } from '../api'
import { store } from '../store'
import BackupView from './BackupView.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
  vi.spyOn(api, 'backupCopies').mockResolvedValue([])
})

/** l'onglet Sauvegardes, le panneau Paramétrage (testé à part) remplacé par un bouchon */
const view = () => mount(BackupView, { global: { stubs: { BackupSettings: true } } })

const tabs = (w: ReturnType<typeof view>) => w.findAll('[role="tab"]')
const selected = (w: ReturnType<typeof view>) =>
  tabs(w)
    .filter((b) => b.attributes('aria-selected') === 'true')
    .map((b) => b.text())

describe('BackupView', () => {
  it('ouvre le sous-onglet Restauration par défaut, avant Paramétrage', () => {
    const w = view()
    expect(w.find('[role="tablist"]').exists()).toBe(true)
    expect(tabs(w).map((b) => b.text())).toEqual(['Restore', 'Settings'])
    expect(selected(w)).toEqual(['Restore'])
    expect(w.find('[role="tabpanel"] .backup-restore').exists()).toBe(true)
    expect(w.findComponent({ name: 'BackupSettings' }).exists()).toBe(false)
  })

  it('passe au sous-onglet Paramétrage et le mémorise', async () => {
    const w = view()
    await tabs(w)[1].trigger('click')
    expect(selected(w)).toEqual(['Settings'])
    expect(w.find('[role="tabpanel"]').findComponent({ name: 'BackupSettings' }).exists()).toBe(true)
    expect(w.find('.backup-restore').exists()).toBe(false)
    expect(localStorage.getItem('backupTab')).toBe('settings')
    await tabs(w)[0].trigger('click')
    expect(selected(w)).toEqual(['Restore'])
    expect(localStorage.getItem('backupTab')).toBe('restore')
  })

  it('rouvre le dernier sous-onglet choisi', () => {
    localStorage.setItem('backupTab', 'settings')
    expect(selected(view())).toEqual(['Settings'])
  })

  it('ignore un sous-onglet mémorisé inconnu', () => {
    localStorage.setItem('backupTab', 'bidon')
    expect(selected(view())).toEqual(['Restore'])
  })

  it('affiche les libellés en français', () => {
    store.status = { language: 'fr' } as Status
    expect(tabs(view()).map((b) => b.text())).toEqual(['Restauration', 'Paramétrage'])
  })

  it('garde la saisie non enregistrée des réglages après un aller-retour par Restauration', async () => {
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ dir: '/backups', gitMessage: '' } as BackupOverview)
    vi.spyOn(api, 'backupRuns').mockResolvedValue({ items: [], total: 0, page: 0, size: 20 })
    const w = mount(BackupView)
    await tabs(w)[1].trigger('click')
    await flushPromises()
    await w.find('label.field input[type="text"]').setValue('/en/cours')
    await tabs(w)[0].trigger('click')
    expect(w.find('label.field input[type="text"]').exists()).toBe(false)
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect((w.find('label.field input[type="text"]').element as HTMLInputElement).value).toBe('/en/cours')
    expect(backup).toHaveBeenCalledTimes(2)
  })
})
