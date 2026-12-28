/** @module-tag component */
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { api, type BufferedItem, type BufferView, type ItemRecord, type Status } from '../../../api'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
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

describe('buffer button on the row of an item', () => {
  it('is a framed icon button (small, not ghost), which offers to put the item in the buffer', () => {
    const b = mount(BufferToggle, { props: { item: rec('inventory') } }).get('button.buffer-toggle')
    expect(b.classes()).not.toContain('ghost')
    expect(b.classes()).toContain('small')
    expect(b.attributes('title')).toBe('Put in the buffer')
    expect(b.attributes('aria-label')).toBe('Put in the buffer')
    expect(b.attributes('aria-pressed')).toBe('false')
    expect(b.find('svg').exists()).toBe(true)
    expect(b.text()).toBe('')
  })

  it('offers to remove it when it is there, and stands out', () => {
    moveBuffer.entries = [ENTRY]
    const b = mount(BufferToggle, { props: { item: rec('inventory') } }).get('button.buffer-toggle')
    expect(b.attributes('title')).toBe('Remove from the buffer')
    expect(b.attributes('aria-label')).toBe('Remove from the buffer')
    expect(b.attributes('aria-pressed')).toBe('true')
    expect(b.classes()).toContain('on')
  })

  it('in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = mount(BufferToggle, { props: { item: rec('inventory') } })
    expect(w.get('button').attributes('title')).toBe('Mettre dans le tampon')
    moveBuffer.entries = [ENTRY]
    await w.vm.$nextTick()
    expect(w.get('button').attributes('title')).toBe('Retirer du tampon')
  })

  it('exists only for an item that the buffer accepts: not the belt, nor the stacks of runes', () => {
    for (const location of ['equipped', 'mercenary', 'inventory', 'stash', 'cube', 'stash-tab-2'])
      expect(mount(BufferToggle, { props: { item: rec(location) } }).find('button').exists(), location).toBe(true)
    for (const location of ['belt', 'stash-runes', 'corpse'])
      expect(mount(BufferToggle, { props: { item: rec(location) } }).find('button').exists(), location).toBe(false)
  })

  it('does not exist for a compact item (rune, gem, potion…), which does not leave its file', () => {
    const item = { ...rec('inventory'), compact: true }
    expect(mount(BufferToggle, { props: { item } }).find('button').exists()).toBe(false)
  })

  it('puts the item in the buffer on click, then removes it on the next click, without selecting the row', async () => {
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
