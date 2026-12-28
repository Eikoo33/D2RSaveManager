import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import type { ItemRecord } from './api'
import { charmTone, provideSourceTones, useSourceTone } from './charmTones'

/** described item reduced to what the tone reads: its category and its unique */
const item = (category: string, uniqueId: number | null = null) => ({
  category,
  uniqueId,
})
/** item record reduced to its identifier and its description */
const record = (id: string, category: string, uniqueId: number | null = null) =>
  ({ id, item: item(category, uniqueId) }) as unknown as ItemRecord

describe('charmTone', { tags: ['unit'] }, () => {
  it('a charm, of any quality, has the tone of the charms', () => {
    expect(charmTone(item('char'))).toBe('charm')
    // any unique (Gheed's Fortune)
    expect(charmTone(item('char', 401))).toBe('charm')
  })

  it('the Hellfire Torch and Annihilus have their own tone', () => {
    expect(charmTone(item('char', 400))).toBe('torch')
    expect(charmTone(item('char', 381))).toBe('annihilus')
  })

  it('an item that is not a charm has no tone', () => {
    expect(charmTone(item('ring', 381))).toBeNull()
  })
})

describe('provideSourceTones / useSourceTone', { tags: ['component'] }, () => {
  /** class of each identifier, read by a child component of the provider */
  const classes = (provided: boolean, ids: (string | null | undefined)[]) => {
    const Child = defineComponent(() => {
      const tone = useSourceTone()
      return () => h('p', ids.map((id) => String(tone(id))).join(' '))
    })
    const Parent = defineComponent(() => {
      if (provided) provideSourceTones(ref([record('c', 'char'), record('t', 'char', 400), record('r', 'ring')]))
      return () => h(Child)
    })
    return mount(Parent).text()
  }

  it('the class of a source follows the tone of its item among those of the sheet', () => {
    expect(classes(true, ['c', 't', 'r', 'absent', null, undefined])).toBe('tone-charm tone-torch null null null null')
  })

  it('without a provider, no source has a tone', () => {
    expect(classes(false, ['c'])).toBe('null')
  })
})
