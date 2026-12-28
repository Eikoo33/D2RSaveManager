/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, reactive } from 'vue'
import { store } from './store'
import { useCopiesLoading } from './copiesLoading'

/** promise to resolve or reject later, to observe the loading */
function deferred<T>() {
  let resolve!: (v: T) => void
  let reject!: (e: unknown) => void
  const promise = new Promise<T>((ok, ko) => ((resolve = ok), (reject = ko)))
  return { promise, resolve, reject }
}

const state = reactive<{ key: string | null }>({ key: null })
let fetch = vi.fn<(key: string) => Promise<string>>()

const Loaded = defineComponent({
  setup() {
    return useCopiesLoading(() => state.key, (key) => fetch(key))
  },
  template: '<p class="state">{{ loading ? "…" : info ?? "-" }}</p>',
})

enableAutoUnmount(afterEach)

beforeEach(() => {
  state.key = null
  store.revision = 0
  store.toasts.splice(0)
  fetch = vi.fn((key: string) => Promise.resolve(`réponse ${key}`))
})

describe('useCopiesLoading', () => {
  it('asks for nothing as long as there is no key', async () => {
    const w = mount(Loaded)
    await flushPromises()
    expect(w.find('.state').text()).toBe('-')
    expect(fetch).not.toHaveBeenCalled()
  })

  it('tells that it is loading, then shows the answer asked for the key', async () => {
    const d = deferred<string>()
    fetch.mockReturnValueOnce(d.promise)
    state.key = 'a'
    const w = mount(Loaded)
    expect(fetch).toHaveBeenCalledWith('a')
    expect(w.find('.state').text()).toBe('…')
    d.resolve('exemplaires de a')
    await flushPromises()
    expect(w.find('.state').text()).toBe('exemplaires de a')
  })

  it('loads again when the key changes, and empties when it disappears', async () => {
    state.key = 'a'
    const w = mount(Loaded)
    await flushPromises()
    state.key = 'b'
    await flushPromises()
    expect(fetch).toHaveBeenLastCalledWith('b')
    expect(w.find('.state').text()).toBe('réponse b')
    state.key = null
    await flushPromises()
    expect(w.find('.state').text()).toBe('-')
    expect(fetch).toHaveBeenCalledTimes(2)
  })

  it('loads again at each change of revision', async () => {
    state.key = 'a'
    mount(Loaded)
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(2)
  })

  it('forgets the answer of the former key at once when the key changes', async () => {
    state.key = 'a'
    const w = mount(Loaded)
    await flushPromises()
    const second = deferred<string>()
    fetch.mockReturnValueOnce(second.promise)
    state.key = 'b'
    await flushPromises()
    expect(w.vm.info).toBeNull()
  })

  it('ignores an answer that arrives after a change of key', async () => {
    const old = deferred<string>()
    fetch.mockReturnValueOnce(old.promise)
    state.key = 'a'
    const w = mount(Loaded)
    state.key = null
    await flushPromises()
    old.resolve('périmée')
    await flushPromises()
    expect(w.find('.state').text()).toBe('-')
  })

  it('keeps the answer of the last request when two requests for the same key cross', async () => {
    const [older, newer] = [deferred<string>(), deferred<string>()]
    fetch.mockReturnValueOnce(older.promise).mockReturnValueOnce(newer.promise)
    state.key = 'a'
    const w = mount(Loaded)
    store.revision++
    await flushPromises()
    newer.resolve('new copies')
    await flushPromises()
    older.resolve('old copies')
    await flushPromises()
    expect(w.find('.state').text()).toBe('new copies')
  })

  it('tells the loading until the last request has answered, without the failure of the older one', async () => {
    const [older, newer] = [deferred<string>(), deferred<string>()]
    fetch.mockReturnValueOnce(older.promise).mockReturnValueOnce(newer.promise)
    state.key = 'a'
    const w = mount(Loaded)
    store.revision++
    await flushPromises()
    older.reject(new Error('out of date'))
    await flushPromises()
    expect(w.find('.state').text()).toBe('…')
    expect(store.toasts).toEqual([])
    newer.resolve('new copies')
    await flushPromises()
    expect(w.find('.state').text()).toBe('new copies')
  })

  it('reports a failure with a message and stays empty', async () => {
    const d = deferred<string>()
    fetch.mockReturnValueOnce(d.promise)
    state.key = 'a'
    const w = mount(Loaded)
    d.reject(new Error('serveur injoignable'))
    await flushPromises()
    expect(w.find('.state').text()).toBe('-')
    expect(store.toasts.map((t) => t.text)).toEqual(['serveur injoignable'])
  })
})
