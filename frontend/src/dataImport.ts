import { api, ApiError, type DataImportResult, type DatedChoice } from './api'
import { reloadConfig } from './config'
import { changed, refreshStatus } from './store'

/**
 * Reads again what the front end keeps, after an import that wrote something: the settings (`config.ts`; the answer of
 * the import does not carry them), the status (its language gives the one of the interface), then `changed()`. Each
 * view that follows `store.revision` then reads its data again (collection, favourite lists, histories, sheets), a
 * hidden view at its next display.
 */
async function rereadAll(): Promise<void> {
  await reloadConfig()
  await refreshStatus()
  changed()
}

/**
 * Imports the export zip `zip` and returns what was written. `dated`: the choice between the dated collections of the
 * zip and the current ones, a single one for the whole zip. A successful import reads everything again. So does an
 * import stopped while writing (`DATA_IMPORT_WRITE_FAILED`: files may have been replaced); the error is then thrown.
 * The other refusals wrote nothing: nothing is read again.
 */
export async function importData(zip: Blob, dated?: DatedChoice): Promise<DataImportResult> {
  try {
    const result = await api.importData(zip, dated)
    await rereadAll()
    return result
  } catch (e) {
    if (e instanceof ApiError && e.code === 'DATA_IMPORT_WRITE_FAILED') await rereadAll()
    throw e
  }
}
