/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../api'
import { store } from '../../store'
import ViewSelector from './ViewSelector.vue'

const OPTIONS = [
  { value: 'all', label: 'All', count: 1676 },
  { value: 'missing', label: 'Missing', count: 0 },
  { value: 'other', label: 'Other', title: 'Every other entry' },
]

const selector = (props: { showLabel?: boolean; wide?: boolean; compact?: boolean; stacked?: boolean } = {}) =>
  mount(ViewSelector<string>, { props: { label: 'Show', options: OPTIONS, modelValue: 'all', ...props } })
/** text of each button, with plain spaces */
const texts = (w: ReturnType<typeof selector>) => w.findAll('button').map((b) => b.text().replace(/\s/g, ' '))

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('view selector', () => {
  it('shows a button per view, with its count when it has one, even zero', () => {
    const w = selector()
    expect(texts(w)).toEqual(['All 1,676', 'Missing 0', 'Other'])
    expect(w.findAll('button').map((b) => b.attributes('type'))).toEqual(['button', 'button', 'button'])
    expect(w.findAll('button').map((b) => b.find('.count').exists())).toEqual([true, true, false])
  })

  it('writes the count over its total when the view has one', () => {
    const options = [{ value: 'all', label: 'Quests', count: 1080, total: 2081 }]
    const w = mount(ViewSelector<string>, { props: { label: 'Show', options, modelValue: 'all' } })
    expect(texts(w)).toEqual(['Quests 1,080 / 2,081'])
  })

  it('writes the counts in the format of the interface', () => {
    store.status = { language: 'fr' } as Status
    expect(texts(selector())[0]).toBe('All 1 676')
  })

  it('explains a view on hover when its label is short', () => {
    expect(selector().findAll('button').map((b) => b.attributes('title'))).toEqual([
      undefined,
      undefined,
      'Every other entry',
    ])
  })

  it('lights the open view and tells it to a screen reader', async () => {
    const w = selector()
    const open = () => w.findAll('button').map((b) => [b.classes('on'), b.attributes('aria-pressed')])
    expect(open()).toEqual([[true, 'true'], [false, 'false'], [false, 'false']])
    await w.setProps({ modelValue: 'missing' })
    expect(open()).toEqual([[false, 'false'], [true, 'true'], [false, 'false']])
  })

  it('sends the view clicked', async () => {
    const w = selector()
    await w.findAll('button')[1].trigger('click')
    expect(w.emitted('update:modelValue')).toEqual([['missing']])
  })

  it('names its group of buttons, and writes this name above them only on request', () => {
    const w = selector()
    expect(w.get('[role="group"]').attributes('aria-label')).toBe('Show')
    expect(w.find('.selector-label').exists()).toBe(false)
    const label = selector({ showLabel: true }).get('.selector-label')
    expect(label.text()).toBe('Show')
    // the group already has this name: a screen reader does not say it twice
    expect(label.attributes('aria-hidden')).toBe('true')
  })

  it('fills the width of its column, or takes the height of a title, on request', () => {
    const looks = (w: ReturnType<typeof selector>) => w.get('[role="group"]').classes()
    expect(looks(selector())).toEqual(['views'])
    expect(looks(selector({ wide: true }))).toEqual(['views', 'wide'])
    expect(looks(selector({ compact: true }))).toEqual(['views', 'compact'])
  })

  it('puts its buttons one under the other on request, for long labels in a narrow place', () => {
    expect(selector({ stacked: true }).get('[role="group"]').classes()).toEqual(['views', 'stacked'])
  })
})
