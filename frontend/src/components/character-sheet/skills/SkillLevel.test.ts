/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import type { SourceLine, Status } from '../../../api'
import { store } from '../../../store'
import SkillLevel from './SkillLevel.vue'

const LINES: SourceLine[] = [
  { kind: 'base', name: null, pieces: null, itemId: null, value: 20 },
  { kind: 'item', name: 'Harlequin Crest', pieces: null, itemId: 'shako', value: 2 },
  { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3, itemId: null, value: 1 },
]

const skillLevel = (lines = LINES) => mount(SkillLevel, { props: { level: 23, lines, raised: true } })
type W = ReturnType<typeof skillLevel>
const bubble = (w: W) => w.find<HTMLElement>('.sources')

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('level of a skill', () => {
  it('shows no bubble without a source', async () => {
    const w = skillLevel([])
    await w.get('.level').trigger('mouseenter')
    expect(bubble(w).exists()).toBe(false)
  })

  it('writes its composition in the language of the items, without a link', async () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = skillLevel()
    await w.get('.level').trigger('mouseenter')
    expect(bubble(w).text()).toContain('Tal Rasha’s Wrappings (3 pieces)')
    expect(w.find('button').exists()).toBe(false)
  })

  it('chooses the skill on a click, without keeping the bubble; the keyboard only stops at the icon', async () => {
    const w = skillLevel()
    const level = w.get('.level')
    await level.trigger('mouseenter')
    await level.trigger('click')
    expect(w.emitted('choose')).toEqual([[]])
    await level.trigger('mouseleave')
    expect(bubble(w).exists()).toBe(false)
    expect(level.attributes('tabindex')).toBeUndefined()
  })
})

describe('place of the bubble', () => {
  /** sheet that scrolls, 600 × 500 at (100, 100), and the bubble, 200 × 120 */
  const SHEET = new DOMRect(100, 100, 600, 500)
  const BUBBLE = { width: 200, height: 120 }

  /** place of the bubble in the window, for a level of 18 × 16 at (x, y) in a cell that starts 40 px before it */
  async function placed(x: number, y: number, change: (w: W, size: typeof BUBBLE) => unknown = () => {}) {
    const size = { ...BUBBLE }
    const cell = new DOMRect(x - 40, y - 30, 60, 84)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
      if (this.matches('.level')) return new DOMRect(x, y, 18, 16)
      if (this.matches('.sources')) return new DOMRect(0, 0, size.width, size.height)
      return this.matches('.sheet') ? SHEET : cell
    })
    const sheet = document.createElement('div')
    sheet.className = 'sheet'
    sheet.style.overflow = 'auto'
    document.body.append(sheet)
    const w = mount(SkillLevel, { props: { level: 23, lines: LINES, raised: true }, attachTo: sheet })
    await w.get('.level').trigger('mouseenter')
    await change(w, size)
    await nextTick()
    const { left, top } = bubble(w).element.style
    sheet.remove()
    return { left: cell.left + parseFloat(left), top: cell.top + parseFloat(top) }
  }

  it('is on the right of the level, at its height', async () => {
    expect(await placed(200, 200)).toEqual({ left: 222, top: 200 })
  })

  it('is on the left of the level near the right edge of the sheet, clear of its scroll bar', async () => {
    // on the right, it would end at 690: under the scroll bar, which starts there
    expect(await placed(468, 200)).toEqual({ left: 264, top: 200 })
  })

  it('goes up near the bottom of the sheet', async () => {
    expect(await placed(200, 560)).toEqual({ left: 222, top: 600 - 12 - 120 })
  })

  it('is found again when the composition changes under the pointer, with the weapon set', async () => {
    const higher = (w: W, size: typeof BUBBLE) => {
      size.height = 300
      return w.setProps({ lines: [...LINES, ...LINES] })
    }
    expect(await placed(200, 400)).toEqual({ left: 222, top: 400 })
    expect(await placed(200, 400, higher)).toEqual({ left: 222, top: 600 - 12 - 300 })
  })
})
