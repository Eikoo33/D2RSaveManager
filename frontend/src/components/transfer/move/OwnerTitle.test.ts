/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CharacterInfo, StashInfo, Status } from '../../../api'
import { CLASS_IMAGE } from '../../../classIcons'
import { store } from '../../../store'
import OwnerTitle from './OwnerTitle.vue'

const EIKAR = {
  id: '/Eikar',
  name: 'Eikar',
  folder: '',
  archived: false,
  classId: 0,
  className: 'Amazon',
  level: 95,
} as CharacterInfo
const STASH = { id: '/Shared.d2i', name: 'Shared stash SC', normalTabs: 5 } as StashInfo

const title = (owner: CharacterInfo | StashInfo) => mount(OwnerTitle, { props: { owner } })

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '^Mule' } as Status
})

describe('title of the window of an owner', () => {
  it('names a character in the colour of its class, with its portrait, its class and its level', () => {
    const w = title(EIKAR)
    expect(w.classes()).toContain('window-title')
    expect(w.get('.name').text()).toBe('Eikar')
    expect(w.get('.name').attributes('style')).toContain('color: #d9b04e')
    expect(w.get('.level').text()).toBe('Amazon level 95')
    expect(w.get('img.portrait').attributes('src')).toBe(CLASS_IMAGE[0])
    expect(w.get('img.portrait').attributes('style')).toContain('border-color: #d9b04e')
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('writes the class and the level in French', () => {
    store.status = { language: 'fr' } as Status
    expect(title({ ...EIKAR, className: 'Amazone' }).get('.level').text()).toBe('Amazone niveau 95')
  })

  it('marks a mule with its badge, and names the folder of an archived character', () => {
    const w = title({ ...EIKAR, name: 'MuleItemV', folder: 'Old', archived: true })
    expect(w.get('.badge.mule').text()).toBe('Mule')
    expect(w.get('.name').text()).toBe('MuleItemV (Old)')
  })

  it('shows the first two letters of a class without an image', () => {
    const w = title({ ...EIKAR, classId: 99, className: 'Monk' })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('.portrait').text()).toBe('Mo')
  })

  it('names a shared stash alone', () => {
    const w = title(STASH)
    expect(w.text()).toBe('Shared stash SC')
    expect(w.find('.portrait').exists()).toBe(false)
  })
})
