import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings, type Status } from '../api'
import { LANGUAGES } from '../i18n'
import { store } from '../store'
import { config } from '../config'
import { dialog } from '../dialogs'
import SettingsDialog from './SettingsDialog.vue'

const SETTINGS: Settings = {
  savesDir: '/mnt/c/Users/moi/Saved Games/Diablo II Resurrected',
  language: 'fr',
  itemLanguage: 'en',
  scanIntervalMinutes: 5,
  muleRegex: '^Mule',
  liveScanSeconds: 0,
  showMiscItems: false,
  datedCollections: true,
  logLevel: 'warn',
  gameKind: 'expansion',
  hardcore: true,
  gameModeLocked: false,
  settingsVersion: 6,
}

/** dialogue ouvert sur la configuration gardée */
async function open() {
  const w = mount(SettingsDialog, { attachTo: document.body })
  await flushPromises()
  return w
}

const value = (w: Awaited<ReturnType<typeof open>>, selector: string) =>
  (w.get(selector).element as HTMLInputElement | HTMLSelectElement).value

enableAutoUnmount(afterEach)
afterEach(() => {
  // la fenêtre se remplit depuis la configuration gardée : elle ne relit jamais les réglages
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

describe('réglages', () => {
  it('propose dans les deux listes une option par langue de la liste, avec son nom dans sa langue', async () => {
    // une langue de plus dans la liste suffit à la proposer
    const langues = LANGUAGES as Record<string, (typeof LANGUAGES)['en']>
    langues.xx = { ...LANGUAGES.en, name: 'Xxlingua' }
    try {
      const w = await open()
      const options = w.findAll('select').map((s) => s.findAll('option').map((o) => [o.attributes('value'), o.text()]))
      const attendu = [
        ['en', 'English'],
        ['fr', 'Français'],
        ['xx', 'Xxlingua'],
      ]
      expect(options.slice(0, 2)).toEqual([attendu, attendu])
    } finally {
      delete langues.xx
    }
  })

  it("affiche les libellés et l'aide dans la langue de l'interface", async () => {
    const w = await open()
    expect(w.get('h3').text()).toBe('Settings')
    expect(w.findAll('label > span').map((s) => s.text())).toEqual([
      'Saves folder',
      'Interface language',
      'Item language',
      'Mule pattern',
      'Show miscellaneous items in the item lists',
      'Lock the game mode',
      'Dated collections',
      'Log level',
    ])
    expect(w.findAll('code').map((c) => c.text())).toEqual([
      'C:\\Users\\<you>\\Saved Games\\Diablo II Resurrected',
      '/mnt/c/Users/<you>/Saved Games/Diablo II Resurrected',
    ])
    expect(w.text()).toContain(
      'Potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears and quest items. ' +
        'Hidden, they stay drawn in the layouts.',
    )
    expect(w.text()).toContain('Scan settings are in the “Scans” tab, backup settings in the “Backups” tab.')
    expect(w.findAll('.actions button').map((b) => b.text())).toEqual(['Cancel', 'Save'])
    // bouton à texte : encadré, pas « ghost »
    expect(w.get('.actions button').classes()).not.toContain('ghost')
  })

  it('les affiche en français', async () => {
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

  it('propose les quatre niveaux des journaux, du plus grave au plus détaillé', async () => {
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

  it('nomme les niveaux en français', async () => {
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

  it('remplit le formulaire avec la configuration gardée', async () => {
    const w = await open()
    expect(value(w, 'input[type="text"]')).toBe(SETTINGS.savesDir)
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['fr', 'en', 'warn'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Mule')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('coche la case des objets divers quand le backend les affiche', async () => {
    config.settings = { ...SETTINGS, showMiscItems: true }
    const w = await open()
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(true)
  })

  it('coche le verrou du mode de jeu quand il est verrouillé, et explique ce qu’il fait', async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    const lock = w.get('input.lock')
    expect((lock.element as HTMLInputElement).checked).toBe(true)
    const field = lock.element.closest('.field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Lock the game mode')
    expect(field.querySelector('small')!.textContent!.trim()).toBe(
      'While locked, the mode shown cannot be changed: its selectors are hidden from the header.',
    )
  })

  it('explique le verrou du mode de jeu en français', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await open()
    const field = w.get('input.lock').element.closest('.field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Verrouiller le mode de jeu')
    expect(field.querySelector('small')!.textContent!.trim()).toBe(
      "Tant qu'il est verrouillé, le mode affiché ne peut pas être changé : ses sélecteurs disparaissent de l'en-tête.",
    )
  })

  it("part de la langue courante et du motif par défaut sans configuration lue, puis la suit", async () => {
    config.settings = null
    const w = mount(SettingsDialog)
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['en', 'fr', 'info'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^(Mule|Toto)')
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(false)
    config.settings = SETTINGS
    await flushPromises()
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['fr', 'en', 'warn'])
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Mule')
    // backend injoignable : le bandeau de l'application le dit déjà, la fenêtre n'ajoute pas d'erreur
    expect(store.toasts).toEqual([])
  })

  it("signale un motif de mules invalide et refuse de l'enregistrer", async () => {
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

  it("explique le motif tant qu'il est valide", async () => {
    const w = await open()
    expect(w.get('input[placeholder="^(Mule|Toto)"]').classes()).not.toContain('invalid')
    expect(w.text()).toContain('Regular expression, case-insensitive, matched against the character name')
  })

  it('enregistre les réglages saisis, motif sans espaces autour, puis recharge et ferme', async () => {
    const saved = { ...SETTINGS, savesDir: 'F:\\Saves', language: 'en' } as Settings
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(saved)
    // autre langue : les réglages des sauvegardes sont relus (message de commit par défaut traduit)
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
    // le mode du jeu se choisit dans l'en-tête : la fenêtre ne le montre pas et ne le renvoie pas (il reste inchangé)
    expect(w.findAll('select')).toHaveLength(3)
    expect(save.mock.calls[0][0]).not.toHaveProperty('gameKind')
    expect(save.mock.calls[0][0]).not.toHaveProperty('hardcore')
    expect(config.settings).toEqual(saved)
    expect(backup).toHaveBeenCalledOnce()
    expect(config.backup).toEqual({ gitMessage: 'Backup {trigger}' })
    expect(api.status).toHaveBeenCalled()
    // le message suit la langue que le backend vient de confirmer
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Réglages enregistrés']])
    expect(store.revision).toBe(1)
    expect(w.emitted('close')).toHaveLength(1)
    expect(w.get('button.primary').attributes('disabled')).toBeUndefined()
  })

  it("affiche l'erreur de l'enregistrement et reste ouvert", async () => {
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new Error('Dossier introuvable'))
    const w = await open()
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Dossier introuvable']])
    expect(store.revision).toBe(0)
    expect(w.emitted('close')).toBeUndefined()
    expect(w.get('button.primary').attributes('disabled')).toBeUndefined()
  })

  it('réglages modifiés ailleurs : affiche le message, reste ouvert et reprend les réglages relus', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await open()
    vi.mocked(api.settings).mockResolvedValue({ ...SETTINGS, muleRegex: '^Ailleurs', settingsVersion: 7 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 7 } as BackupOverview)
    await w.get('input[type="text"]').setValue('F:\\Saves')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', message]])
    expect(value(w, 'input[type="text"]')).toBe(SETTINGS.savesDir)
    expect(value(w, 'input[placeholder="^(Mule|Toto)"]')).toBe('^Ailleurs')
    expect(config.version).toBe(7)
    expect(w.emitted('close')).toBeUndefined()
    // relus par la configuration gardée, à cause du refus : le seul cas où la fenêtre les fait relire
    vi.mocked(api.settings).mockClear()
  })

  it('se ferme sans enregistrer par Annuler, Échap ou un clic sur le fond, pas par un clic dans la boîte', async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await w.get('form').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.actions button[type="button"]').trigger('click')
    await w.get('input[type="text"]').trigger('keydown', { key: 'Escape' })
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(3)
    expect(save).not.toHaveBeenCalled()
  })
})

describe('réglages : collections datées', () => {
  const box = (w: Awaited<ReturnType<typeof open>>) => w.get('input.dated')

  it('une case cochée quand elles sont actives, avec une ligne d’aide', async () => {
    const w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(true)
    const field = box(w).element.closest('.field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Dated collections')
    expect(field.querySelector('small')!.textContent!.trim()).toBe(
      'A dated collection counts only what is found after its start. ' +
        'When this setting is off, nothing is recorded in it.',
    )
  })

  it('en français', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await open()
    const field = box(w).element.closest('.field')!
    expect(field.querySelector('label')!.textContent!.trim()).toBe('Collections datées')
    expect(field.querySelector('small')!.textContent!.trim()).toBe(
      'Une collection datée compte seulement ce qui est trouvé après son début. ' +
        "Quand ce réglage est désactivé, rien n'y est enregistré.",
    )
  })

  it('décochée quand elles sont coupées ; cochée par défaut sans configuration lue', async () => {
    config.settings = { ...SETTINGS, datedCollections: false }
    let w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(false)
    w.unmount()
    config.settings = null
    w = await open()
    expect((box(w).element as HTMLInputElement).checked).toBe(true)
  })

  it('les couper avertit avant d’enregistrer ; annulé, rien n’est enregistré et la fenêtre reste ouverte', async () => {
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

  it('avertissement confirmé : les enregistre coupées, puis la vue suit (relue)', async () => {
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

  it('en français, l’avertissement', async () => {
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
    ['déjà coupées, laissées coupées', false, false],
    ['coupées, réactivées', false, true],
  ])('%s : enregistrées sans avertissement', async (_name, before, after) => {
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

describe('onglets', () => {
  const tabs = (w: Awaited<ReturnType<typeof open>>) => w.findAll('[role="tab"]')

  it('ouvre la fenêtre sur Paramètres, qui porte le formulaire et ses boutons', async () => {
    const w = await open()
    expect(w.find('[role="tablist"]').exists()).toBe(true)
    expect(tabs(w).map((b) => [b.text(), b.attributes('aria-selected')])).toEqual([
      ['Settings', 'true'],
      ['Log', 'false'],
      ['Data', 'false'],
    ])
    expect(w.get('[role="tabpanel"]').find('form').exists()).toBe(true)
    expect(w.findAll('.actions button').map((b) => b.text())).toEqual(['Cancel', 'Save'])
  })

  it('les nomme en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(tabs(w).map((b) => b.text())).toEqual(['Paramètres', 'Journal', 'Données'])
  })

  it("passe au Journal sans le formulaire, avec un seul bouton Fermer, puis revient à la saisie en cours", async () => {
    const logs = vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    expect(logs).not.toHaveBeenCalled()
    const classes = w.get('.dialog').classes()
    await w.get('input[type="text"]').setValue('F:\\Saves')
    await tabs(w)[1].trigger('click')
    await flushPromises()
    // l'onglet Journal lit le journal à son ouverture, dans une fenêtre de même largeur
    expect(w.get('[role="tabpanel"]').findComponent({ name: 'LogPanel' }).exists()).toBe(true)
    expect(logs).toHaveBeenCalledOnce()
    expect(w.get('.dialog').classes()).toEqual(classes)
    expect(tabs(w).map((b) => b.attributes('aria-selected'))).toEqual(['false', 'true', 'false'])
    expect(w.find('form').exists()).toBe(false)
    expect(w.findAll('.actions button').map((b) => b.text())).toEqual(['Close'])
    await w.get('.actions button').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    await tabs(w)[0].trigger('click')
    expect(value(w, 'input[type="text"]')).toBe('F:\\Saves')
  })

  it('relit le journal et le niveau écrit à chaque retour sur le Journal', async () => {
    const logs = vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect(w.get('p.written').text()).toBe('Level written at present: Warning')
    config.settings = { ...SETTINGS, logLevel: 'error' }
    await tabs(w)[0].trigger('click')
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect(logs).toHaveBeenCalledTimes(2)
    expect(w.get('p.written').text()).toBe('Level written at present: Error')
  })

  it('passe aux Données : le panneau de l’export et de l’import, avec un seul bouton Fermer', async () => {
    const w = await open()
    await tabs(w)[2].trigger('click')
    expect(tabs(w).map((b) => b.attributes('aria-selected'))).toEqual(['false', 'false', 'true'])
    expect(w.get('[role="tabpanel"]').findComponent({ name: 'DataPanel' }).exists()).toBe(true)
    expect(w.find('form').exists()).toBe(false)
    expect(w.findAll('.actions button').map((b) => b.text())).toEqual(['Close'])
    await w.get('.actions button').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('Échap dans la fenêtre d’import ne ferme qu’elle, pas les réglages', async () => {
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
    await w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.find('[role="dialog"]').exists()).toBe(false)
    expect(w.emitted('close')).toBeUndefined()
  })
})
