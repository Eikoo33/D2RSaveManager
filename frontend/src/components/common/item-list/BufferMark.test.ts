/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, Status } from '../../../api'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
import BufferMark from './BufferMark.vue'

const ENTRY = { reference: 'ref-4', name: 'Ruby Small Charm', itemId: '/Azula#4' } as BufferedItem

beforeEach(() => {
  store.status = { language: 'en' } as Status
  moveBuffer.entries = []
})

describe('mark of an item in the buffer', () => {
  it('does not appear for an item outside the buffer', () => {
    moveBuffer.entries = [ENTRY]
    expect(mount(BufferMark, { props: { itemId: '/Azula#5' } }).find('.buffer-mark').exists()).toBe(false)
  })

  it('is a small icon, named "In the buffer" in its tooltip and for screen readers', () => {
    moveBuffer.entries = [ENTRY]
    const mark = mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark')
    expect(mark.attributes('title')).toBe('In the buffer')
    expect(mark.attributes('aria-label')).toBe('In the buffer')
    expect(mark.attributes('role')).toBe('img')
    expect(mark.find('svg').exists()).toBe(true)
  })

  it('"Dans le tampon" in French', () => {
    store.status = { language: 'fr' } as Status
    moveBuffer.entries = [ENTRY]
    const mark = mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark')
    expect(mark.attributes('title')).toBe('Dans le tampon')
    expect(mark.attributes('aria-label')).toBe('Dans le tampon')
  })

  it('follows the buffer: appears when the item enters it, disappears when it leaves it', async () => {
    const w = mount(BufferMark, { props: { itemId: '/Azula#4' } })
    expect(w.find('.buffer-mark').exists()).toBe(false)
    moveBuffer.entries = [ENTRY]
    await w.vm.$nextTick()
    expect(w.find('.buffer-mark').exists()).toBe(true)
    moveBuffer.entries = []
    await w.vm.$nextTick()
    expect(w.find('.buffer-mark').exists()).toBe(false)
  })

  it('shows no number for a single item', () => {
    moveBuffer.entries = [ENTRY]
    expect(mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark').text()).toBe('')
  })

  it('for grouped copies, counts those that are in the buffer', async () => {
    const copies = ['/Azula#4', '/Azula#5', '/Bob#1']
    const w = mount(BufferMark, { props: { itemId: copies } })
    expect(w.find('.buffer-mark').exists()).toBe(false)
    moveBuffer.entries = [ENTRY, { ...ENTRY, reference: 'ref-b1', itemId: '/Bob#1' }]
    await w.vm.$nextTick()
    const mark = w.get('.buffer-mark')
    expect(mark.text()).toBe('×2')
    expect(mark.attributes('title')).toBe('In the buffer')
  })
})
