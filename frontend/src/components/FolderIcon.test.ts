import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import FolderIcon from './FolderIcon.vue'

describe('pictogramme de dossier', () => {
  it('dessine le dossier fermé, décoratif, et garde la classe donnée par le parent', () => {
    const w = mount(FolderIcon, { attrs: { class: 'icon' } })
    expect(w.element.tagName.toLowerCase()).toBe('svg')
    expect(w.attributes()).toMatchObject({ class: 'icon', viewBox: '0 0 20 20', 'aria-hidden': 'true' })
    expect(w.findAll('path').map((p) => p.attributes('d'))).toEqual(['M2.5 5.5 h5 l1.5 1.8 h8.5 v8.2 h-15 z'])
  })
})
