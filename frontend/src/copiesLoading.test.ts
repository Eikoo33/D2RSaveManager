import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, reactive } from 'vue'
import { store } from './store'
import { useCopiesLoading } from './copiesLoading'

/** promesse à résoudre ou rejeter plus tard, pour observer le chargement */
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
  it("ne demande rien tant qu'il n'y a pas de clé", async () => {
    const w = mount(Loaded)
    await flushPromises()
    expect(w.find('.state').text()).toBe('-')
    expect(fetch).not.toHaveBeenCalled()
  })

  it('indique le chargement, puis montre la réponse demandée pour la clé', async () => {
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

  it('recharge quand la clé change, et se vide quand elle disparaît', async () => {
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

  it('recharge à chaque changement de révision', async () => {
    state.key = 'a'
    mount(Loaded)
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(fetch).toHaveBeenCalledTimes(2)
  })

  it("ignore une réponse arrivée après un changement de clé", async () => {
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

  it("signale un échec par un message et reste vide", async () => {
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
