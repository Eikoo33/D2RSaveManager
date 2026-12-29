/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import FolderBadge from './FolderBadge.vue'
import FolderIcon from './FolderIcon.vue'

describe('badge of an archive folder', () => {
  it('shows the folder icon, decorative, before its text', () => {
    const w = mount(FolderBadge, { slots: { default: 'Mules' } })
    expect(w.element.tagName.toLowerCase()).toBe('span')
    expect(w.classes()).toEqual(['badge', 'archived'])
    expect(w.text()).toBe('Mules')
    const icon = w.getComponent(FolderIcon)
    expect(icon.attributes('aria-hidden')).toBe('true')
    expect(w.element.firstChild).toBe(icon.element)
  })

  it('names a folder alone, the whole sentence on hover and for a screen reader', () => {
    const w = mount(FolderBadge, { props: { folder: 'old' } })
    expect(w.get('.folder-name').text()).toBe('old')
    expect(w.get('.folder-name').attributes('aria-hidden')).toBe('true')
    expect(w.get('.sr-only').text()).toBe('Archived in “old”')
    expect(w.attributes('title')).toBe('Archived in “old”')
  })

  it('passes its title on', () => {
    const w = mount(FolderBadge, { attrs: { title: 'Invisible du jeu' }, slots: { default: 'old' } })
    expect(w.attributes('title')).toBe('Invisible du jeu')
  })
})
