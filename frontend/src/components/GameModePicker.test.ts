import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type GameMode, type Settings, type Status } from '../api'
import { store } from '../store'
import { config } from '../config'
import GameModePicker from './GameModePicker.vue'

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

/** statut lu : mode affiché `mode`, interface en anglais */
const status = (mode: GameMode = ROTW, language: 'en' | 'fr' = 'en') =>
  ({ language, gameMode: mode, gameModes: [mode] }) as Status

/** sélecteurs montés sur le mode affiché `mode`, réglages lus (mode non verrouillé par défaut) */
async function open(mode: GameMode = ROTW) {
  store.status = status(mode)
  const w = mount(GameModePicker)
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof open>>

const kindSelect = (w: Wrapper) => w.get('select.kind')
const hardcoreSelect = (w: Wrapper) => w.get('select.hardcore')
const switchButton = (w: Wrapper) => w.get('button')
const options = (w: Wrapper, selector: string) =>
  w.get(selector).findAll('option').map((o) => [o.attributes('value'), o.text()])

enableAutoUnmount(afterEach)

/** réglages gardés : la langue reste celle des réglages enregistrés, rien n'est relu */
const SETTINGS = { language: 'en', gameModeLocked: false, settingsVersion: 2 } as Settings
let settings: ReturnType<typeof vi.spyOn>
beforeEach(() => {
  store.toasts.splice(0)
  store.revision = 0
  config.settings = SETTINGS
  config.version = 2
  settings = vi.spyOn(api, 'settings')
})
afterEach(() => {
  // le sélecteur ne lit jamais les réglages au backend : il suit la configuration gardée
  expect(settings).not.toHaveBeenCalled()
})

describe('sélecteurs du mode', () => {
  it('proposent les deux types de partie gérés et softcore / hardcore, avec un libellé accessible', async () => {
    const w = await open()
    expect(options(w, 'select.kind')).toEqual([
      ['expansion', 'Expansion'],
      ['rotw', 'Reign of the Warlock'],
    ])
    expect(options(w, 'select.hardcore')).toEqual([
      ['false', 'Softcore'],
      ['true', 'Hardcore'],
    ])
    expect(kindSelect(w).attributes('aria-label')).toBe('Kind of game')
    expect(hardcoreSelect(w).attributes('aria-label')).toBe('Softcore or hardcore')
  })

  it('les affichent en français', async () => {
    const w = await open()
    store.status = status(ROTW, 'fr')
    await flushPromises()
    expect(options(w, 'select.kind').map(([, text]) => text)).toEqual(['Expansion', 'Reign of the Warlock'])
    expect(options(w, 'select.hardcore').map(([, text]) => text)).toEqual(['Softcore', 'Hardcore'])
    expect(kindSelect(w).attributes('aria-label')).toBe('Type de partie')
    expect(hardcoreSelect(w).attributes('aria-label')).toBe('Softcore ou hardcore')
    expect(switchButton(w).text()).toBe('Basculer')
  })

  it('partent du mode affiché, avec un bouton Basculer encadré désactivé tant que le choix ne change pas', async () => {
    const w = await open({ gameKind: 'expansion', hardcore: true })
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).text()).toBe('Switch')
    expect(switchButton(w).classes()).toContain('small')
    expect(switchButton(w).classes()).not.toContain('ghost')
    expect(switchButton(w).attributes('title')).toBe('Show the saves of the mode chosen')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
  })

  it("activent le bouton dès qu'un des deux choix diffère du mode affiché, sans rien enregistrer", async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await kindSelect(w).setValue('expansion')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
    await kindSelect(w).setValue('rotw')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    await hardcoreSelect(w).setValue('true')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
    await flushPromises()
    expect(save).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
  })
})

describe('bascule', () => {
  it('enregistre le mode choisi, seulement lui, puis recharge toute l’application', async () => {
    let done!: (s: Settings) => void
    const backup = vi.spyOn(api, 'backup')
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise((r) => (done = r)))
    const expansionHc: GameMode = { gameKind: 'expansion', hardcore: true }
    vi.spyOn(api, 'status').mockResolvedValue(status(expansionHc))
    const w = await open()
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    expect(save).toHaveBeenCalledWith({ gameKind: 'expansion', hardcore: true, settingsVersion: 2 })
    // bascule en cours : le bouton reste désactivé
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    const saved = { ...SETTINGS, gameKind: 'expansion', hardcore: true } as Settings
    done(saved)
    await flushPromises()
    // la réponse de l'enregistrement remplace la configuration gardée ; même langue : rien d'autre n'est relu
    expect(config.settings).toEqual(saved)
    expect(backup).not.toHaveBeenCalled()
    expect(store.status!.gameMode).toEqual(expansionHc)
    expect(store.revision).toBe(1)
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(store.toasts).toEqual([])
  })

  it('envoie la valeur rotw pour Reign of the Warlock', async () => {
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW))
    const w = await open({ gameKind: 'expansion', hardcore: false })
    await kindSelect(w).setValue('rotw')
    const select = kindSelect(w).element as HTMLSelectElement
    expect(select.options[select.selectedIndex].text).toBe('Reign of the Warlock')
    await switchButton(w).trigger('click')
    expect(save).toHaveBeenCalledWith({ gameKind: 'rotw', hardcore: false, settingsVersion: 2 })
  })

  it('mode affiché après la bascule autre que celui demandé : le suit et dit lequel est affiché', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    // le backend garde un autre mode que celui demandé (backend plus ancien, par exemple) : le statut fait foi
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW))
    const w = await open()
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('rotw')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('false')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['info', 'Expansion, Hardcore could not be shown: Reign of the Warlock, Softcore is shown instead.'],
    ])
    expect(store.revision).toBe(1)
  })

  it('le dit en français', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW, 'fr'))
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([
      "Reign of the Warlock, Hardcore n'a pas pu être affiché : Reign of the Warlock, Softcore est affiché à la place.",
    ])
  })

  it('montre le mode demandé même sans sauvegarde, sans message', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    const rotwHc: GameMode = { gameKind: 'rotw', hardcore: true }
    // le mode demandé n'a aucune sauvegarde : il est affiché quand même, absent des modes qui en ont
    vi.spyOn(api, 'status').mockResolvedValue({ ...status(rotwHc), gameModes: [ROTW] })
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.status!.gameMode).toEqual(rotwHc)
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(store.toasts).toEqual([])
  })

  it("garde le choix et le mode affiché si l'enregistrement échoue", async () => {
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new Error('Backend injoignable'))
    const refresh = vi.spyOn(api, 'status')
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(refresh).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    expect(store.status!.gameMode).toEqual(ROTW)
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
  })

  it('réglages modifiés ailleurs : affiche le message, les sélecteurs repartent du mode affiché', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await open()
    settings.mockResolvedValue({ ...SETTINGS, settingsVersion: 3 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 3 } as BackupOverview)
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', message]])
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('rotw')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('false')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(config.version).toBe(3)
    expect(store.revision).toBe(0)
    // relus par la configuration gardée, à cause du refus : le seul cas où le sélecteur les fait relire
    settings.mockClear()
  })

  it('suit le mode affiché quand le statut change (relu par le minuteur)', async () => {
    const w = await open()
    store.status = status({ gameKind: 'expansion', hardcore: true })
    await flushPromises()
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
  })
})

describe('mode verrouillé (réglage)', () => {
  it("ne montre ni les sélecteurs ni le bouton tant que le mode est verrouillé", async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    expect(w.find('select').exists()).toBe(false)
    expect(w.find('button').exists()).toBe(false)
  })

  it("ne les montre pas tant que la configuration n'est pas lue", async () => {
    config.settings = null
    const w = await open()
    expect(w.find('select').exists()).toBe(false)
    config.settings = SETTINGS
    await flushPromises()
    expect(w.find('select.kind').exists()).toBe(true)
  })

  it('suit le verrou de la configuration gardée (réglages enregistrés), sans rien relire', async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    config.settings = SETTINGS
    store.revision++
    await flushPromises()
    expect(w.find('select.kind').exists()).toBe(true)
    config.settings = { ...SETTINGS, gameModeLocked: true }
    await flushPromises()
    expect(w.find('select').exists()).toBe(false)
  })
})
