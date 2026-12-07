import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import SizeSelect from './SizeSelect.vue'

const LABELS = [
  'Free space: any',
  'Room for 1×1',
  'Room for 1×2',
  'Room for 1×3',
  'Room for 2×1',
  'Room for 2×2',
  'Room for 2×3',
  'Room for 2×4',
]

/** sélecteur attaché au document (focus, clics à l'extérieur), avec v-model simulé */
function select(modelValue = '') {
  const w = mount(SizeSelect, {
    props: { modelValue, 'onUpdate:modelValue': (v: string) => w.setProps({ modelValue: v }) },
    attachTo: document.body,
  })
  return w
}
type W = ReturnType<typeof select>

const trigger = (w: W) => w.get('button.trigger')
const listbox = (w: W) => w.find('[role="listbox"]')
const activeLabel = (w: W) => w.get('[role="option"].active .label').text()
const key = (w: W, k: string) => listbox(w).trigger('keydown', { key: k })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('choix de la taille cherchée sur les mules', () => {
  it('montre la taille choisie, sans forme pour « toutes », fermée', () => {
    const w = select()
    const button = trigger(w)
    expect(button.get('.label').text()).toBe('Free space: any')
    expect(button.find('.shape').exists()).toBe(false)
    expect(button.classes()).toEqual(['trigger'])
    expect(button.attributes('title')).toBe(
      'Show the mules that still have room for an item of this size, the emptiest first',
    )
    expect(button.attributes('aria-haspopup')).toBe('listbox')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(listbox(w).exists()).toBe(false)
  })

  it('dessine la forme de la taille choisie case par case et marque le bouton comme actif', () => {
    const button = trigger(select('2x3'))
    expect(button.get('.label').text()).toBe('Room for 2×3')
    expect(button.classes()).toEqual(['trigger', 'on'])
    const shape = button.get('.shape')
    expect(shape.attributes('style')).toBe('--w: 2; --h: 3;')
    expect(shape.findAll('.cell')).toHaveLength(6)
  })

  it('revient à « toutes » pour une taille inconnue', () => {
    expect(trigger(select('9x9')).get('.label').text()).toBe('Free space: any')
  })

  it('parle français', () => {
    store.status = { language: 'fr' } as Status
    const w = select('1x2')
    expect(trigger(w).get('.label').text()).toBe('Place pour 1×2')
    expect(trigger(w).attributes('title')).toBe(
      'Affiche les mules qui ont encore de la place pour un objet de cette taille, les plus libres d’abord',
    )
  })

  it('ouvre la liste au clic, sur la taille choisie, avec le focus, et la referme au second clic', async () => {
    const w = select('1x3')
    await trigger(w).trigger('click')
    expect(trigger(w).attributes('aria-expanded')).toBe('true')
    const list = listbox(w)
    expect(list.attributes('tabindex')).toBe('-1')
    expect(list.attributes('aria-activedescendant')).toBe('size-opt-3')
    expect(document.activeElement).toBe(list.element)
    const options = w.findAll('[role="option"]')
    expect(options.map((o) => o.get('.label').text())).toEqual(LABELS)
    expect(options.map((o) => o.attributes('id'))).toEqual(LABELS.map((_, i) => `size-opt-${i}`))
    expect(options.map((o) => o.attributes('aria-selected'))).toEqual(LABELS.map((_, i) => String(i === 3)))
    expect(options[3].classes()).toEqual(['active', 'selected'])
    expect(options[0].find('.shape').exists()).toBe(false)
    expect(options[7].get('.shape').attributes('style')).toBe('--w: 2; --h: 4;')
    expect(options[7].findAll('.cell')).toHaveLength(8)
    await trigger(w).trigger('click')
    expect(listbox(w).exists()).toBe(false)
    expect(trigger(w).attributes('aria-expanded')).toBe('false')
  })

  it('choisit une taille au clic, la montre, ferme la liste et rend le focus au bouton', async () => {
    const w = select()
    await trigger(w).trigger('click')
    const option = w.findAll('[role="option"]')[5]
    await option.trigger('mouseenter')
    expect(activeLabel(w)).toBe('Room for 2×2')
    await option.trigger('click')
    expect(w.emitted('update:modelValue')).toEqual([['2x2']])
    expect(listbox(w).exists()).toBe(false)
    expect(trigger(w).get('.label').text()).toBe('Room for 2×2')
    expect(document.activeElement).toBe(trigger(w).element)
  })

  it.each(['ArrowDown', 'ArrowUp', 'Enter', ' '])('ouvre la liste depuis le bouton par la touche « %s »', async (k) => {
    const w = select()
    const event = new KeyboardEvent('keydown', { key: k, cancelable: true })
    trigger(w).element.dispatchEvent(event)
    await vi.waitFor(() => expect(listbox(w).exists()).toBe(true))
    expect(event.defaultPrevented).toBe(true)
  })

  it("n'ouvre pas la liste avec une autre touche", async () => {
    const w = select()
    await trigger(w).trigger('keydown', { key: 'a' })
    expect(listbox(w).exists()).toBe(false)
  })

  it('parcourt la liste au clavier, sans en sortir, et choisit avec Entrée', async () => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, 'ArrowUp')
    expect(activeLabel(w)).toBe('Free space: any')
    await key(w, 'ArrowDown')
    await key(w, 'ArrowDown')
    expect(activeLabel(w)).toBe('Room for 1×2')
    expect(listbox(w).attributes('aria-activedescendant')).toBe('size-opt-2')
    await key(w, 'End')
    await key(w, 'ArrowDown')
    expect(listbox(w).attributes('aria-activedescendant')).toBe('size-opt-7')
    expect(activeLabel(w)).toBe('Room for 2×4')
    await key(w, 'ArrowUp')
    expect(activeLabel(w)).toBe('Room for 2×3')
    await key(w, 'Home')
    expect(activeLabel(w)).toBe('Free space: any')
    await key(w, 'End')
    await key(w, 'Enter')
    expect(w.emitted('update:modelValue')).toEqual([['2x4']])
    expect(listbox(w).exists()).toBe(false)
  })

  it('empêche le défilement de la page par les touches de la liste', async () => {
    const w = select()
    await trigger(w).trigger('click')
    const prevented = ['ArrowDown', 'Home', ' '].map((k) => {
      const event = new KeyboardEvent('keydown', { key: k, cancelable: true })
      listbox(w).element.dispatchEvent(event)
      return event.defaultPrevented
    })
    expect(prevented).toEqual([true, true, true])
  })

  it('choisit avec Espace', async () => {
    const w = select('2x4')
    await trigger(w).trigger('click')
    await key(w, 'Home')
    await key(w, ' ')
    expect(w.emitted('update:modelValue')).toEqual([['']])
  })

  it.each(['Escape', 'Tab'])('ferme la liste sans rien choisir avec la touche « %s »', async (k) => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, k)
    expect(listbox(w).exists()).toBe(false)
    expect(w.emitted('update:modelValue')).toBeUndefined()
  })

  it('ignore les autres touches dans la liste', async () => {
    const w = select()
    await trigger(w).trigger('click')
    await key(w, 'a')
    expect(listbox(w).exists()).toBe(true)
    expect(activeLabel(w)).toBe('Free space: any')
  })

  it("ferme la liste sur un clic ailleurs, pas sur un clic dans la liste, puis n'écoute plus la page", async () => {
    const outside = document.createElement('div')
    document.body.appendChild(outside)
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = select()
    await trigger(w).trigger('click')
    await listbox(w).trigger('mousedown')
    expect(listbox(w).exists()).toBe(true)
    outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(listbox(w).exists()).toBe(false)
    expect(remove).toHaveBeenCalledWith('mousedown', expect.any(Function))
    outside.remove()
  })

  it("cesse d'écouter les clics de la page quand le sélecteur disparaît, liste ouverte", async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = select()
    await trigger(w).trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })
})
