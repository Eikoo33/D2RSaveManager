import { describe, expect, it } from 'vitest'
import { ref } from 'vue'
import type { ItemRecord } from './api'
import { useListKeys } from './listKeys'

const record = (id: string) => ({ id }) as ItemRecord

describe('flèches haut / bas sur une liste d’objets', () => {
  it('laisse ses flèches à une liste déroulante', () => {
    const selected = ref<ItemRecord | null>(null)
    const onKey = useListKeys(() => [record('a')], selected, ref(null), '.item.sel')
    const select = document.createElement('select')
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', cancelable: true })
    select.dispatchEvent(ev)
    onKey(ev)
    expect(selected.value).toBeNull()
    expect(ev.defaultPrevented).toBe(false)
  })
})
