import { reactive } from 'vue'
import { api, ApiError, type BackupOverview, type BackupSettings, type Settings } from './api'

/**
 * Configuration kept by the front end: the settings and the ones of the backups. They are read once when the interface
 * loads (`ensureConfig`). They are then replaced by the answer of a save, or read again when the status announces
 * another version of the settings (changed elsewhere). The views read them here instead of asking again for
 * `GET /api/settings`, or for the settings of `GET /api/backup`, at each display.
 */
export const config = reactive({
  /** true once the configuration is read */
  loaded: false,
  settings: null as Settings | null,
  backup: null as BackupSettings | null,
  /**
   * version of the kept settings (a single counter for the settings and the ones of the backups), sent by each save;
   * undefined as long as they are not read
   */
  version: undefined as number | undefined,
})

/**
 * reads the settings and the ones of the backups; a failure (backend stopped) keeps the configuration and allows
 * another try
 */
async function readConfig() {
  try {
    const [settings, backup] = await Promise.all([api.settings(), api.backup()])
    // read on either side of a change made elsewhere: nothing is kept, they are read again at the next status
    if (settings.settingsVersion !== backup.settingsVersion) return
    config.settings = settings
    config.backup = backup
    config.version = settings.settingsVersion
    config.loaded = true
  } catch {
    // backend stopped: the banner of the header already says so
  }
}

/**
 * Reads the configuration if it is not read yet, or if `version` (the one of the status) is not the one kept: changed
 * elsewhere, or backend restarted (the counter starts again from 1). After a failure, the next call tries again.
 */
export async function ensureConfig(version: number | undefined) {
  if (config.loaded && version === config.version) return
  await readConfig()
}

/**
 * Reads the configuration again whatever its version: after an import of the data, whose answer does not carry the
 * settings. A failure keeps the configuration, like `ensureConfig`.
 */
export const reloadConfig = readConfig

/** refusal of a save: the settings have changed since the version sent */
export function settingsChanged(e: unknown): boolean {
  return e instanceof ApiError && e.code === 'SETTINGS_CHANGED'
}

/** save refused because the settings have changed elsewhere: the configuration is read again, the refusal passed on */
async function rereadIfChanged<T>(save: Promise<T>): Promise<T> {
  try {
    return await save
  } catch (e) {
    if (settingsChanged(e)) await readConfig()
    throw e
  }
}

/**
 * Saves settings and keeps the answer. Another language changes the default commit message of the backups (the backend
 * replaces the one that followed the old language): their settings are then read again. The version kept stays the one
 * of the answer: if another change slipped in before this reading, the next status announces another version and
 * everything is read again.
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
 * Saves the settings of the backups and keeps the answer. The other settings are unchanged and stay the ones of the
 * version sent: the version of the answer is valid for both.
 */
export async function saveBackup(patch: Partial<BackupSettings>): Promise<BackupOverview> {
  const backup = await rereadIfChanged(api.saveBackup({ ...patch, settingsVersion: config.version }))
  config.backup = backup
  config.version = backup.settingsVersion
  return backup
}
