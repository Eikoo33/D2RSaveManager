import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import RefusedDrop from './RefusedDrop.vue'
import source from './RefusedDrop.vue?raw'

const REASON = { text: 'Shako: No room for this item', warnings: [] }
const WARNINGS = { text: 'Shako not moved:', warnings: ['Requires level 60 (is 42)', 'Requires 50 strength (has 30)'] }

/** body of a rule of the style of the component; its selector is at the start of a line */
const rule = (selector: string) => source.split(`\n${selector} {`)[1].split('}')[0]

describe('message of a refused drop', { tags: ['component'] }, () => {
  it.each([
    ['a reason', REASON, 'Shako: No room for this item'],
    ['a list of warnings', WARNINGS, 'Shako not moved:Requires level 60 (is 42)Requires 50 strength (has 30)'],
  ])('puts the cross beside the whole text of %s', (_, refusal, text) => {
    const frame = mount(RefusedDrop, { props: { refusal } }).get('.drop-result').element
    expect([...frame.children].map((child) => child.className)).toEqual(['message', 'ghost small close'])
    expect(frame.children[0].textContent).toBe(text)
  })

  it('writes the cross in the red of the error texts, inside the button whose own colour is the one of a ghost', () => {
    const button = mount(RefusedDrop, { props: { refusal: WARNINGS } }).get('button')
    expect(button.get('span.error-text').text()).toBe('✕')
  })

  it('closes by its cross, which is named', async () => {
    const w = mount(RefusedDrop, { props: { refusal: REASON } })
    const button = w.get('button')
    expect(button.attributes('title')).toBe('Close the message')
    expect(button.attributes('aria-label')).toBe('Close the message')
    await button.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })
})

describe('style of the message of a refused drop', { tags: ['integration'] }, () => {
  it('keeps the cross in the flow, level with the first line of the text', () => {
    expect(rule('.drop-result')).toContain('display: flex;')
    expect(rule('.drop-result')).toContain('align-items: flex-start;')
    expect(rule('.close')).toContain('flex: none;')
    expect(rule('.close')).toContain('margin: -3px 0;')
    expect(source).not.toContain('position:')
  })

  it('wraps a long word of the text before the cross', () => {
    expect(rule('.message')).toContain('flex: 1;')
    expect(rule('.message')).toContain('min-width: 0;')
    expect(rule('.message')).toContain('overflow-wrap: anywhere;')
  })
})
