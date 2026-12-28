/** @module-tag unit */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type ApiErrorCode,
  type BackupOverview,
  type DataImportResult,
  type Settings,
  type Status,
} from './api'
import { config } from './config'
import { importData } from './dataImport'
import { lang } from './i18n'
import { store } from './store'

const ZIP = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/zip' })
const RESULT: DataImportResult = {
  settings: true,
  collections: 2,
  favouriteLists: 1,
  histories: 2,
  datedCollections: [],
  trophies: [],
}
const IMPORTED = { language: 'fr', settingsVersion: 4 } as Settings

/** settings and status that the backend answers after the import */
function stubReads() {
  return {
    settings: vi.spyOn(api, 'settings').mockResolvedValue(IMPORTED),
    backup: vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 4 } as BackupOverview),
    status: vi.spyOn(api, 'status').mockResolvedValue({ language: 'fr' } as Status),
  }
}

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  config.settings = { language: 'en', settingsVersion: 3 } as Settings
  config.version = 3
})

describe('import of the data', () => {
  it('sends the zip, then reads the settings, the status and the views again; returns what was written', async () => {
    const send = vi.spyOn(api, 'importData').mockResolvedValue(RESULT)
    const reads = stubReads()
    await expect(importData(ZIP)).resolves.toEqual(RESULT)
    expect(send).toHaveBeenCalledWith(ZIP, undefined)
    expect(config.settings).toEqual(IMPORTED)
    expect(reads.backup).toHaveBeenCalled()
    // the language of the interface follows the imported settings, without reloading the page
    expect(lang.value).toBe('fr')
    expect(store.revision).toBe(1)
  })

  it('passes on the choice of the dated collection', async () => {
    const send = vi.spyOn(api, 'importData').mockResolvedValue(RESULT)
    stubReads()
    await importData(ZIP, 'keep')
    expect(send).toHaveBeenCalledWith(ZIP, 'keep')
  })

  it('writing partly done (DATA_IMPORT_WRITE_FAILED): reads everything again too, then throws the error', async () => {
    const error = new ApiError(500, 'DATA_IMPORT_WRITE_FAILED', 'Écriture impossible')
    vi.spyOn(api, 'importData').mockRejectedValue(error)
    const reads = stubReads()
    await expect(importData(ZIP)).rejects.toBe(error)
    expect(reads.settings).toHaveBeenCalled()
    expect(reads.status).toHaveBeenCalled()
    expect(store.revision).toBe(1)
  })

  it.each(['BACKUP_RUNNING', 'BACKUP_DELETION_RUNNING', 'DATED_COLLECTION_CHOICE_REQUIRED'] satisfies ApiErrorCode[])(
    'refusal without writing (%s, like a refused file or an import in progress): nothing is read again',
    async (code) => {
      const error = new ApiError(409, code, 'Un travail est en cours')
      vi.spyOn(api, 'importData').mockRejectedValue(error)
      const reads = stubReads()
      await expect(importData(ZIP)).rejects.toBe(error)
      expect(reads.settings).not.toHaveBeenCalled()
      expect(reads.status).not.toHaveBeenCalled()
      expect(store.revision).toBe(0)
    },
  )
})
