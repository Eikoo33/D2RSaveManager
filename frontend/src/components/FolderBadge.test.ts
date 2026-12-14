import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import FolderBadge from './FolderBadge.vue'
import FolderIcon from './FolderIcon.vue'

describe("pastille d'un dossier d'archive", () => {
  it('montre le pictogramme de dossier, décoratif, avant son texte', () => {
    const w = mount(FolderBadge, { slots: { default: 'Mules' } })
    expect(w.element.tagName.toLowerCase()).toBe('span')
    expect(w.classes()).toEqual(['badge', 'archived'])
    expect(w.text()).toBe('Mules')
    const icon = w.getComponent(FolderIcon)
    expect(icon.attributes('aria-hidden')).toBe('true')
    expect(w.element.firstChild).toBe(icon.element)
  })

  it('transmet son titre', () => {
    const w = mount(FolderBadge, { attrs: { title: 'Invisible du jeu' }, slots: { default: 'old' } })
    expect(w.attributes('title')).toBe('Invisible du jeu')
  })
})
