/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, type Component } from 'vue'
import { store } from './store'
import type { Status } from './api'
import { onDemand } from './onDemand'
import ButtonIcon from './components/common/ButtonIcon.vue'

enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  store.status = null
  localStorage.setItem('lang', 'en')
})
afterEach(() => {
  vi.useRealTimers()
})

const Greeting = defineComponent({
  props: { name: { type: String, required: true } },
  setup: (props) => () => h('p', `Hello ${props.name}`),
})

/** the view in the element of its parent */
const show = (view: Component) => mount(() => h('div', h(view, { name: 'Azula' })))

/** what `import()` answers: Vue recognises a module by this tag */
const module = { default: Greeting, [Symbol.toStringTag]: 'Module' }

/** a view whose load ends when the test says so */
function pendingLoad() {
  let done!: (view: { default: Component }) => void
  let fail!: (e: Error) => void
  const load = new Promise<{ default: Component }>((resolve, reject) => ([done, fail] = [resolve, reject]))
  return { loader: () => load, done: () => done(module), fail: () => fail(new Error('gone')) }
}

describe('view loaded on demand', () => {
  it('shows the view once its file is loaded, with what its parent gives it', async () => {
    const { loader, done } = pendingLoad()
    const w = show(onDemand(loader))
    await flushPromises()
    expect(w.text()).toBe('')
    done()
    await flushPromises()
    expect(w.text()).toBe('Hello Azula')
  })

  it.each([
    ['en', 'Loading…'],
    ['fr', 'Chargement…'],
  ] as const)('tells in %s that the view loads after 200 ms, never before', async (language, text) => {
    store.status = { language } as Status
    const { loader, done } = pendingLoad()
    const w = show(onDemand(loader))
    await vi.advanceTimersByTimeAsync(199)
    expect(w.text()).toBe('')
    await vi.advanceTimersByTimeAsync(1)
    expect(w.get('.empty').text()).toBe(text)
    done()
    await flushPromises()
    expect(w.text()).toBe('Hello Azula')
  })

  it.each([
    ['en', 'This view could not be loaded.', 'Reload the page'],
    ['fr', "Cette vue n'a pas pu être chargée.", 'Recharger la page'],
  ] as const)('tells in %s that the load failed, and reloads the page on request', async (language, text, action) => {
    store.status = { language } as Status
    vi.spyOn(console, 'error').mockImplementation(() => {})
    vi.spyOn(console, 'warn').mockImplementation(() => {})
    const reload = vi.spyOn(location, 'reload').mockImplementation(() => {})
    const { loader, fail } = pendingLoad()
    const w = show(onDemand(loader))
    fail()
    await flushPromises()
    const error = w.get('.empty .error-text')
    expect(error.text()).toBe(text)
    // read at once by a screen reader
    expect(error.attributes('role')).toBe('alert')
    const button = w.get('.empty button.small')
    expect(button.text()).toBe(action)
    expect(button.getComponent(ButtonIcon).props('name')).toBe('refresh')
    expect(reload).not.toHaveBeenCalled()
    await button.trigger('click')
    expect(reload).toHaveBeenCalledOnce()
  })
})
