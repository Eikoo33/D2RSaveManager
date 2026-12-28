import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import { api, type ItemPage, type Status } from '../../api'
import { NO_FILTER } from '../../itemFilters'
import { store } from '../../store'
import ItemFilters from './ItemFilters.vue'
import source from './ItemFilters.vue?raw'

const FACETS = {
  qualities: [
    { key: 'unique', label: 'Unique', count: 3 },
    { key: 'runeword', label: 'Runeword', count: 2 },
  ],
  categories: [
    { key: 'char', label: 'Charms', count: 5 },
    { key: 'weap', label: 'Weapons', count: 4 },
  ],
  owners: [{ key: 'c1', label: 'Lydia', count: 7 }],
  codes: [{ key: 'cm3,cm4', label: 'Grand Charm', count: 3 }],
} as ItemPage

const NO_VALUE = { qualities: [], categories: [], owners: [], codes: [] } as unknown as ItemPage

let items: MockInstance<typeof api.items>

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  items = vi.spyOn(api, 'items').mockResolvedValue(NO_VALUE)
})

const show = (filters: Partial<typeof NO_FILTER> = {}, facets: ItemPage | null = FACETS) =>
  mount(ItemFilters, { props: { filters: { ...NO_FILTER, ...filters }, facets }, attachTo: document.body })
type W = ReturnType<typeof show>
const chip = (w: W, label: string) => w.findAll('.chip').find((c) => c.text().startsWith(label))!
/** body of a rule of the style of the component */
const rule = (selector: string) => source.split(`\n${selector} {`)[1]?.split('}')[0]

describe('search window', { tags: ['component'] }, () => {
  it('puts the cursor in the search field when it opens', () => {
    const w = show()
    expect(document.activeElement).toBe(w.get('input[type=search]').element)
    w.unmount()
  })

  it('shows the filters it receives', () => {
    const w = show({
      q: 'shako',
      category: 'char',
      code: 'cm3,cm4',
      quality: 'unique',
      scope: 'archived',
      owner: 'c1',
      ethereal: true,
      minSockets: 4,
    })
    expect((w.get('input[type=search]').element as HTMLInputElement).value).toBe('shako')
    expect(w.findAll('.chip.on').map((c) => c.text())).toEqual(['Unique 3', 'Charms 5', 'Grand Charm 3'])
    expect(w.get('.view-selector [aria-pressed=true]').text()).toBe('Archived')
    expect(w.findAll('input[type=checkbox]').map((c) => (c.element as HTMLInputElement).checked)).toEqual([true, false])
    expect(w.findAll('select').map((s) => (s.element as HTMLSelectElement).value)).toEqual(['4', 'c1'])
    w.unmount()
  })

  it('leaves out the qualities, the types and the owners until the first results', () => {
    const w = show({}, null)
    expect(w.findAll('.block-title').map((b) => b.text())).toEqual(['Saves', 'Options'])
    expect(w.findAll('select.owner option').map((o) => o.text())).toEqual(['All'])
    w.unmount()
  })

  it.each<[string, (w: W) => Promise<unknown>, Partial<typeof NO_FILTER>]>([
    ['the text', (w) => w.get('input[type=search]').setValue('ber'), { q: 'ber' }],
    ['an example', (w) => w.findAll('.examples button')[1].trigger('click'), { q: 'ber|jah' }],
    ['the scope', (w) => w.findAll('.view-selector button')[1].trigger('click'), { scope: 'active' }],
    ['a quality', (w) => chip(w, 'Runeword').trigger('click'), { quality: 'runeword' }],
    ['the chosen quality again', (w) => chip(w, 'Unique').trigger('click'), { quality: '' }],
    ['a type', (w) => chip(w, 'Weapons').trigger('click'), { category: 'weap' }],
    ['a size of charm', (w) => chip(w, 'Grand Charm').trigger('click'), { code: 'cm3,cm4' }],
    ['the ethereal option', (w) => w.findAll('input[type=checkbox]')[0].setValue(true), { ethereal: true }],
    ['the buffer option', (w) => w.findAll('input[type=checkbox]')[1].setValue(true), { buffered: true }],
    ['the sockets, as a number', (w) => w.findAll('select')[0].setValue('4'), { minSockets: 4 }],
    ['the owner', (w) => w.get('select.owner').setValue('c1'), { owner: 'c1' }],
  ])('sends only the filter that changes: %s', async (_name, act, change) => {
    const w = show({ category: 'char', quality: 'unique' })
    await act(w)
    expect(w.emitted('change')).toEqual([[change]])
    w.unmount()
  })

  it('has no button to reset the filters: the one of the results bar is the only one', () => {
    const w = show({ q: 'ber', quality: 'unique' })
    expect(w.findAll('button').map((b) => b.text())).not.toContain('Reset filters')
    w.unmount()
  })
})

describe('layout of the window', () => {
  it('scrolls the filters alone, between the search field and the export', { tags: ['integration'] }, () => {
    const w = show()
    expect([...w.get('.filters-window').element.children].map((e) => e.className)).toEqual([
      'window-title',
      'search-field',
      'filters scroll',
      'export-foot',
    ])
    expect(rule('.filters')).toContain('flex: 1;')
    expect(rule('.filters')).toContain('min-height: 0;')
    for (const fixed of ['.search-field', '.export-foot']) expect(rule(fixed)).toContain('flex: none;')
    w.unmount()
  })

  it.each([
    ['en', 'Full export', 'Export the whole inventory, whatever the search'],
    ['fr', 'Export complet', "Exporter tout l'inventaire, quelle que soit la recherche"],
  ] as const)('explains the export under its button (%s)', { tags: ['component'] }, (language, label, hint) => {
    store.status = { ...store.status!, language }
    const w = show()
    expect(w.get('.export-foot button.export').text()).toBe(label)
    expect(w.get('.export-foot > p').text()).toBe(hint)
    w.unmount()
  })
})

describe('values without item', { tags: ['component'] }, () => {
  /** every value of the saves; the base types are only served inside a category */
  const REFERENCE = {
    ...NO_VALUE,
    qualities: [
      { key: 'unique', label: 'Unique', count: 30 },
      { key: 'set', label: 'Set', count: 20 },
      { key: 'runeword', label: 'Runeword', count: 10 },
    ],
    categories: [
      { key: 'rune', label: 'Runes', count: 9 },
      { key: 'char', label: 'Charms', count: 8 },
      { key: 'weap', label: 'Weapons', count: 7 },
    ],
    owners: [{ key: 'c2', label: 'Azula', count: 60 }],
  } as ItemPage
  const CHARMS = [
    { key: 'cm1', label: 'Small Charm', count: 4 },
    { key: 'cm3,cs2', label: 'Grand Charm', count: 4 },
  ]
  const answer = async ({ category }: Parameters<typeof api.items>[0]) =>
    category === 'char' ? { ...REFERENCE, codes: CHARMS } : REFERENCE

  beforeEach(() => {
    items.mockImplementation(answer)
  })

  async function shown(filters: Partial<typeof NO_FILTER> = {}, facets: Partial<ItemPage> = {}) {
    const w = show(filters, { ...FACETS, ...facets })
    await flushPromises()
    return w
  }
  const values = (w: W) => w.findAll('.chip').map((c) => c.text())
  const isDisabled = (w: W, label: string) => (chip(w, label).element as HTMLButtonElement).disabled

  it('keeps the values that the search no longer finds, at 0, in the order of the whole list', async () => {
    const w = await shown()
    expect(values(w)).toEqual(['Unique 3', 'Set 0', 'Runeword 2', 'Runes 0', 'Charms 5', 'Weapons 4'])
    w.unmount()
  })

  it('disables a value at 0, dimmed, and leaves the others clickable', async () => {
    const w = await shown()
    expect(w.findAll('.chip.zero').map((c) => c.text())).toEqual(['Set 0', 'Runes 0'])
    expect(w.findAll('.chip:disabled').map((c) => c.text())).toEqual(['Set 0', 'Runes 0'])
    expect(chip(w, 'Set').classes()).toEqual(['chip', 'zero'])
    await chip(w, 'Set').trigger('click')
    expect(w.emitted('change')).toBeUndefined()
    w.unmount()
  })

  it.each([
    ['quality', 'Set', { quality: 'set' }, { quality: '' }],
    ['type', 'Runes', { category: 'rune' }, { category: '' }],
    ['size of charm', 'Small Charm', { category: 'char', code: 'cm1' }, { code: '' }],
  ])('leaves the chosen %s clickable at 0, to remove it', async (_name, label, filters, change) => {
    const w = await shown(filters)
    expect(chip(w, label).text()).toBe(`${label} 0`)
    expect(chip(w, label).classes()).toContain('on')
    await chip(w, label).trigger('click')
    expect(w.emitted('change')).toEqual([[change]])
    w.unmount()
  })

  it('keeps the sizes of the charms, even when the search finds no charm', async () => {
    const w = await shown({ category: 'char' }, { categories: [], codes: [] })
    expect(w.findAll('.sub-types .chip').map((c) => c.text())).toEqual(['Small Charm 0', 'Grand Charm 0'])
    expect(isDisabled(w, 'Small Charm')).toBe(true)
    w.unmount()
  })

  it('waits for the sizes of the charms when the last answer was read outside the category', async () => {
    const w = await shown({ category: 'char' }, { codes: [] })
    expect(w.find('.sub-types').exists()).toBe(false)
    w.unmount()
  })

  // the key of a size joins the bases found: without the Sunder charms, "cm3,cs2" becomes "cm3"
  it('recognises a size of charm of which the search finds only some bases', async () => {
    const w = await shown(
      { category: 'char', code: 'cm3,cs2' },
      { codes: [{ key: 'cm3', label: 'Grand Charm', count: 2 }] },
    )
    expect(w.findAll('.sub-types .chip').map((c) => c.text())).toEqual(['Small Charm 0', 'Grand Charm 2'])
    expect(chip(w, 'Grand Charm').classes()).toContain('on')
    await w.setProps({ filters: { ...NO_FILTER, category: 'char' } })
    await chip(w, 'Grand Charm').trigger('click')
    expect(w.emitted('change')).toEqual([[{ code: 'cm3,cs2' }]])
    w.unmount()
  })

  it('offers only the owners of the results', async () => {
    const w = await shown()
    expect(w.findAll('select.owner option').map((o) => o.text())).toEqual(['All', 'Lydia (7)'])
    w.unmount()
  })

  it('shows a value that the whole list does not know yet, after the others', async () => {
    const w = await shown({}, { qualities: [{ key: 'magic', label: 'Magic', count: 1 }] })
    expect(values(w).slice(0, 4)).toEqual(['Unique 0', 'Set 0', 'Runeword 0', 'Magic 1'])
    w.unmount()
  })

  it('reads the whole list once, without filter nor text, whatever the search', async () => {
    const w = await shown({ q: 'shako', quality: 'unique' })
    const all = { ...NO_FILTER, page: 0, size: 1 }
    expect(items.mock.calls).toEqual([[all], [{ ...all, category: 'char' }]])
    await w.setProps({ filters: { ...NO_FILTER, q: 'ber' }, facets: NO_VALUE })
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(2)
    w.unmount()
  })

  it.each([
    ['after a scan', () => void store.revision++],
    ['when the item language changes', () => void (store.status = { ...store.status!, itemLanguage: 'fr' })],
  ])('reads the whole list again %s', async (_name, act) => {
    const w = await shown()
    items.mockResolvedValue({ ...REFERENCE, qualities: [{ key: 'rare', label: 'Rare', count: 1 }] })
    act()
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(4)
    expect(values(w).slice(0, 3)).toEqual(['Rare 0', 'Unique 3', 'Runeword 2'])
    w.unmount()
  })

  it('ignores the answer of an older reading that arrives last', async () => {
    let late!: (page: ItemPage) => void
    items.mockReturnValueOnce(new Promise((resolve) => (late = resolve)))
    const w = await shown()
    store.revision++
    await flushPromises()
    late({ ...REFERENCE, qualities: [] })
    await flushPromises()
    expect(values(w).slice(0, 3)).toEqual(['Unique 3', 'Set 0', 'Runeword 2'])
    w.unmount()
  })

  it('keeps the list it has when a reading fails, without a message', async () => {
    const w = await shown()
    items.mockRejectedValue(new Error('offline'))
    store.revision++
    await flushPromises()
    expect(values(w).slice(0, 3)).toEqual(['Unique 3', 'Set 0', 'Runeword 2'])
    expect(store.toasts).toEqual([])
    w.unmount()
  })
})

describe('name of the block All / Active / Archived', { tags: ['component'] }, () => {
  it.each([
    ['en', 'Saves'],
    ['fr', 'Sauvegardes'],
  ] as const)('is the one of the saves (%s)', (language, name) => {
    store.status = { ...store.status!, language }
    const w = show()
    expect(w.get('.block-title').text()).toBe(name)
    expect(w.get('.filters [role="group"]').attributes('aria-label')).toBe(name)
    w.unmount()
  })
})

describe('help of the search', () => {
  it.each([
    ['en', ['Words = AND ·', '| = OR ·', '-word excludes ·', '"…" exact phrase.', 'Accents ignored.']],
    ['fr', ['Mots = ET ·', '| = OU ·', '-mot exclut ·', '"…" expression exacte.', 'Accents ignorés.']],
  ] as const)('gives one rule per unbroken piece of text (%s)', { tags: ['component'] }, (language, rules) => {
    store.status = { ...store.status!, language }
    const w = show()
    expect(w.findAll('.help > span').map((r) => r.text())).toEqual(rules)
    expect(w.get('.help').text()).toBe(rules.join(' '))
    expect(w.findAll('.help kbd')).toHaveLength(3)
    w.unmount()
  })

  it('draws the help like the mockup: readable text, signs framed in the font of the text', {
    tags: ['integration'],
  }, () => {
    expect(rule('.help')).toContain('font-size: 12.5px;')
    expect(rule('.help')).toContain('color: var(--muted);')
    // the text comes from v-html: only :deep reaches it
    expect(rule('.help :deep(span)')).toContain('white-space: nowrap;')
    expect(rule('.help :deep(kbd)')).toContain('font: 12px/1 var(--body);')
  })
})

describe('look of the filters', () => {
  it.each([
    ['en', 'Clear the search'],
    ['fr', 'Vider la recherche'],
  ] as const)('empties the search field with its cross and keeps the cursor in it (%s)', {
    tags: ['component'],
  }, async (language, name) => {
    store.status = { ...store.status!, language }
    const w = show({ q: 'shako', quality: 'unique' })
    const cross = w.get('.search-field button.ghost')
    expect(cross.text()).toBe('✕')
    expect([cross.attributes('title'), cross.attributes('aria-label')]).toEqual([name, name])
    ;(cross.element as HTMLElement).focus()
    await cross.trigger('click')
    expect(w.emitted('change')).toEqual([[{ q: '' }]])
    expect(document.activeElement).toBe(w.get('input[type=search]').element)
    w.unmount()
  })

  it('shows no cross in an empty search field, and never the one of the browser', { tags: ['integration'] }, () => {
    const w = show()
    expect(w.find('.search-field button').exists()).toBe(false)
    expect(rule('.search-field input::-webkit-search-cancel-button')).toContain('display: none;')
    w.unmount()
  })

  it('outlines a chosen value with gold, without a fill', { tags: ['integration'] }, () => {
    const chosen = rule('.chip.on')
    expect(chosen).toContain('border-color: var(--gold);')
    expect(chosen).toContain('box-shadow: inset 0 0 0 1px var(--gold);')
    expect(chosen).not.toContain('background')
  })

  it('puts the sockets and the owner side by side, each under its label', { tags: ['integration'] }, () => {
    const w = show()
    expect(w.findAll('.pair > label').map((l) => l.element.firstChild!.textContent!.trim())).toEqual([
      'Min. sockets',
      'Owner',
    ])
    expect(w.findAll('.pair > label > select')).toHaveLength(2)
    expect(rule('.pair')).toContain('grid-template-columns: 84px minmax(0, 1fr);')
    expect(rule('.pair .opt')).toContain('display: grid;')
    w.unmount()
  })
})
