import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type DataImportInspection, type Status } from '../api'
import { store } from '../store'
import DataImportDialog from './DataImportDialog.vue'
import DataPanel from './DataPanel.vue'

const ZIP = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/x-zip-compressed' })
const INSPECTION: DataImportInspection = {
  exportedAt: Date.UTC(2026, 11, 20, 14, 5),
  applicationVersion: '1.4.0',
  settings: false,
  collections: [],
  favouriteLists: [],
  histories: [],
  datedCollections: [],
  trophies: [],
}

/** choisit `file` dans le sélecteur de fichier du panneau */
async function choose(w: ReturnType<typeof mount>, file: File | null) {
  const input = w.get<HTMLInputElement>('input[type="file"]')
  Object.defineProperty(input.element, 'files', { value: file ? [file] : [], configurable: true })
  await input.trigger('change')
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
})

describe('panneau Données', () => {
  it('dit ce que contient l’export, collections datées et trophées compris', () => {
    const w = mount(DataPanel)
    expect(w.get('.intro').text()).toBe(
      'The export holds the settings, the collections, the favourite lists and the histories of the scans and ' +
        'backups. The collections include the dated collections and the trophies. The export does not hold the ' +
        'move buffer, the versions set aside nor the logs.',
    )
    store.status!.language = 'fr'
    const fr = mount(DataPanel)
    expect(fr.get('.intro').text()).toBe(
      "L'export contient les réglages, les collections, les listes de favoris et les historiques des scans et des " +
        'sauvegardes. Les collections comprennent les collections datées et les trophées. ' +
        "L'export ne contient ni le tampon de déplacement, ni les versions mises de côté, ni les journaux.",
    )
  })

  it('Exporter les données… est un lien de téléchargement encadré : le backend nomme le fichier', () => {
    const w = mount(DataPanel)
    const link = w.get('a.export')
    expect(link.text()).toBe('Export the data…')
    expect(link.classes()).toContain('button')
    expect(link.classes()).not.toContain('ghost')
    expect(link.attributes('href')).toBe('/api/data/export')
    expect(link.attributes('download')).toBe('')
  })

  it('Importer des données… ouvre le sélecteur de fichier, limité aux zip', async () => {
    const w = mount(DataPanel, { attachTo: document.body })
    const input = w.get<HTMLInputElement>('input[type="file"]')
    expect(input.attributes('accept')).toBe('.zip,application/zip')
    const click = vi.spyOn(input.element, 'click')
    const button = w.get('button.import')
    expect(button.text()).toBe('Import data…')
    await button.trigger('click')
    expect(click).toHaveBeenCalledOnce()
  })

  it('un fichier choisi est inspecté, rien n’est écrit, puis la fenêtre montre ce qu’il contient', async () => {
    const inspect = vi.spyOn(api, 'inspectDataImport').mockResolvedValue(INSPECTION)
    const run = vi.spyOn(api, 'importData')
    const w = mount(DataPanel, { attachTo: document.body })
    await choose(w, ZIP)
    await flushPromises()
    expect(inspect).toHaveBeenCalledWith(ZIP)
    expect(run).not.toHaveBeenCalled()
    const dialog = w.getComponent(DataImportDialog)
    expect(dialog.props()).toEqual({ file: ZIP, inspection: INSPECTION })
    // le sélecteur est vidé : le même fichier peut être choisi à nouveau
    expect(w.get<HTMLInputElement>('input[type="file"]').element.value).toBe('')
    dialog.vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(DataImportDialog).exists()).toBe(false)
  })

  it('aucun fichier choisi : rien n’est envoyé', async () => {
    const inspect = vi.spyOn(api, 'inspectDataImport')
    const w = mount(DataPanel)
    await choose(w, null)
    expect(inspect).not.toHaveBeenCalled()
  })

  it('pendant l’inspection, les boutons sont inactifs et le panneau le dit', async () => {
    let done!: (i: DataImportInspection) => void
    vi.spyOn(api, 'inspectDataImport').mockReturnValue(new Promise((r) => (done = r)))
    const w = mount(DataPanel)
    await choose(w, ZIP)
    expect(w.get('.progress').text()).toBe('Reading the file…')
    expect(w.get<HTMLButtonElement>('button.import').element.disabled).toBe(true)
    const link = w.get('a.export')
    expect(link.attributes('aria-disabled')).toBe('true')
    const click = new MouseEvent('click', { cancelable: true })
    link.element.dispatchEvent(click)
    expect(click.defaultPrevented).toBe(true)
    done(INSPECTION)
    await flushPromises()
    expect(w.find('.progress').exists()).toBe(false)
    expect(w.get<HTMLButtonElement>('button.import').element.disabled).toBe(false)
    expect(w.get('a.export').attributes('aria-disabled')).toBe('false')
  })

  it('le lien d’export suit son cours hors inspection', async () => {
    const w = mount(DataPanel)
    const click = new MouseEvent('click', { cancelable: true })
    w.get('a.export').element.dispatchEvent(click)
    expect(click.defaultPrevented).toBe(false)
  })

  it('inspection refusée : le message dans le panneau, sans fenêtre ; un nouvel essai l’efface', async () => {
    const inspect = vi
      .spyOn(api, 'inspectDataImport')
      .mockRejectedValue(new ApiError(400, 'DATA_IMPORT_NOT_AN_EXPORT', 'Ce fichier n’est pas un export.'))
    const w = mount(DataPanel)
    await choose(w, ZIP)
    await flushPromises()
    expect(w.get('.inspect-error.error-text').text()).toBe('Ce fichier n’est pas un export.')
    expect(w.findComponent(DataImportDialog).exists()).toBe(false)
    inspect.mockReturnValue(new Promise(() => {}))
    await choose(w, ZIP)
    expect(w.find('.inspect-error').exists()).toBe(false)
  })
})
