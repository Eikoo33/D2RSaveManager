/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { CLASS_IMAGE, classColor } from '../../../classIcons'
import OwnerPortrait from './OwnerPortrait.vue'

const portrait = (props: { stash?: boolean; classId?: number | null; className?: string | null }) =>
  mount(OwnerPortrait, { props: { classId: null, className: null, ...props } })

describe('portrait of the owner of an item', () => {
  it('shows the image of the class, in its colour, decorative and never dragged by itself', () => {
    const img = portrait({ classId: 4, className: 'Barbare' }).get('img.owner-portrait')
    expect(img.attributes()).toMatchObject({ src: CLASS_IMAGE[4], alt: '', draggable: 'false' })
    expect(img.attributes('style')).toContain(classColor(4))
  })

  it('shows the first two letters of a class without an image, hidden from a screen reader', () => {
    const box = portrait({ classId: 99, className: 'Unknown' }).get('.owner-portrait')
    expect(box.element.tagName).toBe('SPAN')
    expect(box.text()).toBe('Un')
    expect(box.attributes('aria-hidden')).toBe('true')
    expect(box.attributes('style')).toContain('var(--gold)')
  })

  it('draws a chest for a shared stash, in the same frame', () => {
    const chest = portrait({ stash: true }).get('svg.owner-portrait.chest')
    expect(chest.attributes('aria-hidden')).toBe('true')
    expect(chest.find('path').exists()).toBe(true)
  })

  it('keeps its frame, empty, while the class is not known: the texts beside it do not move', () => {
    const w = portrait({})
    const box = w.get('.owner-portrait')
    expect(box.text()).toBe('')
    expect(box.attributes('aria-hidden')).toBe('true')
    expect(w.find('img, svg').exists()).toBe(false)
  })
})
