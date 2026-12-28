/** @module-tag component */
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import { h } from 'vue'
import SlottedText from './SlottedText.vue'

it('puts each slot in the place of its name in the text, whatever their order', () => {
  const slots = { tab: () => h('button', 'Items'), name: () => h('b', 'Rune') }
  const w = mount(() => h('p', h(SlottedText, { text: 'See {name} in the {tab} tab.' }, slots)))
  expect(w.element.innerHTML.replace(/<!--.*?-->/g, '')).toBe('See <b>Rune</b> in the <button>Items</button> tab.')
})
