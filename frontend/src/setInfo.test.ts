import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { api, type SetInfo } from './api'
import { useSetInfo } from './setInfo'

const NAMES = { '3': "Cathan's Traps", '4': "Sigon's Complete Steel" }

it('gives the failure of the set shown alone, but tells each one to its caller', async () => {
  const key = ref<'3' | '4'>('3')
  const failed = vi.fn()
  let failLate!: (e: Error) => void
  vi.spyOn(api, 'set').mockImplementation((asked) =>
    asked === '3'
      ? new Promise((_, reject) => (failLate = reject))
      : Promise.resolve({ key: asked, name: NAMES['4'], members: [] } as SetInfo),
  )
  const w = mount(
    defineComponent({
      setup() {
        const { info, failure } = useSetInfo(() => key.value, failed)
        return () => h('p', `${info.value?.name} ${failure.value}`)
      },
    }),
  )
  key.value = '4'
  await flushPromises()
  const late = new Error('late')
  failLate(late)
  await flushPromises()
  expect(failed.mock.calls).toEqual([[late]])
  expect(w.text()).toBe(NAMES['4'])
  w.unmount()
})
