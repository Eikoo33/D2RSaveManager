import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { api, type BufferedItem, type BufferView, type ItemRecord, type Status } from '../api'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import BufferToggle from './BufferToggle.vue'

const rec = (location: string) =>
  ({ id: '/Azula#4', item: { name: 'Ruby Small Charm' }, ownerId: '/Azula', location }) as ItemRecord
const ENTRY = { reference: 'ref-4', name: 'Ruby Small Charm', itemId: '/Azula#4' } as BufferedItem
const view = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  moveBuffer.entries = []
})

describe('bouton du tampon sur la ligne d’un objet', () => {
  it('est un bouton icône encadré (small, pas ghost), qui propose de mettre l’objet dans le tampon', () => {
    const b = mount(BufferToggle, { props: { item: rec('inventory') } }).get('button.buffer-toggle')
    expect(b.classes()).not.toContain('ghost')
    expect(b.classes()).toContain('small')
    expect(b.attributes('title')).toBe('Put in the buffer')
    expect(b.attributes('aria-label')).toBe('Put in the buffer')
    expect(b.attributes('aria-pressed')).toBe('false')
    expect(b.find('svg').exists()).toBe(true)
    expect(b.text()).toBe('')
  })

  it('propose de le retirer quand il y est, et se distingue', () => {
    moveBuffer.entries = [ENTRY]
    const b = mount(BufferToggle, { props: { item: rec('inventory') } }).get('button.buffer-toggle')
    expect(b.attributes('title')).toBe('Remove from the buffer')
    expect(b.attributes('aria-label')).toBe('Remove from the buffer')
    expect(b.attributes('aria-pressed')).toBe('true')
    expect(b.classes()).toContain('on')
  })

  it('en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = mount(BufferToggle, { props: { item: rec('inventory') } })
    expect(w.get('button').attributes('title')).toBe('Mettre dans le tampon')
    moveBuffer.entries = [ENTRY]
    await w.vm.$nextTick()
    expect(w.get('button').attributes('title')).toBe('Retirer du tampon')
  })

  it("n'existe que pour un objet que le tampon accepte : pas la ceinture, ni les piles de runes", () => {
    for (const location of ['equipped', 'mercenary', 'inventory', 'stash', 'cube', 'stash-tab-2'])
      expect(mount(BufferToggle, { props: { item: rec(location) } }).find('button').exists(), location).toBe(true)
    for (const location of ['belt', 'stash-runes', 'corpse'])
      expect(mount(BufferToggle, { props: { item: rec(location) } }).find('button').exists(), location).toBe(false)
  })

  it("n'existe pas pour un objet compact (rune, gemme, potion…), qui ne quitte pas son fichier", () => {
    const item = { ...rec('inventory'), compact: true }
    expect(mount(BufferToggle, { props: { item } }).find('button').exists()).toBe(false)
  })

  it("met l'objet dans le tampon au clic, puis le retire au clic suivant, sans sélectionner la ligne", async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view())
    const parentClick = vi.fn()
    const item = rec('inventory')
    const w = mount(defineComponent({ setup: () => () => h('div', { onClick: parentClick }, [h(BufferToggle, { item })]) }))
    await w.get('button').trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('/Azula#4')
    expect(w.get('button').attributes('title')).toBe('Remove from the buffer')
    await w.get('button').trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('ref-4')
    expect(w.get('button').attributes('title')).toBe('Put in the buffer')
    expect(parentClick).not.toHaveBeenCalled()
  })
})
