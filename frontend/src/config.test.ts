import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type BackupOverview, type Settings } from './api'
import { config, ensureConfig, saveSettings } from './config'

const SETTINGS = { language: 'en', logLevel: 'info', gameModeLocked: false } as Settings
const BACKUP = { dir: 'D:/copies', gitMessage: 'Backup {trigger}' } as BackupOverview

beforeEach(() => {
  config.loaded = false
  config.settings = null
  config.backup = null
})

describe('chargement de la configuration', () => {
  it('lit les réglages et ceux des sauvegardes une seule fois', async () => {
    const settings = vi.spyOn(api, 'settings').mockResolvedValue(SETTINGS)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig()
    await ensureConfig()
    expect(config.settings).toEqual(SETTINGS)
    expect(config.backup).toEqual(BACKUP)
    expect(settings).toHaveBeenCalledTimes(1)
    expect(backup).toHaveBeenCalledTimes(1)
  })

  it('backend injoignable : rien n’est gardé, le prochain appel réessaie', async () => {
    const settings = vi.spyOn(api, 'settings').mockRejectedValue(new Error('Backend injoignable'))
    vi.spyOn(api, 'backup').mockResolvedValue(BACKUP)
    await ensureConfig()
    expect(config.settings).toBeNull()
    expect(config.backup).toBeNull()
    settings.mockResolvedValue(SETTINGS)
    await ensureConfig()
    expect(config.settings).toEqual(SETTINGS)
    expect(config.backup).toEqual(BACKUP)
    expect(settings).toHaveBeenCalledTimes(2)
  })
})

describe('enregistrement des réglages', () => {
  it('garde la réponse, sans relire les sauvegardes si la langue ne change pas', async () => {
    config.settings = SETTINGS
    config.backup = BACKUP
    const saved = { ...SETTINGS, logLevel: 'debug' } as Settings
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    const backup = vi.spyOn(api, 'backup')
    expect(await saveSettings({ logLevel: 'debug' })).toEqual(saved)
    expect(save).toHaveBeenCalledWith({ logLevel: 'debug' })
    expect(config.settings).toEqual(saved)
    expect(config.backup).toEqual(BACKUP)
    expect(backup).not.toHaveBeenCalled()
  })

  it('relit les réglages des sauvegardes quand la langue change (message de commit par défaut)', async () => {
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
