/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status, UsableSkill } from '../../../api'
import { ATTACK, MIGHT, SMITE, usableSkill } from '../../../selectedSkills.fixture'
import { store } from '../../../store'
import SkillMenu from './SkillMenu.vue'

const THROW = usableSkill(2, 'Throw', { level: null, base: 0, cell: null })
const TELEPORT = usableSkill(54, 'Teleport', { base: 0, cell: null })
const ZEAL = usableSkill(106, 'Zeal', { base: 20, level: 20, cell: { tree: 1, row: 4, column: 2 } })
const CHARGE = usableSkill(107, 'Charge', { base: 1, level: 1, cell: { tree: 1, row: 4, column: 1 } })
// not in the order of the menu
const OPTIONS = [TELEPORT, ATTACK, MIGHT, ZEAL, CHARGE, SMITE, THROW]
const TREES = ['Combat Skills', 'Offensive Auras', 'Defensive Auras']

const menu = (options: UsableSkill[] = OPTIONS, selectedId = 97) =>
  mount(SkillMenu, { props: { label: 'Left', options, trees: TREES, selectedId }, attachTo: document.body })
type W = ReturnType<typeof menu>
const icons = (w: W) => w.findAll('[role="menuitemradio"]')
const icon = (w: W, name: string) => icons(w).find((b) => b.attributes('aria-label')!.startsWith(name))!
const shown = (w: W) => w.get('.pointed').text()
const focused = () => document.activeElement!.getAttribute('aria-label')

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

describe('SkillMenu', () => {
  it('has Attack and Throw first, then each tree in the order of its cells, then the skills of the items', () => {
    const groups = menu()
      .findAll('[role="group"]')
      .map((g) => [
        g.find('.tree-name').exists() ? g.get('.tree-name').text() : null,
        ...g.findAll('button').map((b) => b.attributes('aria-label')),
      ])
    expect(groups).toEqual([
      [null, 'Attack', 'Throw'],
      ['Combat Skills', 'Smite · lvl 6', 'Charge · lvl 1', 'Zeal · lvl 20'],
      ['Offensive Auras', 'Might · lvl 12 · aura'],
      ['Skills from items', 'Teleport · lvl 1'],
    ])
  })

  it('writes the level on the corner of an icon, in blue when the items raise it, none for Attack', () => {
    const w = menu()
    const level = (name: string) => icon(w, name).find('.level')
    expect(level('Attack').exists()).toBe(false)
    expect([level('Smite').text(), level('Smite').classes('raised')]).toEqual(['6', true])
    expect([level('Zeal').text(), level('Zeal').classes('raised')]).toEqual(['20', false])
  })

  it('outlines the chosen skill, gives it the focus and names it at the bottom', () => {
    const w = menu()
    expect(icons(w).filter((b) => b.attributes('aria-checked') === 'true')).toHaveLength(1)
    expect(icon(w, 'Smite').classes('selected')).toBe(true)
    expect(focused()).toBe('Smite · lvl 6')
    expect(shown(w)).toBe('Smite · lvl 6')
  })

  it('names at the bottom the icon under the pointer, then the one that takes the focus', async () => {
    const w = menu()
    await icon(w, 'Might').trigger('mouseenter')
    expect(shown(w)).toBe('Might · lvl 12 · aura')
    await icon(w, 'Attack').trigger('focus')
    expect(shown(w)).toBe('Attack')
  })

  it('goes from icon to icon with the arrows, round the ends', async () => {
    const w = menu()
    const press = async (key: string) => {
      await w.get(`[aria-label="${focused()}"]`).trigger('keydown', { key })
      return focused()
    }
    expect(await press('ArrowRight')).toBe('Charge · lvl 1')
    expect(await press('ArrowDown')).toBe('Zeal · lvl 20')
    expect(await press('ArrowLeft')).toBe('Charge · lvl 1')
    expect(await press('ArrowUp')).toBe('Smite · lvl 6')
    await icon(w, 'Teleport').trigger('focus')
    ;(icon(w, 'Teleport').element as HTMLButtonElement).focus()
    expect(await press('ArrowRight')).toBe('Attack')
    expect(await press('ArrowLeft')).toBe('Teleport · lvl 1')
  })

  it('emits the skill clicked', async () => {
    const w = menu()
    await icon(w, 'Attack').trigger('click')
    expect(w.emitted('choose')).toEqual([[0]])
  })

  it('emits escape, and keeps its keys from the sheet behind, except Tab', async () => {
    const heard = vi.fn()
    document.body.addEventListener('keydown', heard)
    const w = menu()
    await icon(w, 'Smite').trigger('keydown', { key: 'a' })
    await icon(w, 'Smite').trigger('keydown', { key: 'Escape' })
    expect(heard).not.toHaveBeenCalled()
    expect(w.emitted('escape')).toHaveLength(1)
    await icon(w, 'Smite').trigger('keydown', { key: 'Tab' })
    expect(heard).toHaveBeenCalledOnce()
    document.body.removeEventListener('keydown', heard)
  })

  it('writes its words in the language of the interface, and names the items in their own language', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = menu()
    expect(icons(w).at(-2)!.attributes('aria-label')).toBe('Might · niv. 12 · aura')
    expect(w.findAll('.tree-name').at(-1)!.text()).toBe('Skills from items')
  })
})
