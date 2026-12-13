import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, Status } from '../api'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import BufferMark from './BufferMark.vue'

const ENTRY = { reference: 'ref-4', name: 'Ruby Small Charm', itemId: '/Azula#4' } as BufferedItem

beforeEach(() => {
  store.status = { language: 'en' } as Status
  moveBuffer.entries = []
})

describe("marque d'un objet du tampon", () => {
  it("n'apparaît pas pour un objet hors du tampon", () => {
    moveBuffer.entries = [ENTRY]
    expect(mount(BufferMark, { props: { itemId: '/Azula#5' } }).find('.buffer-mark').exists()).toBe(false)
  })

  it('est une petite icône, nommée « In the buffer » en infobulle et pour les lecteurs d’écran', () => {
    moveBuffer.entries = [ENTRY]
    const mark = mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark')
    expect(mark.attributes('title')).toBe('In the buffer')
    expect(mark.attributes('aria-label')).toBe('In the buffer')
    expect(mark.attributes('role')).toBe('img')
    expect(mark.find('svg').exists()).toBe(true)
  })

  it('« Dans le tampon » en français', () => {
    store.status = { language: 'fr' } as Status
    moveBuffer.entries = [ENTRY]
    const mark = mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark')
    expect(mark.attributes('title')).toBe('Dans le tampon')
    expect(mark.attributes('aria-label')).toBe('Dans le tampon')
  })

  it("suit le tampon : apparaît quand l'objet y entre, disparaît quand il en sort", async () => {
    const w = mount(BufferMark, { props: { itemId: '/Azula#4' } })
    expect(w.find('.buffer-mark').exists()).toBe(false)
    moveBuffer.entries = [ENTRY]
    await w.vm.$nextTick()
    expect(w.find('.buffer-mark').exists()).toBe(true)
    moveBuffer.entries = []
    await w.vm.$nextTick()
    expect(w.find('.buffer-mark').exists()).toBe(false)
  })

  it("n'affiche pas de nombre pour un seul objet", () => {
    moveBuffer.entries = [ENTRY]
    expect(mount(BufferMark, { props: { itemId: '/Azula#4' } }).get('.buffer-mark').text()).toBe('')
  })

  it("pour des exemplaires regroupés, compte ceux qui sont dans le tampon", async () => {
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
