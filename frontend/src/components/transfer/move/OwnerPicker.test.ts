/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CharacterInfo, StashInfo, Status } from '../../../api'
import { store } from '../../../store'
import OwnerPicker from './OwnerPicker.vue'

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false },
  { id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash' }] as StashInfo[]

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

const open = (modelValue = '', stashes = STASHES) =>
  mount(OwnerPicker, { props: { characters: CHARACTERS, stashes, modelValue } })

const lists = (w: VueWrapper) => w.findAll<HTMLSelectElement>('select.owner')
const stashButtons = (w: VueWrapper) => w.findAll('button.stash-owner')

describe('choice of the owner of a side', () => {
  /** each list: its value, then its options (value, text) */
  const shown = (w: VueWrapper) =>
    lists(w).map((l) => [l.element.value, ...[...l.element.options].map((o) => [o.value, o.textContent!.trim()])])

  it('offers side by side the active characters and the mules, each with its prompt, then the shared stash', () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    expect(shown(w)).toEqual([
      ['', ['', 'Active character…'], ['Mules/Bob', 'Bob (Mules)']],
      ['', ['', 'Mule…'], ['/Azula', 'Azula']],
    ])
    expect(lists(w).map((l) => l.classes('unset'))).toEqual([true, true])
    // the shared stash of the mode shown: a framed button with its name, after the lists
    const [button] = stashButtons(w)
    expect(stashButtons(w)).toHaveLength(1)
    expect(button.text()).toBe('Shared stash')
    expect(button.attributes('type')).toBe('button')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('aria-pressed')).toBe('false')
    expect(button.element.previousElementSibling).toBe(lists(w)[1].element)
  })

  it('has a button per shared stash returned, none when there is none', () => {
    const other = { ...STASHES[0], id: '/Other.d2i', name: 'Shared stash HC' }
    expect(stashButtons(open('', [...STASHES, other])).map((b) => b.text())).toEqual([
      'Shared stash',
      'Shared stash HC',
    ])
    const w = open('', [])
    expect(stashButtons(w)).toHaveLength(0)
    expect(lists(w)).toHaveLength(1)
  })

  it('keeps the order of the characters in their list, and does not show an empty list', () => {
    const w = open()
    expect(shown(w).map((l) => l.slice(1).map((o) => o[1]))).toEqual([['Active character…', 'Azula', 'Bob (Mules)']])
    store.status = { language: 'en', muleRegex: '.' } as Status
    expect(shown(open()).map((l) => l[1][1])).toEqual(['Mule…'])
  })

  it('names the prompts of the lists in French', () => {
    store.status = { language: 'fr', muleRegex: '^Azu' } as Status
    expect(shown(open()).map((l) => l[1][1])).toEqual(['Personnage actif…', 'Mule…'])
  })

  it('shows the owner of the side in its own control only', async () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open('/Azula')
    expect(lists(w).map((l) => [l.element.value, l.classes('unset')])).toEqual([
      ['', true],
      ['/Azula', false],
    ])
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('false')
    await w.setProps({ modelValue: '/Shared.d2i' })
    expect(lists(w).map((l) => l.element.value)).toEqual(['', ''])
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('true')
    expect(stashButtons(w)[0].classes()).toContain('on')
  })

  it('sends the owner chosen in a list or by a button, and none for the prompt of a list', async () => {
    const w = open()
    await lists(w)[0].setValue('/Azula')
    await stashButtons(w)[0].trigger('click')
    await lists(w)[0].setValue('')
    expect(w.emitted('update:modelValue')).toEqual([['/Azula'], ['/Shared.d2i'], ['']])
  })
})
