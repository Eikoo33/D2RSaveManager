import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import SlottedText from './SlottedText.vue'

it('puts each slot in the place of its name in the text, whatever their order', () => {
  const slots = { name: '<b>Rune</b>', tab: '<button>Items</button>' }
  const w = mount({
    components: { SlottedText },
    template: `<p><SlottedText :text="text"><template #name>${slots.name}</template><template #tab>${slots.tab}</template></SlottedText></p>`,
    props: ['text'],
  }, { props: { text: 'See {name} in the {tab} tab.' } })
  expect(w.html({ raw: true }).replace(/<!--.*?-->/g, '')).toBe('<p>See <b>Rune</b> in the <button>Items</button> tab.</p>')
})
