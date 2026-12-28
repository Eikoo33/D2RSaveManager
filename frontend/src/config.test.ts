/** @module-tag unit */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings } from './api'
import { config, ensureConfig, reloadConfig, saveBackup, saveSettings, settingsChanged } from './config'

const SETTINGS = { language: 'en', logLevel: 'info', gameModeLocked: false, settingsVersion: 3 } as Settings
const BACKUP = { dir: 'D:/copies', gitMessage: 'Backup {trigger}', settingsVersion: 3 } as BackupOverview

beforeEach(() => {
  config.loaded = false
  config.settings = null
  config.backup = null
  config.version = undefined
})

describe('loading of the configuration', () => {
  it('reads the settings and the ones of the backups only once', async () => {
    const settings = vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    await ensureConfig(3)
    expect(config.settings).toEqual(SETTINGS)
    expect(config.backup).toEqual(BACKUP)
    expect(settings).toHaveBeenCalledTimes(1)
    expect(backup).toHaveBeenCalledTimes(1)
  })

  // status not read yet: unknown version
  it('backend unreachable: nothing is kept, the next call tries again', async () => {
    const settings = vi.spyOn(api, 'settings').mockRejectedValue(new Error('Backend injoignable'))
    vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(undefined)
    expect(config.settings).toBeNull()
    expect(config.backup).toBeNull()
    settings.mockResolvedValue(SETTINGS)
    await ensureConfig(undefined)
    expect(config.settings).toEqual(SETTINGS)
    expect(config.backup).toEqual(BACKUP)
    expect(settings).toHaveBeenCalledTimes(2)
  })
})

describe('forced reading', () => {
  it('reads the settings and the backups again even at the kept version (files replaced by an import)', async () => {
    const settings = vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    const imported = { ...SETTINGS, language: 'fr' } as Settings
    settings.mockResolvedValue(imported)
    await reloadConfig()
    expect(config.settings).toEqual(imported)
    expect(settings).toHaveBeenCalledTimes(2)
    expect(backup).toHaveBeenCalledTimes(2)
  })
})

describe('version of the settings in the status', () => {
  it('reads the configuration again when the version differs from the one kept, not when it is the same', async () => {
    const settings = vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    await ensureConfig(3)
    expect(settings).toHaveBeenCalledTimes(1)
    // counter started again from 1 (backend restarted): a smaller version is a change too
    const newer = { ...SETTINGS, logLevel: 'debug', settingsVersion: 1 } as Settings
    settings.mockResolvedValue(newer)
    backup.mockResolvedValue({ ...BACKUP, settingsVersion: 1 })
    await ensureConfig(1)
    expect(config.settings).toEqual(newer)
    expect(config.version).toBe(1)
    await ensureConfig(1)
    expect(settings).toHaveBeenCalledTimes(2)
    expect(backup).toHaveBeenCalledTimes(2)
  })

  it('failed reading: the kept configuration stays and is read again at the next status', async () => {
    const settings = vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    settings.mockRejectedValue(new Error('Backend injoignable'))
    await ensureConfig(4)
    expect(config.settings).toEqual(SETTINGS)
    expect(config.version).toBe(3)
    await ensureConfig(4)
    expect(settings).toHaveBeenCalledTimes(3)
  })

  it('settings and backups read on either side of a change: nothing is kept', async () => {
    vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ ...BACKUP, settingsVersion: 4 })
    await ensureConfig(4)
    expect(config.loaded).toBe(false)
    expect(config.settings).toBeNull()
    backup.mockResolvedValue({ ...BACKUP, settingsVersion: 3 })
    await ensureConfig(4)
    expect(config.settings).toEqual(SETTINGS)
    expect(config.version).toBe(3)
  })
})

describe('saving the settings', () => {
  it('sends the version of the settings read, then keeps the one of the answer', async () => {
    vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue({ ...SETTINGS, settingsVersion: 4 })
    await saveSettings({ logLevel: 'debug' })
    expect(save).toHaveBeenCalledWith({ logLevel: 'debug', settingsVersion: 3 })
    await saveSettings({ logLevel: 'info' })
    expect(save).toHaveBeenLastCalledWith({ logLevel: 'info', settingsVersion: 4 })
  })

  it('keeps the answer, without reading the backups again if the language does not change', async () => {
    config.settings = SETTINGS
    config.backup = BACKUP
    const saved = { ...SETTINGS, logLevel: 'debug' } as Settings
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    const backup = vi.spyOn(api, 'backup')
    expect(await saveSettings({ logLevel: 'debug' })).toEqual(saved)
    expect(save).toHaveBeenCalledWith({ logLevel: 'debug', settingsVersion: undefined })
    expect(config.settings).toEqual(saved)
    expect(config.backup).toEqual(BACKUP)
    expect(backup).not.toHaveBeenCalled()
  })

  it('reads the settings of the backups again when the language changes (default commit message)', async () => {
    config.settings = SETTINGS
    config.backup = BACKUP
    const saved = { ...SETTINGS, language: 'fr' } as Settings
    vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    const french = { ...BACKUP, gitMessage: 'Copie {trigger}' }
    vi.spyOn(api, 'backup').mockResolvedValue(french)
    await saveSettings({ language: 'fr' })
    expect(config.settings).toEqual(saved)
    expect(config.backup).toEqual(french)
  })
})

describe('saving the settings of the backups', () => {
  it('sends the kept version, keeps the answer and its version', async () => {
    config.settings = SETTINGS
    config.backup = BACKUP
    config.version = 3
    const saved = { ...BACKUP, dir: 'E:/copies', settingsVersion: 4 }
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue(saved)
    expect(await saveBackup({ dir: 'E:/copies' })).toEqual(saved)
    expect(save).toHaveBeenCalledWith({ dir: 'E:/copies', settingsVersion: 3 })
    expect(config.backup).toEqual(saved)
    expect(config.settings).toEqual(SETTINGS)
    expect(config.version).toBe(4)
  })
})

describe('settings changed elsewhere (SETTINGS_CHANGED)', () => {
  const REFUSED = new ApiError(409, 'SETTINGS_CHANGED', 'Les réglages ont été modifiés ailleurs')
  const NEWER = { ...SETTINGS, logLevel: 'warn', settingsVersion: 5 } as Settings
  const NEWER_BACKUP = { ...BACKUP, dir: 'F:/copies', settingsVersion: 5 }

  beforeEach(async () => {
    vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig(3)
    vi.mocked(api.settings).mockResolvedValue(NEWER)
    vi.mocked(api.backup).mockResolvedValue(NEWER_BACKUP)
  })

  it('settings refused: the configuration is read again, the refusal passed on', async () => {
    vi.spyOn(api, 'saveSettings').mockRejectedValue(REFUSED)
    await expect(saveSettings({ logLevel: 'debug' })).rejects.toBe(REFUSED)
    expect(config.settings).toEqual(NEWER)
    expect(config.backup).toEqual(NEWER_BACKUP)
    expect(config.version).toBe(5)
  })

  it('settings of the backups refused: the configuration is read again, the refusal passed on', async () => {
    vi.spyOn(api, 'saveBackup').mockRejectedValue(REFUSED)
    await expect(saveBackup({ dir: 'E:/copies' })).rejects.toBe(REFUSED)
    expect(config.settings).toEqual(NEWER)
    expect(config.backup).toEqual(NEWER_BACKUP)
  })

  it('other error: nothing is read again', async () => {
    const other = new ApiError(400, 'BAD', 'Dossier introuvable')
    vi.spyOn(api, 'saveSettings').mockRejectedValue(other)
    await expect(saveSettings({ savesDir: 'X:' })).rejects.toBe(other)
    expect(config.settings).toEqual(SETTINGS)
    expect(api.settings).toHaveBeenCalledTimes(1)
  })

  it('recognises the refusal, and only it', () => {
    expect(settingsChanged(REFUSED)).toBe(true)
    expect(settingsChanged(new ApiError(400, 'BAD', 'x'))).toBe(false)
    expect(settingsChanged(new Error('x'))).toBe(false)
  })
})
