import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { useDropdown } from './dropdown'

const Host = defineComponent({
  setup() {
    const root = ref<HTMLElement | null>(null)
    return { root, ...useDropdown(root) }
  },
  template: `
    <span ref="root" class="host">
      <button class="show" @click="show" />
      <button class="close" @click="close" />
      <ul v-if="open" class="list"><li class="option" /></ul>
    </span>`,
})

function clickOutside() {
  const outside = document.body.appendChild(document.createElement('div'))
  outside.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
  outside.remove()
}

describe('useDropdown', () => {
  afterEach(() => vi.restoreAllMocks())

  it("est fermée au départ, s'ouvre par show() et se ferme par close()", async () => {
    const w = mount(Host, { attachTo: document.body })
    expect(w.find('.list').exists()).toBe(false)
    await w.get('.show').trigger('click')
    expect(w.find('.list').exists()).toBe(true)
    await w.get('.close').trigger('click')
    expect(w.find('.list').exists()).toBe(false)
    w.unmount()
  })

  it("reste ouverte après un clic à l'intérieur et se ferme par un clic ailleurs dans la page", async () => {
    const w = mount(Host, { attachTo: document.body })
    await w.get('.show').trigger('click')
    await w.get('.option').trigger('mousedown')
    expect(w.find('.list').exists()).toBe(true)
    clickOutside()
    await w.vm.$nextTick()
    expect(w.find('.list').exists()).toBe(false)
    w.unmount()
  })

  it("n'écoute les clics de la page que pendant qu'elle est ouverte", async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = mount(Host, { attachTo: document.body })
    expect(add.mock.calls.filter(([type]) => type === 'mousedown')).toHaveLength(0)
    await w.get('.show').trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    await w.get('.close').trigger('click')
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
    w.unmount()
  })

  it("cesse d'écouter les clics de la page quand le composant disparaît, ouvert", async () => {
    const add = vi.spyOn(document, 'addEventListener')
    const remove = vi.spyOn(document, 'removeEventListener')
    const w = mount(Host, { attachTo: document.body })
    await w.get('.show').trigger('click')
    const listener = add.mock.calls.find(([type]) => type === 'mousedown')![1]
    w.unmount()
    expect(remove).toHaveBeenCalledWith('mousedown', listener)
  })
})
