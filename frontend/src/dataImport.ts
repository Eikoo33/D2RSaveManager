import { api, ApiError, type DataImportResult, type DatedChoice } from './api'
import { reloadConfig } from './config'
import { changed, refreshStatus } from './store'

/**
 * Relit ce que le front garde après un import qui a écrit : les réglages (`config.ts` ; la réponse de l'import ne les
 * porte pas), le statut (sa langue fait celle de l'interface), puis `changed()` : chaque vue qui suit `store.revision`
 * se relit (collection, listes de favoris, historiques, fiches), une vue cachée à son prochain affichage.
 */
async function rereadAll(): Promise<void> {
  await reloadConfig()
  await refreshStatus()
  changed()
}

/**
 * Importe le zip d'export `zip` et renvoie ce qui a été écrit. `dated` : le choix entre les collections datées du zip et
 * celles en cours, un seul pour tout le zip. Un import réussi, et un import arrêté pendant l'écriture
 * (`DATA_IMPORT_WRITE_FAILED` : des fichiers ont pu être remplacés), relisent tout ; l'erreur est ensuite levée. Les
 * autres refus n'ont rien écrit : rien n'est relu.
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
