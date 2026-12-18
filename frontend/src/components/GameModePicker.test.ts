import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import { api, type GameMode, type Settings, type Status } from '../api'
import { store } from '../store'
import GameModePicker from './GameModePicker.vue'

const WARLOCK: GameMode = { gameKind: 'warlock', hardcore: false }

/** statut lu : mode affiché `mode`, interface en anglais */
const status = (mode: GameMode = WARLOCK, language: 'en' | 'fr' = 'en') =>
  ({ language, gameMode: mode, gameModes: [mode] }) as Status

/** sélecteurs montés sur le mode affiché `mode`, réglages lus (mode non verrouillé par défaut) */
async function open(mode: GameMode = WARLOCK) {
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

let settings: MockInstance<typeof api.settings>
beforeEach(() => {
  store.toasts.splice(0)
  store.revision = 0
  settings = vi.spyOn(api, 'settings').mockResolvedValue({ gameModeLocked: false } as Settings)
})

describe('sélecteurs du mode', () => {
  it('proposent les trois types de partie et softcore / hardcore, avec un libellé accessible', async () => {
    const w = await open()
    expect(options(w, 'select.kind')).toEqual([
      ['classic', 'Classic'],
      ['expansion', 'Expansion'],
      ['warlock', 'Reign of the Warlock'],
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
    store.status = status(WARLOCK, 'fr')
    await flushPromises()
    expect(options(w, 'select.kind').map(([, text]) => text)).toEqual([
      'Classique',
      'Expansion',
      'Reign of the Warlock',
    ])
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
    await kindSelect(w).setValue('classic')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
    await kindSelect(w).setValue('warlock')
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
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise((r) => (done = r)))
    const classicHc: GameMode = { gameKind: 'classic', hardcore: true }
    vi.spyOn(api, 'status').mockResolvedValue(status(classicHc))
    const w = await open()
    await kindSelect(w).setValue('classic')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    expect(save).toHaveBeenCalledWith({ gameKind: 'classic', hardcore: true })
    // bascule en cours : le bouton reste désactivé
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    done({} as Settings)
    await flushPromises()
    expect(store.status!.gameMode).toEqual(classicHc)
    expect(store.revision).toBe(1)
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('classic')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(store.toasts).toEqual([])
  })

  it('suit le statut si le mode affiché après la bascule diffère du mode demandé', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue({} as Settings)
    // le mode demandé n'a pas de sauvegarde : le backend reste sur le mode affiché
    vi.spyOn(api, 'status').mockResolvedValue(status(WARLOCK))
    const w = await open()
    await kindSelect(w).setValue('expansion')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('warlock')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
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
    expect(store.status!.gameMode).toEqual(WARLOCK)
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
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
    settings.mockResolvedValue({ gameModeLocked: true } as Settings)
    const w = await open()
    expect(w.find('select').exists()).toBe(false)
    expect(w.find('button').exists()).toBe(false)
  })

  it("ne les montre pas avant d'avoir lu les réglages, ni si leur lecture échoue", async () => {
    settings.mockReturnValue(new Promise(() => {}))
    let w = await open()
    expect(w.find('select').exists()).toBe(false)
    w.unmount()
    settings.mockRejectedValue(new Error('Backend injoignable'))
    w = await open()
    expect(w.find('select').exists()).toBe(false)
    // le bandeau « backend injoignable » de l'application le signale déjà
    expect(store.toasts).toEqual([])
  })

  it('relit le verrou après chaque changement (réglages enregistrés) et le suit sans recharger la page', async () => {
    settings.mockResolvedValue({ gameModeLocked: true } as Settings)
    const w = await open()
    settings.mockResolvedValue({ gameModeLocked: false } as Settings)
    store.revision++
    await flushPromises()
    expect(settings).toHaveBeenCalledTimes(2)
    expect(w.find('select.kind').exists()).toBe(true)
    settings.mockResolvedValue({ gameModeLocked: true } as Settings)
    store.revision++
    await flushPromises()
    expect(w.find('select').exists()).toBe(false)
  })
})
