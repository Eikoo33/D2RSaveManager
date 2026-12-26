import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { AdvancedStatLine, Status } from '../api'
import { advancedLine } from '../statValues.fixture'
import { store } from '../store'
import AdvancedStats from './AdvancedStats.vue'

const panel = (lines: AdvancedStatLine[]) => mount(AdvancedStats, { props: { lines }, attachTo: document.body })
/** lines of the detail shown: [label, share] */
const detail = (w: ReturnType<typeof panel>) =>
  w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('advanced statistics of a wearer', () => {
  it('shows the text of each line as received, in the order received', () => {
    const w = panel([
      advancedLine({ text: '111% Better Chance of Getting Magic Items' }),
      advancedLine({ stat: 'item_aura', layer: 120, text: 'Level 12 Meditation Aura When Equipped' }),
      advancedLine({ stat: 'item_aura', layer: 98, text: 'Level 5 Might Aura When Equipped' }),
    ])
    expect(w.findAll('li').map((l) => l.text())).toEqual([
      '111% Better Chance of Getting Magic Items',
      'Level 12 Meditation Aura When Equipped',
      'Level 5 Might Aura When Equipped',
    ])
  })

  it('shows a dash instead of the list without any line', () => {
    const w = panel([])
    expect(w.find('ul').exists()).toBe(false)
    expect(w.get('.none').text()).toBe('—')
  })

  it('opens the detail by source of a line on a click: its sources, then their total', async () => {
    const line = (name: string, value: number) => ({ kind: 'item' as const, name, pieces: null, itemId: name, value })
    const w = panel([
      advancedLine({ text: '80% Extra Gold from Monsters', value: 80, sources: [line('Shako', 74), line('Ring', 6)] }),
    ])
    expect(w.find('.sources').exists()).toBe(false)
    const text = w.get('li button.value')
    expect(text.text()).toBe('80% Extra Gold from Monsters')
    await text.trigger('click')
    expect(detail(w)).toEqual([
      ['Shako', '+74'],
      ['Ring', '+6'],
      ['Total', '80'],
    ])
  })

  it('asks to show the item clicked in the detail of a line', async () => {
    const w = panel([advancedLine()])
    await w.get('li button.value').trigger('click')
    await w.get('.sources button.link').trigger('click')
    expect(w.emitted('pick')).toEqual([['Shako']])
  })

  it('names the sources of a text without a number, and shows neither their shares nor a total', async () => {
    const source = { kind: 'item' as const, name: 'Flame Rift', pieces: null, itemId: 'rift', value: 300 }
    const text = 'Monster Fire Immunity is Sundered'
    const w = panel([advancedLine({ text, value: 300, numbered: false, sources: [source] })])
    await w.get('li button.value').trigger('click')
    expect(detail(w)).toEqual([['Flame Rift']])
    await w.get('.sources button.link').trigger('click')
    expect(w.emitted('pick')).toEqual([['rift']])
  })
})
