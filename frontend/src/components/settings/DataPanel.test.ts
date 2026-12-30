/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type DataImportInspection, type Status } from '../../api'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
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

/** chooses `file` in the file field of the panel */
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

const items = (w: ReturnType<typeof mount>, list: string) => w.findAll(`${list} li`).map((li) => li.text())

describe('Data tab', () => {
  it('has three blocks: Export, Import, where the files are', () => {
    const w = mount(DataPanel)
    expect(w.findAll('section > h4.group-title').map((title) => title.text())).toEqual([
      'Export',
      'Import',
      'Where the files are',
    ])
    store.status!.language = 'fr'
    expect(mount(DataPanel).findAll('section > h4').map((title) => title.text())).toEqual([
      'Export',
      'Import',
      'Où sont les fichiers',
    ])
  })

  it('lists what the export holds and what it does not hold, the saves included', () => {
    const w = mount(DataPanel)
    expect(w.findAll('.export h5').map((title) => title.text())).toEqual([
      'The export holds',
      'The export does not hold',
    ])
    expect(items(w, '.held')).toEqual([
      'the settings',
      'the collections, with the dated collections and the trophies',
      'the favourite lists',
      'the histories of the scans and backups',
      'the log of the overlay',
    ])
    expect(items(w, '.left-out')).toEqual([
      'the move buffer',
      'the versions set aside',
      'the log of the application',
      'the saves',
    ])
    store.status!.language = 'fr'
    const fr = mount(DataPanel)
    expect(fr.findAll('.export h5').map((title) => title.text())).toEqual([
      "L'export contient",
      "L'export ne contient pas",
    ])
    expect(items(fr, '.held')).toEqual([
      'les réglages',
      'les collections, avec les collections datées et les trophées',
      'les listes de favoris',
      'les historiques des scans et des backups',
      "le journal de l'overlay",
    ])
    expect(items(fr, '.left-out')).toEqual([
      'le tampon de déplacement',
      'les versions mises de côté',
      "le journal de l'application",
      'les sauvegardes du jeu',
    ])
  })

  it('downloads the export with the main button of the tab: the backend names the file', async () => {
    const w = mount(DataPanel)
    const link = w.get<HTMLAnchorElement>('a[download]')
    expect([link.attributes('href'), link.attributes('download')]).toEqual(['/api/data/export', ''])
    expect(link.isVisible()).toBe(false)
    const click = vi.spyOn(link.element, 'click').mockImplementation(() => {})
    const button = w.get('.export button.primary')
    expect(button.text()).toBe('Export the data…')
    expect(button.getComponent(ButtonIcon).props('name')).toBe('exportFile')
    expect(w.get('.export .field-hint').text()).toBe('One zip file, downloaded by the browser.')
    await button.trigger('click')
    expect(click).toHaveBeenCalledOnce()
  })

  it('says the rule of the import before a file is chosen', () => {
    const w = mount(DataPanel)
    expect(w.get('.import p').text()).toBe(
      'Choose a zip made by the export. A window then lists what it holds and what it replaces. ' +
        'Nothing is written before you confirm.',
    )
    expect(w.get('.import .replaces').text()).toBe(
      'The files listed replace those of the application, without a copy of what they replace. ' +
        'What the file does not hold is kept.',
    )
    expect(w.get('.import .replaces b').text()).toBe('without a copy of what they replace')
    store.status!.language = 'fr'
    expect(mount(DataPanel).get('.import .replaces').text()).toBe(
      "Les fichiers listés remplacent ceux de l'application, sans copie de ce qu'ils remplacent. " +
        'Ce que le fichier ne contient pas est gardé.',
    )
  })

  it('says where the files are, and opens the folder of the logs', async () => {
    const openFolder = vi.spyOn(api, 'openLogFolder').mockResolvedValueOnce(undefined)
    const w = mount(DataPanel)
    expect(w.get('.files p').text()).toBe(
      'The data folder holds the settings, the collections, the favourite lists, the histories and the logs. ' +
        'The logs folder is its logs sub-folder.',
    )
    expect(w.get('.files code').text()).toBe('logs')
    const button = w.get('.files button')
    expect(button.text()).toBe('Open the logs folder')
    const icon = button.getComponent(ButtonIcon)
    expect(icon.props('name')).toBe('openFolder')
    expect(icon.element.parentElement).toBe(button.element)
    await button.trigger('click')
    await flushPromises()
    expect(openFolder).toHaveBeenCalledOnce()
    expect(store.toasts).toEqual([])
    openFolder.mockRejectedValue(new ApiError(500, 'ERROR', 'Explorer failed'))
    await button.trigger('click')
    await flushPromises()
    expect(store.toasts.map((toast) => [toast.kind, toast.text])).toEqual([['error', 'Explorer failed']])
  })

  it('Import data… opens the file picker, zip files only', async () => {
    const w = mount(DataPanel, { attachTo: document.body })
    const input = w.get<HTMLInputElement>('input[type="file"]')
    expect(input.attributes('accept')).toBe('.zip,application/zip')
    const click = vi.spyOn(input.element, 'click')
    const button = w.get('.import button')
    expect(button.text()).toBe('Import data…')
    expect(button.getComponent(ButtonIcon).props('name')).toBe('importFile')
    await button.trigger('click')
    expect(click).toHaveBeenCalledOnce()
  })

  it('a chosen file is inspected, nothing is written, then the window shows what it holds', async () => {
    const inspect = vi.spyOn(api, 'inspectDataImport').mockResolvedValue(INSPECTION)
    const run = vi.spyOn(api, 'importData')
    const w = mount(DataPanel, { attachTo: document.body })
    await choose(w, ZIP)
    await flushPromises()
    expect(inspect).toHaveBeenCalledWith(ZIP)
    expect(run).not.toHaveBeenCalled()
    const dialog = w.getComponent(DataImportDialog)
    expect(dialog.props()).toEqual({ file: ZIP, inspection: INSPECTION })
    // the field is emptied: the same file can be chosen again
    expect(w.get<HTMLInputElement>('input[type="file"]').element.value).toBe('')
    dialog.vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(DataImportDialog).exists()).toBe(false)
  })

  it('no file chosen: nothing is sent', async () => {
    const inspect = vi.spyOn(api, 'inspectDataImport')
    const w = mount(DataPanel)
    await choose(w, null)
    expect(inspect).not.toHaveBeenCalled()
  })

  it('during the inspection, the export and the import are disabled and the tab says so', async () => {
    let done!: (i: DataImportInspection) => void
    vi.spyOn(api, 'inspectDataImport').mockReturnValue(new Promise((r) => (done = r)))
    const w = mount(DataPanel)
    const disabled = () =>
      w.findAll<HTMLButtonElement>('.export button, .import button').map((button) => button.element.disabled)
    expect(disabled()).toEqual([false, false])
    await choose(w, ZIP)
    expect(w.get('.import .progress').text()).toBe('Reading the file…')
    expect(disabled()).toEqual([true, true])
    done(INSPECTION)
    await flushPromises()
    expect(w.find('.progress').exists()).toBe(false)
    expect(disabled()).toEqual([false, false])
  })

  it('inspection refused: the message in the tab, without a window; a new try clears it', async () => {
    const inspect = vi
      .spyOn(api, 'inspectDataImport')
      .mockRejectedValue(new ApiError(400, 'DATA_IMPORT_NOT_AN_EXPORT', 'Ce fichier n’est pas un export.'))
    const w = mount(DataPanel)
    await choose(w, ZIP)
    await flushPromises()
    expect(w.get('.import .inspect-error.error-text').text()).toBe('Ce fichier n’est pas un export.')
    expect(w.findComponent(DataImportDialog).exists()).toBe(false)
    inspect.mockReturnValue(new Promise(() => {}))
    await choose(w, ZIP)
    expect(w.find('.inspect-error').exists()).toBe(false)
  })
})
