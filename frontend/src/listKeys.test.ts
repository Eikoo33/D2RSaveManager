/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { ref, type Ref } from 'vue'
import type { ItemRecord } from './api'
import { useListKeys } from './listKeys'

const record = (id: string) => ({ id }) as ItemRecord
const nothing = () => -1

describe('up / down arrows on a list of items', () => {
  it('leaves its arrows to a drop-down list', () => {
    const selected = ref<ItemRecord | null>(null)
    const onKey = useListKeys(() => [record('a')], selected, ref(null), '.item.sel', nothing)
    const select = document.createElement('select')
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', cancelable: true })
    select.dispatchEvent(ev)
    onKey(ev)
    expect(selected.value).toBeNull()
    expect(ev.defaultPrevented).toBe(false)
  })

  describe('on a list', () => {
    const listEl = ref(document.createElement('div'))
    listEl.value.innerHTML = '<p class="sel"></p>'
    const press = (selected: Ref<ItemRecord | null>, key: string) => {
      const ev = new KeyboardEvent('keydown', { key, cancelable: true })
      listEl.value.dispatchEvent(ev)
      useListKeys(() => ['a', 'b', 'c'].map(record), selected, listEl, '.sel', nothing)(ev)
      return ev.defaultPrevented
    }

    it.each(['ArrowDown', 'ArrowUp'])('takes the first item with %s when none is selected nor to go on from', (key) => {
      const selected = ref<ItemRecord | null>(null)
      expect(press(selected, key)).toBe(true)
      expect(selected.value?.id).toBe('a')
    })

    it.each([
      { key: 'ArrowDown', position: 0, next: 'b' },
      { key: 'ArrowUp', position: 2, next: 'b' },
      { key: 'ArrowUp', position: 3, next: 'c' },
    ])('without a selection, $key goes on from the position $position, to $next', ({ key, position, next }) => {
      const selected = ref<ItemRecord | null>(null)
      const steps: number[] = []
      const ev = new KeyboardEvent('keydown', { key })
      listEl.value.dispatchEvent(ev)
      const resume = (step: 1 | -1) => (steps.push(step), position)
      useListKeys(() => ['a', 'b', 'c'].map(record), selected, listEl, '.sel', resume)(ev)
      expect(selected.value!.id).toBe(next)
      expect(steps).toEqual([key === 'ArrowDown' ? 1 : -1])
    })

    it('goes on from the position given when the list does not hold the selected item', () => {
      const selected = ref<ItemRecord | null>(record('z'))
      const ev = new KeyboardEvent('keydown', { key: 'ArrowDown' })
      listEl.value.dispatchEvent(ev)
      useListKeys(() => ['a', 'b', 'c'].map(record), selected, listEl, '.sel', () => 1)(ev)
      expect(selected.value!.id).toBe('c')
    })

    it('goes up and down, no further than the first and the last item', () => {
      const selected = ref<ItemRecord | null>(record('b'))
      const ids = ['ArrowDown', 'ArrowDown', 'ArrowUp', 'ArrowUp', 'ArrowUp'].map((key) => {
        press(selected, key)
        return selected.value!.id
      })
      expect(ids).toEqual(['c', 'c', 'b', 'a', 'a'])
    })

    it('leaves the other keys to the page', () => {
      const selected = ref<ItemRecord | null>(record('b'))
      expect(press(selected, 'Enter')).toBe(false)
      expect(selected.value?.id).toBe('b')
    })
  })
})
