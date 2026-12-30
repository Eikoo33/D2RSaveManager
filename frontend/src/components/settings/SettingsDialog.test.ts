/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings, type Status } from '../../api'
import { LANGUAGES } from '../../i18n'
import { store } from '../../store'
import { config } from '../../config'
import { dialog } from '../../dialogs'
import SettingsDialog from './SettingsDialog.vue'

const SETTINGS: Settings = {
  savesDir: '/mnt/c/Users/moi/Saved Games/Diablo II Resurrected',
  savesDirImposed: false,
  language: 'fr',
  itemLanguage: 'en',
  scanIntervalMinutes: 5,
  muleRegex: '^Mule',
  liveScanSeconds: 0,
  showMiscItems: false,
  datedCollections: true,
  maxFloatingCards: 10,
  logLevel: 'warn',
  gameKind: 'expansion',
  hardcore: true,
  gameModeLocked: false,
  overlayOpacity: 50,
  overlayStartWithGame: true,
  overlayPlace: 'centre',
  overlayShortcut: 'Ctrl+Space',
  settingsVersion: 6,
}

/** window opened on the kept configuration */
async function open() {
  const w = mount(SettingsDialog, { attachTo: document.body })
  await flushPromises()
  return w
}

const value = (w: Awaited<ReturnType<typeof open>>, selector: string) =>
  (w.get(selector).element as HTMLInputElement | HTMLSelectElement).value

/** names of the settings: above a field, or beside a checkbox */
const LABELS = '.field-label, .check > span:not(.changed)'

enableAutoUnmount(afterEach)
afterEach(() => {
  // the window is filled from the kept configuration: it never reads the settings again
  expect(api.settings).not.toHaveBeenCalled()
})

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
  store.toasts.splice(0)
  store.revision = 0
  dialog.current = null
  config.settings = SETTINGS
  config.version = 6
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'fr', itemLanguage: 'en' } as Status)
})

describe('settings', () => {
  it('opens as a dialog, named by its title', async () => {
    const w = await open()
    const box = w.get('.dialog')
    expect([box.attributes('role'), box.attributes('aria-modal')]).toEqual(['dialog', 'true'])
    expect(w.get(`[id="${box.attributes('aria-labelledby')}"]`).text()).toBe('Settings')
  })

  it('offers in both lists one option per language of the list, with its name in its own language', async () => {
    // one more language in the list is enough to offer it
    const languages = LANGUAGES as Record<string, (typeof LANGUAGES)['en']>
    languages.xx = { ...LANGUAGES.en, name: 'Xxlingua' }
    try {
      const w = await open()
      const options = w.findAll('select').map((s) => s.findAll('option').map((o) => [o.attributes('value'), o.text()]))
      const offered = [
        ['en', 'English'],
        ['fr', 'Français'],
        ['xx', 'Xxlingua'],
      ]
      expect(options.slice(0, 2)).toEqual([offered, offered])
    } finally {
      delete languages.xx
    }
  })

  it('shows the labels and the help in the language of the interface', async () => {
    const w = await open()
    expect(w.get('h3').text()).toBe('Settings')
    expect(w.findAll(LABELS).map((s) => s.text())).toEqual([
      'Saves folder',
      'Interface language',
      'Item language',
      'Mule pattern',
      'Show miscellaneous items in the item lists',
      'Lock the game mode',
      'Dated collections',
      'Log level',
    ])
    // the application runs on Windows only: no path of another system
    expect(w.findAll('code').map((c) => c.text())).toEqual(['C:\\Users\\<you>\\Saved Games\\Diablo II Resurrected'])
    expect(w.text()).not.toContain('WSL')
    expect(w.text()).toContain(
      'Potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears and quest items. ' +
        'Hidden, they stay drawn in the layouts.',
    )
    expect(w.text()).toContain('Scan settings are in the “Scans” tab, backup settings in the “Backups” tab.')
    // text button: framed, not "ghost"
    expect(w.get('.actions button').classes()).not.toContain('ghost')
  })

  it('puts the settings in titled groups on two columns, each hint in the readable secondary colour', async () => {
    const w = await open()
    const columns = w.findAll('.columns > div').map((column) =>
      column.findAll('.group').map((group) => [
        group.get('h4.group-title').text(),
        group.findAll(LABELS).map((label) => label.text()),
      ]),
    )
    expect(columns).toEqual([
      [
        ['Saves', ['Saves folder']],
        ['Languages', ['Interface language', 'Item language']],
        ['Characters and items', ['Mule pattern', 'Show miscellaneous items in the item lists']],
      ],
      [
        ['Game mode', ['Lock the game mode']],
        ['Collection', ['Dated collections']],
        ['Log', ['Log level']],
      ],
    ])
    expect(w.find('form .faint').exists()).toBe(false)
    expect(w.text()).toContain(
      'Item language: names, types and properties of items, and the text searched in the Items tab.',
    )
  })

  it('names the groups in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(w.findAll('.group-title').map((title) => title.text())).toEqual([
      'Sauvegardes',
      'Langues',
      'Personnages et objets',
      'Mode de jeu',
      'Collection',
      'Journal',
    ])
    expect(w.text()).toContain(
      "Langue des objets : noms, types et propriétés des objets, et texte cherché dans l'onglet Items.",
    )
  })

  it('shows them in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(w.get('h3').text()).toBe('Réglages')
    expect(w.findAll('code')[0].text()).toBe('C:\\Users\\<vous>\\Saved Games\\Diablo II Resurrected')
    expect(w.text()).toContain('Motif des mules')
    expect(w.text()).toContain("Afficher les objets divers dans les listes d'objets")
    expect(w.text()).toContain(
      'Potions, tomes, parchemins, clés, flèches et carreaux, potions de lancer, oreilles et objets de quête. ' +
        'Masqués, ils restent dessinés dans les dispositions.',
    )
  })

  it('offers the four levels of the logs, from the most serious to the most detailed', async () => {
    const w = await open()
    const options = w.findAll('select')[2].findAll('option').map((o) => [o.attributes('value'), o.text()])
    expect(options).toEqual([
      ['error', 'Error'],
      ['warn', 'Warning'],
      ['info', 'Information'],
      ['debug', 'Debug'],
    ])
    expect(w.text()).toContain(
      'Events at this level and more serious ones are written (Error > Warning > Information > Debug); ' +
        'applied without a restart.',
    )
  })

  it('names the levels in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(w.text()).toContain('Niveau des journaux')
    expect(w.findAll('select')[2].findAll('option').map((o) => o.text())).toEqual([
      'Erreur',
      'Avertissement',
      'Information',
      'Débogage',
    ])
    expect(w.text()).toContain(
      'Les événements de ce niveau et des niveaux plus graves sont écrits ' +
        '(Erreur > Avertissement > Information > Débogage) ; appliqué sans redémarrage.',
    )
  })

  it('fills the form with the kept configuration', async () => {
    const w = await open()
    expect(value(w, 'input[type="text"]')).toBe(SETTINGS.savesDir)
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['fr', 'en', 'warn'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Mule')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('ticks the box of the miscellaneous items when the backend shows them', async () => {
    config.settings = { ...SETTINGS, showMiscItems: true }
    const w = await open()
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(true)
  })

  it('ticks the lock of the game mode when it is locked, and explains what it does', async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    const lock = w.get('input.lock')
    expect((lock.element as HTMLInputElement).checked).toBe(true)
    const field = lock.element.closest('.form-field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Lock the game mode')
    expect(field.querySelector('.field-hint')!.textContent!.trim()).toBe(
      'While locked, the mode shown cannot be changed: its selectors are hidden from the header.',
    )
  })

  it('explains the lock of the game mode in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await open()
    const field = w.get('input.lock').element.closest('.form-field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Verrouiller le mode de jeu')
    expect(field.querySelector('.field-hint')!.textContent!.trim()).toBe(
      "Tant qu'il est verrouillé, le mode affiché ne peut pas être changé : ses sélecteurs disparaissent de l'en-tête.",
    )
  })

  it('starts from the current language and the default pattern without a configuration, then follows it', async () => {
    config.settings = null
    const w = mount(SettingsDialog)
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['en', 'fr', 'info'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^(Mule|Toto)')
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(false)
    config.settings = SETTINGS
    await flushPromises()
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['fr', 'en', 'warn'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Mule')
    // the first reading is not a new one
    expect(w.find('.reread').exists()).toBe(false)
    // backend unreachable: the banner of the application already says so, the window adds no error
    expect(store.toasts).toEqual([])
  })

  it('reports an invalid mule pattern and refuses to save it', async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    const input = w.get('input[placeholder="^(Mule|Toto)"]')
    await input.setValue('^(Mule')
    expect(input.classes()).toContain('invalid')
    const error = w.get('.error-text').text()
    expect(error).toMatch(/^Invalid mule pattern: .*Unterminated group/)
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).not.toHaveBeenCalled()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', error]])
    expect(w.emitted('close')).toBeUndefined()
  })

  it('explains the pattern as long as it is valid', async () => {
    const w = await open()
    expect(w.get('input[placeholder="^(Mule|Toto)"]').classes()).not.toContain('invalid')
    expect(w.text()).toContain('Regular expression, case-insensitive, matched against the character name')
  })

  it('saves the settings typed, the pattern without spaces around it, then reloads and closes', async () => {
    const saved = { ...SETTINGS, savesDir: 'F:\\Saves', language: 'en' } as Settings
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    // another language: the backup settings are read again (default commit message translated)
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ gitMessage: 'Backup {trigger}' } as BackupOverview)
    const w = await open()
    await w.get('input[type="text"]').setValue('F:\\Saves')
    const [language, itemLanguage, logLevel] = w.findAll('select')
    await language.setValue('en')
    await itemLanguage.setValue('fr')
    await logLevel.setValue('debug')
    await w.get('input[placeholder="^(Mule|Toto)"]').setValue('  ^Toto  ')
    await w.get('input[type="checkbox"]').setValue(true)
    await w.get('input.lock').setValue(true)
    await w.get('form').trigger('submit')
    expect(w.get('button.primary').attributes('disabled')).toBeDefined()
    await flushPromises()
    expect(save).toHaveBeenCalledWith({
      savesDir: 'F:\\Saves',
      language: 'en',
      itemLanguage: 'fr',
      muleRegex: '^Toto',
      showMiscItems: true,
      datedCollections: true,
      logLevel: 'debug',
      gameModeLocked: true,
      settingsVersion: 6,
    })
    // the game mode is chosen in the header: the window neither shows it nor sends it back (it stays as it is)
    expect(w.findAll('select')).toHaveLength(3)
    expect(save.mock.calls[0][0]).not.toHaveProperty('gameKind')
    expect(save.mock.calls[0][0]).not.toHaveProperty('hardcore')
    expect(config.settings).toEqual(saved)
    expect(backup).toHaveBeenCalledOnce()
    expect(config.backup).toEqual({ gitMessage: 'Backup {trigger}' })
    expect(api.status).toHaveBeenCalled()
    // the message follows the language the backend has just confirmed
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Réglages enregistrés']])
    expect(store.revision).toBe(1)
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('shows the error of the save and stays open', async () => {
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new Error('Dossier introuvable'))
    const w = await open()
    await w.get('input.lock').setValue(true)
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Dossier introuvable']])
    expect(store.revision).toBe(0)
    expect(w.emitted('close')).toBeUndefined()
    expect(w.get('button.primary').attributes('disabled')).toBeUndefined()
  })

  it('settings changed elsewhere: shows the message, stays open and replaces only the untouched fields', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await open()
    vi.mocked(api.settings).mockResolvedValue({ ...SETTINGS, muleRegex: '^Ailleurs', settingsVersion: 7 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 7 } as BackupOverview)
    await w.get('input[type="text"]').setValue('F:\\Saves')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', message]])
    expect(value(w, 'input[type="text"]')).toBe('F:\\Saves')
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Ailleurs')
    expect(w.get('.reread').text()).toBe(
      'The settings were read again. Only the fields you had not changed were replaced.',
    )
    expect(w.get('.unsaved').text()).toBe('1 change not saved: Saves folder')
    expect(config.version).toBe(7)
    expect(w.emitted('close')).toBeUndefined()
    // read again by the kept configuration, because of the refusal: the only case where the window has them read
    vi.mocked(api.settings).mockClear()
  })

  it('closes at once without a change: Close, the cross, Escape or the veil, not a click in the window', async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await w.get('form').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.actions button[type="button"]').trigger('click')
    await w.get('.dialog-title + .close').trigger('click')
    await w.get('input[type="text"]').trigger('keydown', { key: 'Escape' })
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(4)
    expect(dialog.current).toBeNull()
    expect(save).not.toHaveBeenCalled()
  })
})

describe('settings: dated collections', () => {
  const box = (w: Awaited<ReturnType<typeof open>>) => w.get('input.dated')

  it('a box ticked when they are on, with a line of help', async () => {
    const w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(true)
    const field = box(w).element.closest('.form-field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Dated collections')
    expect(field.querySelector('.field-hint')!.textContent!.trim()).toBe(
      'A dated collection counts only what is found after its start. ' +
        'When this setting is off, nothing is recorded in it.',
    )
  })

  it('in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await open()
    const field = box(w).element.closest('.form-field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Collections datées')
    expect(field.querySelector('.field-hint')!.textContent!.trim()).toBe(
      'Une collection datée compte seulement ce qui est trouvé après son début. ' +
        "Quand ce réglage est désactivé, rien n'y est enregistré.",
    )
  })

  it('unticked when they are off; ticked by default while no configuration is read', async () => {
    config.settings = { ...SETTINGS, datedCollections: false }
    let w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(false)
    w.unmount()
    config.settings = null
    w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(true)
  })

  it('turning them off warns before saving; cancelled, nothing is saved and the window stays open', async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await box(w).setValue(false)
    await w.get('form').trigger('submit')
    await flushPromises()
    const d = dialog.current!
    expect(d.title).toBe('Turn the dated collections off?')
    expect(d.message).toBe(
      'The dated collection in progress and the trophies are kept. Nothing is recorded in them while the setting ' +
        'is off. What you find meanwhile will never count, even after you turn it on again.',
    )
    expect(d.okLabel).toBe('Turn off')
    d.resolve(null)
    await flushPromises()
    expect(save).not.toHaveBeenCalled()
    expect(w.emitted('close')).toBeUndefined()
  })

  it('warning confirmed: saves them turned off, then the view follows (read again)', async () => {
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue({ ...SETTINGS, datedCollections: false })
    const w = await open()
    await box(w).setValue(false)
    await w.get('form').trigger('submit')
    await flushPromises()
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ datedCollections: false }))
    expect(store.revision).toBe(1)
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('the warning in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await open()
    await box(w).setValue(false)
    await w.get('form').trigger('submit')
    await flushPromises()
    const d = dialog.current!
    expect([d.title, d.message, d.okLabel]).toEqual([
      'Désactiver les collections datées ?',
      "La collection datée en cours et les trophées sont gardés. Rien n'y est enregistré tant que le réglage est " +
        'désactivé. Ce que vous trouvez pendant ce temps ne comptera jamais, même après les avoir réactivées.',
      'Désactiver',
    ])
  })

  it.each([
    ['already off, left off', false, false],
    ['off, turned on again', false, true],
  ])('%s: saved without a warning', async (_name, before, after) => {
    config.settings = { ...SETTINGS, datedCollections: before }
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue({ ...SETTINGS, datedCollections: after })
    const w = await open()
    await box(w).setValue(after)
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(dialog.current).toBeNull()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ datedCollections: after }))
  })
})

describe('changes not saved', () => {
  type W = Awaited<ReturnType<typeof open>>
  const foot = (w: W) => w.get('.dialog-foot')
  const buttons = (w: W) => w.findAll('.actions button').map((b) => b.text())
  /** each mark of a changed setting, with the name of its setting */
  const marked = (w: W) =>
    w.findAll('.changed').map((m) => [m.text(), m.element.parentElement!.querySelector(LABELS)!.textContent])
  const pattern = (w: W) => w.get('input[placeholder="^(Mule|Toto)"]')

  it('says that there is no change to save, with one Close button', async () => {
    const w = await open()
    expect(foot(w).text()).toContain('No change to save')
    expect(buttons(w)).toEqual(['Close'])
    expect(marked(w)).toEqual([])
    expect(w.find('.tab-mark').exists()).toBe(false)
  })

  it('names the changed settings on the three tabs, with Cancel and Save, and marks them and their tab', async () => {
    vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    await w.findAll('select')[1].setValue('fr')
    await pattern(w).setValue('^(Mule|Toto|Bank)')
    expect(marked(w)).toEqual([
      ['changed', 'Item language'],
      ['changed', 'Mule pattern'],
    ])
    for (const tab of w.findAll('[role="tab"]')) {
      await tab.trigger('click')
      expect(w.get('.unsaved').text()).toBe('2 changes not saved: Item language, Mule pattern')
      expect(buttons(w)).toEqual(['Cancel', 'Save'])
    }
    const mark = w.findAll('[role="tab"]')[0].get('.tab-mark')
    expect([mark.attributes('role'), mark.attributes('aria-label')]).toEqual(['img', 'Changes not saved'])
    expect(w.findAll('.tab-mark')).toHaveLength(1)
  })

  it('marks each of the eight settings when it changes', async () => {
    const w = await open()
    await w.get('input[type="text"]').setValue('F:\\Saves')
    const [language, itemLanguage, logLevel] = w.findAll('select')
    await language.setValue('en')
    await itemLanguage.setValue('fr')
    await logLevel.setValue('debug')
    await pattern(w).setValue('^Toto')
    for (const box of w.findAll<HTMLInputElement>('input[type="checkbox"]')) await box.setValue(!box.element.checked)
    expect(marked(w).map(([, label]) => label)).toEqual(w.findAll(LABELS).map((label) => label.text()))
    expect(marked(w)).toHaveLength(8)
  })

  it('counts no change for a value typed then put back, nor for spaces around the pattern', async () => {
    const w = await open()
    await pattern(w).setValue('^Toto')
    expect(w.get('.unsaved').text()).toBe('1 change not saved: Mule pattern')
    await pattern(w).setValue('  ^Mule ')
    expect(w.find('.unsaved').exists()).toBe(false)
    expect(marked(w)).toEqual([])
  })

  it('says it in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(foot(w).text()).toContain('Aucune modification à enregistrer')
    await pattern(w).setValue('^Toto')
    expect(w.get('.unsaved').text()).toBe('1 modification non enregistrée : Motif des mules')
    expect(marked(w)).toEqual([['modifié', 'Motif des mules']])
    await w.get('input.lock').setValue(true)
    expect(w.get('.unsaved').text()).toBe(
      '2 modifications non enregistrées : Motif des mules, Verrouiller le mode de jeu',
    )
  })

  it.each([
    ['Cancel', (w: W) => w.get('.actions button[type="button"]').trigger('click')],
    ['The cross', (w: W) => w.get('.dialog-title + .close').trigger('click')],
    ['Escape', (w: W) => w.get('.dialog').trigger('keydown', { key: 'Escape' })],
    ['a click on the veil', (w: W) => w.get('.backdrop').trigger('mousedown')],
  ])('%s asks before the changes are lost', async (_name, close) => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await pattern(w).setValue('^Toto')
    await w.get('input.lock').setValue(true)
    await close(w)
    const question = dialog.current!
    expect([question.title, question.message, question.okLabel]).toEqual([
      'Close without saving?',
      'These changes will be lost: Mule pattern, Lock the game mode.',
      'Close without saving',
    ])
    question.resolve(null)
    await flushPromises()
    expect(w.emitted('close')).toBeUndefined()
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Toto')
    await close(w)
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.emitted('close')).toHaveLength(1)
    expect(save).not.toHaveBeenCalled()
  })

  it('asks in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    await pattern(w).setValue('^Toto')
    await w.get('.actions button[type="button"]').trigger('click')
    expect([dialog.current!.title, dialog.current!.message, dialog.current!.okLabel]).toEqual([
      'Fermer sans enregistrer ?',
      'Ces modifications seront perdues : Motif des mules.',
      'Fermer sans enregistrer',
    ])
  })

  it('settings read again while the form is open: replaces only the untouched fields and says so', async () => {
    const w = await open()
    await pattern(w).setValue('^Toto')
    config.settings = { ...SETTINGS, muleRegex: '^Bank', savesDir: 'G:\\Saves', settingsVersion: 7 }
    await flushPromises()
    expect(value(w, 'input[type="text"]')).toBe('G:\\Saves')
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Toto')
    const note = w.get('.dialog-foot .reread')
    expect(note.attributes('role')).toBe('status')
    expect(w.get('.unsaved').text()).toBe('1 change not saved: Mule pattern')
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(note.text()).toBe(
      "Les réglages ont été relus. Seuls les champs que vous n'aviez pas modifiés ont été remplacés.",
    )
  })

  it('says nothing when the settings read again hold the same fields (game mode, scans)', async () => {
    const w = await open()
    config.settings = { ...SETTINGS, hardcore: false, scanIntervalMinutes: 9, settingsVersion: 7 }
    await flushPromises()
    expect(w.find('.reread').exists()).toBe(false)
  })

  it('does not take the answer of its own save for settings read again', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue({ ...SETTINGS, savesDir: 'F:\\Saves', settingsVersion: 7 })
    vi.mocked(api.status).mockReturnValue(new Promise(() => {}))
    const w = await open()
    await w.get('input[type="text"]').setValue('F:\\Saves\\')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(w.find('.reread').exists()).toBe(false)
    expect(w.get('button.primary').attributes('disabled')).toBeDefined()
  })

  it('saves from another tab', async () => {
    vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise(() => {}))
    const w = await open()
    await pattern(w).setValue('^Toto')
    await w.findAll('[role="tab"]')[1].trigger('click')
    await w.get('.actions button.primary').trigger('click')
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ muleRegex: '^Toto' }))
  })
})

describe('saves folder given at the start of the application', () => {
  type W = Awaited<ReturnType<typeof open>>
  const IMPOSED: Settings = { ...SETTINGS, savesDir: 'D:\\Copy of the saves', savesDirImposed: true }
  const folder = (w: W) => w.get<HTMLInputElement>('input[type="text"]')
  /** text that describes the field to assistive technologies */
  const description = (w: W) => w.get(`[id="${folder(w).attributes('aria-describedby')}"]`).text()

  it('shows the folder in use in a disabled field, and says why in place of the example of a path', async () => {
    config.settings = IMPOSED
    const w = await open()
    expect(folder(w).element.value).toBe('D:\\Copy of the saves')
    expect(folder(w).element.disabled).toBe(true)
    expect(description(w)).toBe('This folder is set when the application starts. It cannot be changed here.')
    expect(w.text()).not.toContain('Windows:')
  })

  it('says why in French', async () => {
    store.status = { language: 'fr' } as Status
    config.settings = IMPOSED
    const w = await open()
    expect(description(w)).toBe(
      "Ce dossier est fixé au lancement de l'application. Il ne peut pas être changé ici.",
    )
  })

  it('leaves the field editable, with the example of a path, when no folder is given at the start', async () => {
    const w = await open()
    expect(folder(w).element.disabled).toBe(false)
    expect(folder(w).attributes('aria-describedby')).toBeUndefined()
    expect(w.text()).toContain('Windows: C:\\Users\\<you>\\Saved Games\\Diablo II Resurrected')
    expect(w.text()).not.toContain('This folder is set when the application starts.')
  })

  it('drops the folder typed when the settings read again hold a folder given at the start, not the others', async () => {
    const w = await open()
    await folder(w).setValue('F:\\Saves')
    await w.get('input.lock').setValue(true)
    config.settings = { ...IMPOSED, settingsVersion: 7 }
    await flushPromises()
    expect(folder(w).element.value).toBe('D:\\Copy of the saves')
    expect(folder(w).element.disabled).toBe(true)
    expect(w.findAll('.changed')).toHaveLength(1)
    expect(w.get('.unsaved').text()).toBe('1 change not saved: Lock the game mode')
    expect(w.find('.reread').exists()).toBe(true)
  })

  it('gives the field back when the settings read again hold no folder given at the start any more', async () => {
    config.settings = IMPOSED
    const w = await open()
    config.settings = { ...SETTINGS, settingsVersion: 7 }
    await flushPromises()
    expect(folder(w).element.value).toBe(SETTINGS.savesDir)
    expect(folder(w).element.disabled).toBe(false)
    expect(w.text()).toContain('Windows:')
    await folder(w).setValue('F:\\Saves')
    expect(w.get('.unsaved').text()).toBe('1 change not saved: Saves folder')
  })

  it('closes at once without a change, and asks about the other settings only', async () => {
    config.settings = IMPOSED
    const w = await open()
    expect(w.get('.no-change').text()).toBe('No change to save')
    await w.get('.actions button').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    await w.get('input.lock').setValue(true)
    await w.get('.actions button').trigger('click')
    expect(dialog.current!.message).toBe('These changes will be lost: Lock the game mode.')
  })

  it('saves the other settings, without sending the folder', async () => {
    config.settings = IMPOSED
    const saved: Settings = { ...IMPOSED, gameModeLocked: true, settingsVersion: 7 }
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    const w = await open()
    await w.get('input.lock').setValue(true)
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save.mock.calls).toEqual([
      [
        {
          language: 'fr',
          itemLanguage: 'en',
          muleRegex: '^Mule',
          showMiscItems: false,
          gameModeLocked: true,
          datedCollections: true,
          logLevel: 'warn',
          settingsVersion: 6,
        },
      ],
    ])
    expect(config.settings).toEqual(saved)
    expect(store.toasts.map((toast) => toast.kind)).toEqual(['ok'])
    expect(w.emitted('close')).toHaveLength(1)
  })
})

describe('links of the note on the other settings', () => {
  const links = (w: Awaited<ReturnType<typeof open>>) => w.findAll('.scan-note button.link')

  it('opens the tab it names and closes the window', async () => {
    const w = await open()
    expect(links(w).map((link) => link.text())).toEqual(['Scans', 'Backups'])
    await links(w)[0].trigger('click')
    await links(w)[1].trigger('click')
    expect(w.emitted('openTab')).toEqual([['scans'], ['backup']])
    expect(w.emitted('close')).toHaveLength(2)
  })

  it('stays in the window when the user keeps the changes not saved', async () => {
    const w = await open()
    await w.get('input.lock').setValue(true)
    await links(w)[0].trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(w.emitted('openTab')).toBeUndefined()
    expect(w.emitted('close')).toBeUndefined()
  })
})

describe('tabs', () => {
  /** the tabs of the window, without the sub-tabs of the Log tab */
  const tabs = (w: Awaited<ReturnType<typeof open>>) => w.get('[role="tablist"]').findAll('[role="tab"]')

  it('opens the window on General, which has the form', async () => {
    const w = await open()
    expect(w.find('[role="tablist"]').exists()).toBe(true)
    expect(tabs(w).map((b) => [b.text(), b.attributes('aria-selected')])).toEqual([
      ['General', 'true'],
      ['Log', 'false'],
      ['Data', 'false'],
    ])
    expect(w.get('[role="tabpanel"]').find('form').isVisible()).toBe(true)
  })

  it('keeps the tabs and the buttons out of the content that scrolls; Save still submits the form', async () => {
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise(() => {}))
    const w = await open()
    await w.get('input.lock').setValue(true)
    expect(w.find('.dialog-body [role="tabpanel"] form').exists()).toBe(true)
    expect(w.find('.dialog-body').element.querySelector('[role="tablist"], .actions')).toBeNull()
    await w.get('.dialog-foot button.primary').trigger('click')
    expect(save).toHaveBeenCalledOnce()
  })

  it('takes the focus without giving it to a field, and fills the height of the page', async () => {
    const w = await open()
    expect(document.activeElement).toBe(w.get('.dialog').element)
    expect(w.get('.dialog').classes()).toContain('tall')
  })

  it('names them in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(tabs(w).map((b) => b.text())).toEqual(['Général', 'Journal', 'Données'])
  })

  it('goes to the Log without the form, then comes back to the text being typed', async () => {
    const logs = vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    expect(logs).not.toHaveBeenCalled()
    const classes = w.get('.dialog').classes()
    await w.get('input[type="text"]').setValue('F:\\Saves')
    await tabs(w)[1].trigger('click')
    await flushPromises()
    // the Log tab reads the log when it opens, in a window of the same width
    expect(w.get('[role="tabpanel"]').findComponent({ name: 'LogPanel' }).exists()).toBe(true)
    expect(logs).toHaveBeenCalledOnce()
    expect(w.get('.dialog').classes()).toEqual(classes)
    expect(tabs(w).map((b) => b.attributes('aria-selected'))).toEqual(['false', 'true', 'false'])
    expect(w.get('form').isVisible()).toBe(false)
    await tabs(w)[0].trigger('click')
    expect(w.get('form').isVisible()).toBe(true)
    expect(value(w, 'input[type="text"]')).toBe('F:\\Saves')
  })

  it('reads the log and the level written again each time the Log comes back', async () => {
    const logs = vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect(w.get('.log-panel .summary').text()).toBe('Level written at present: Warning (General tab)')
    config.settings = { ...SETTINGS, logLevel: 'error' }
    await tabs(w)[0].trigger('click')
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect(logs).toHaveBeenCalledTimes(2)
    expect(w.get('.log-panel .summary').text()).toBe('Level written at present: Error (General tab)')
  })

  it('goes from the Log to the field of the log level, which takes the focus', async () => {
    vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    await tabs(w)[1].trigger('click')
    await flushPromises()
    await w.get('.log-panel button.link').trigger('click')
    await flushPromises()
    expect(tabs(w)[0].attributes('aria-selected')).toBe('true')
    expect(document.activeElement).toBe(w.findAll('select')[2].element)
  })

  it('goes to the Data: the panel of the export and of the import, with a single Close button', async () => {
    const w = await open()
    await tabs(w)[2].trigger('click')
    expect(tabs(w).map((b) => b.attributes('aria-selected'))).toEqual(['false', 'false', 'true'])
    expect(w.get('[role="tabpanel"]').findComponent({ name: 'DataPanel' }).exists()).toBe(true)
    expect(w.get('form').isVisible()).toBe(false)
    expect(w.findAll('.actions button').map((b) => b.text())).toEqual(['Close'])
    await w.get('.actions button').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('Escape in the import window closes it alone, not the settings', async () => {
    vi.spyOn(api, 'inspectDataImport').mockResolvedValue({
      exportedAt: 0,
      applicationVersion: '1.4.0',
      settings: true,
      collections: [],
      favouriteLists: [],
      histories: [],
      datedCollections: [],
      trophies: [],
    })
    const w = await open()
    await tabs(w)[2].trigger('click')
    const input = w.get<HTMLInputElement>('input[type="file"]')
    Object.defineProperty(input.element, 'files', { value: [new File(['PK'], 'export.zip')] })
    await input.trigger('change')
    await flushPromises()
    await w.get('[role="dialog"] [role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.find('[role="dialog"] [role="dialog"]').exists()).toBe(false)
    expect(w.get('.dialog').element.contains(document.activeElement)).toBe(true)
    expect(w.emitted('close')).toBeUndefined()
  })
})
