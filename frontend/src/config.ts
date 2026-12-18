import { reactive } from 'vue'
import { api, type BackupSettings, type Settings } from './api'

/**
 * Configuration gardée par le front : les réglages et ceux des sauvegardes, lus une fois au chargement de l'interface
 * (`ensureConfig`), puis remplacés seulement par la réponse d'un enregistrement. Les vues s'y lisent au lieu de
 * redemander `GET /api/settings` ou les réglages de `GET /api/backup` à chaque affichage.
 */
export const config = reactive({
  /** vrai une fois la configuration lue : `ensureConfig` ne la relit plus */
  loaded: false,
  settings: null as Settings | null,
  backup: null as BackupSettings | null,
})

/** lit la configuration si elle ne l'est pas encore ; un échec (backend arrêté) laisse le prochain appel réessayer */
export async function ensureConfig() {
  if (config.loaded) return
  try {
    const [settings, backup] = await Promise.all([api.settings(), api.backup()])
    config.settings = settings
    config.backup = backup
    config.loaded = true
  } catch {
    // backend arrêté : la bannière de l'en-tête le signale déjà
  }
}

/**
 * Enregistre des réglages et garde la réponse. Une autre langue change le message de commit par défaut des
 * sauvegardes (celui qui suivait l'ancienne langue est remplacé par le backend) : leurs réglages sont alors relus.
 */
export async function saveSettings(patch: Partial<Settings>): Promise<Settings> {
  const before = config.settings?.language
  const settings = await api.saveSettings(patch)
  config.settings = settings
  if (settings.language !== before) config.backup = await api.backup()
  return settings
}
