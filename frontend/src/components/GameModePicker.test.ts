import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type GameMode, type Status } from '../api'
import { store } from '../store'
import GameModePicker from './GameModePicker.vue'

const WARLOCK: GameMode = { gameKind: 'warlock', hardcore: false }

/** sélecteurs montés sur le mode affiché `mode` */
function open(mode: GameMode = WARLOCK) {
  return mount(GameModePicker, { props: { mode } })
}
type Wrapper = ReturnType<typeof open>

const kindSelect = (w: Wrapper) => w.get('select.kind')
const hardcoreSelect = (w: Wrapper) => w.get('select.hardcore')
const switchButton = (w: Wrapper) => w.get('button')
const options = (w: Wrapper, selector: string) =>
  w.get(selector).findAll('option').map((o) => [o.attributes('value'), o.text()])

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  store.revision = 0
})

describe('sélecteurs du mode', () => {
  it('proposent les trois types de partie et softcore / hardcore, avec un libellé accessible', () => {
    const w = open()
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

  it('les affichent en français', () => {
    store.status = { language: 'fr' } as Status
    const w = open()
    expect(options(w, 'select.kind').map(([, text]) => text)).toEqual([
      'Classique',
      'Expansion',
      'Reign of the Warlock',
    ])
    expect(options(w, 'select.hardcore').map(([, text]) => text)).toEqual(['Normal', 'Extrême'])
    expect(kindSelect(w).attributes('aria-label')).toBe('Type de partie')
    expect(hardcoreSelect(w).attributes('aria-label')).toBe('Normal ou extrême')
    expect(switchButton(w).text()).toBe('Basculer')
  })

  it('partent du mode affiché, avec un bouton Basculer encadré désactivé tant que le choix ne change pas', () => {
    const w = open({ gameKind: 'expansion', hardcore: true })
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
    const w = open()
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
