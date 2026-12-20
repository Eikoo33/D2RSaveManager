import { reactive } from 'vue'
import { api, ApiError, type BackupOverview, type BackupSettings, type Settings } from './api'

/**
 * Configuration gardée par le front : les réglages et ceux des sauvegardes, lus une fois au chargement de l'interface
 * (`ensureConfig`), puis remplacés par la réponse d'un enregistrement, ou relus quand le statut annonce une autre
 * version des réglages (modifiés ailleurs). Les vues s'y lisent au lieu de redemander `GET /api/settings` ou les
 * réglages de `GET /api/backup` à chaque affichage.
 */
export const config = reactive({
  /** vrai une fois la configuration lue */
  loaded: false,
  settings: null as Settings | null,
  backup: null as BackupSettings | null,
  /**
   * version des réglages gardés (un seul compteur pour les réglages et ceux des sauvegardes), envoyée par chaque
   * enregistrement ; indéfinie tant qu'ils ne sont pas lus
   */
  version: undefined as number | undefined,
})

/** lit les réglages et ceux des sauvegardes ; un échec (backend arrêté) garde la configuration et laisse réessayer */
async function readConfig() {
  try {
    const [settings, backup] = await Promise.all([api.settings(), api.backup()])
    // lus de part et d'autre d'une modification faite ailleurs : rien n'est gardé, relus au statut suivant
    if (settings.settingsVersion !== backup.settingsVersion) return
    config.settings = settings
    config.backup = backup
    config.version = settings.settingsVersion
    config.loaded = true
  } catch {
    // backend arrêté : la bannière de l'en-tête le signale déjà
  }
}

/**
 * Lit la configuration si elle ne l'est pas encore, ou si `version` (celle du statut) n'est pas celle gardée : modifiée
 * ailleurs ou backend redémarré (le compteur repart de 1). Un échec laisse le prochain appel réessayer.
 */
export async function ensureConfig(version: number | undefined) {
  if (config.loaded && version === config.version) return
  await readConfig()
}

/**
 * Relit la configuration quelle que soit sa version : après un import des données, dont la réponse ne porte pas les
 * réglages. Un échec garde la configuration, comme `ensureConfig`.
 */
export const reloadConfig = readConfig

/** refus d'un enregistrement : les réglages ont changé depuis la version envoyée */
export function settingsChanged(e: unknown): boolean {
  return e instanceof ApiError && e.code === 'SETTINGS_CHANGED'
}

/** enregistrement refusé car les réglages ont changé ailleurs : la configuration est relue, le refus transmis */
async function rereadIfChanged<T>(save: Promise<T>): Promise<T> {
  try {
    return await save
  } catch (e) {
    if (settingsChanged(e)) await readConfig()
    throw e
  }
}

/**
 * Enregistre des réglages et garde la réponse. Une autre langue change le message de commit par défaut des
 * sauvegardes (celui qui suivait l'ancienne langue est remplacé par le backend) : leurs réglages sont alors relus. La
 * version gardée reste celle de la réponse : si une autre modification s'est glissée avant cette relecture, le statut
 * suivant en annonce une autre et tout est relu.
 */
export async function saveSettings(patch: Partial<Settings>): Promise<Settings> {
  const before = config.settings?.language
  const settings = await rereadIfChanged(api.saveSettings({ ...patch, settingsVersion: config.version }))
  config.settings = settings
  config.version = settings.settingsVersion
  if (settings.language !== before) config.backup = await api.backup()
  return settings
}

/**
 * Enregistre les réglages des sauvegardes et garde la réponse. Les autres réglages, inchangés, restent ceux de la
 * version envoyée : la version de la réponse vaut pour les deux.
 */
export async function saveBackup(patch: Partial<BackupSettings>): Promise<BackupOverview> {
  const backup = await rereadIfChanged(api.saveBackup({ ...patch, settingsVersion: config.version }))
  config.backup = backup
  config.version = backup.settingsVersion
  return backup
}
