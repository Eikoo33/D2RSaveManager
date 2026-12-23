import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import type { ItemRecord, SourceLine } from '../api'
import { provideSourceTones } from '../charmTones'
import StatSources from './StatSources.vue'

/** item record with only its identifier and what the tone reads */
const record = (id: string, category: string, uniqueId: number | null = null) =>
  ({ id, item: { category, uniqueId } }) as unknown as ItemRecord

const line = (over: Partial<SourceLine>): SourceLine => ({
  kind: 'item',
  name: null,
  pieces: null,
  itemId: null,
  value: 1,
  ...over,
})

describe('StatSources', () => {
  it('colours the whole line of a charm source; the base and the other items keep their colour', () => {
    const lines = [
      line({ kind: 'base', value: 10 }),
      line({ name: 'Grand Charm', itemId: 'c' }),
      line({ name: 'Hellfire Torch', itemId: 't' }),
      line({ name: 'Annihilus', itemId: 'a' }),
      line({ name: 'Shako', itemId: 's' }),
    ]
    const Sheet = defineComponent(() => {
      provideSourceTones(
        ref([record('c', 'char'), record('t', 'char', 400), record('a', 'char', 381), record('s', 'helm')]),
      )
      return () => h(StatSources, { lines, total: 14 })
    })
    const rows = mount(Sheet).findAll('tbody tr')
    expect(rows.map((r) => r.classes().filter((c) => c.startsWith('tone-')))).toEqual([
      [],
      ['tone-charm'],
      ['tone-torch'],
      ['tone-annihilus'],
      [],
      [],
    ])
  })
})
