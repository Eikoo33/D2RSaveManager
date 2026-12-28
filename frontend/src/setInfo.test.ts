/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { api, type SetInfo } from './api'
import { useSetInfo } from './setInfo'

const SIGON = { key: '4', name: "Sigon's Complete Steel", members: [] } as SetInfo
const key = ref<string | null>(null)
const failed = vi.fn()

/** what the composable gives: the name of the set, its failure, and "loading" while it reads */
const open = () =>
  mount(
    defineComponent({
      setup() {
        const { info, failure, loading } = useSetInfo(() => key.value, failed)
        return () => h('p', [info.value?.name, failure.value, loading.value && 'loading'].filter(Boolean).join(', '))
      },
    }),
  )
async function show(shown: string | null) {
  key.value = shown
  await flushPromises()
}

enableAutoUnmount(afterEach)
beforeEach(() => {
  key.value = '4'
  failed.mockReset()
})

it('gives the failure of the set shown alone, but tells each one to its caller', async () => {
  let failLate!: (e: Error) => void
  vi.spyOn(api, 'set').mockImplementation((asked) =>
    asked === '3' ? new Promise((_, reject) => (failLate = reject)) : Promise.resolve(SIGON),
  )
  key.value = '3'
  const w = open()
  await show('4')
  const late = new Error('late')
  failLate(late)
  await flushPromises()
  expect(failed.mock.calls).toEqual([[late]])
  expect(w.text()).toBe(SIGON.name)
})

it.each([
  ['a set already read', '4', SIGON.name],
  ['an item outside a set', null, ''],
])('no longer waits for the answer of the former set once it shows %s', async (_, shown, text) => {
  vi.spyOn(api, 'set').mockImplementation((asked) => (asked === '3' ? new Promise(() => {}) : Promise.resolve(SIGON)))
  const w = open()
  await show('3')
  expect(w.text()).toBe('loading')
  await show(shown)
  expect(w.text()).toBe(text)
})
