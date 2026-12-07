import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type ItemRecord, type Status } from '../api'
import { store } from '../store'
import CharacterDetail from './CharacterDetail.vue'

const CHARACTER = {
  id: '/Azula',
  name: 'Azula',
  folder: '',
  archived: false,
  classId: 1,
  className: 'Sorceress',
  level: 80,
  hardcore: false,
  dead: false,
  ladder: false,
  expansion: true,
  gameVersion: 2,
  gameVersionLabel: 'LoD',
  saveVersion: 99,
  lastModified: 0,
  gold: 1234,
  stashGold: 49756,
  itemCount: 0,
  files: [],
  error: null,
  hasMercenary: false,
} as CharacterInfo

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
  vi.spyOn(api, 'character').mockResolvedValue({ items: [], hiddenCells: [] } as never)
})

async function detail() {
  const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] } })
  await flushPromises()
  return w
}

const badges = (w: Awaited<ReturnType<typeof detail>>) => w.findAll('header .badges .badge').map((b) => b.text())

describe("pastilles d'or de la fiche personnage", () => {
  it("montre à part l'or sur le personnage et celui du coffre personnel", async () => {
    const w = await detail()
    expect(badges(w)).toContain('Gold on character: 1,234')
    expect(badges(w)).toContain('Gold in personal stash: 49,756')
  })

  it('en français', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await detail()
    const text = badges(w).map((s) => s.replace(/\s/g, ' '))
    expect(text).toContain('Or sur le personnage : 1 234')
    expect(text).toContain('Or dans le coffre personnel : 49 756')
  })
})

describe("ligne des pastilles d'or", () => {
  it("place l'or sous les pastilles d'état d'une mule archivée, dans une ligne à part", async () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const character = { ...CHARACTER, name: 'MuleA', archived: true, folder: 'old' }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    expect(rows[0].classes()).not.toContain('gold')
    expect(rows[0].text()).toContain('Mule')
    expect(rows[0].text()).toContain('old')
    expect(rows[0].text()).not.toContain('Gold')
    expect(rows[1].classes()).toContain('gold')
    expect(rows[1].findAll('.badge').map((b) => b.text())).toEqual([
      'Gold on character: 1,234',
      'Gold in personal stash: 49,756',
    ])
  })

  it("sans pastille d'état, ne rend que la ligne de l'or", async () => {
    const w = await detail()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(1)
    expect(rows[0].classes()).toContain('gold')
  })
})

/** objet minimal : les composants d'affichage sont remplacés par des bouchons */
const record = (id: string, location: string) =>
  ({ id, location, locationLabel: location, item: { name: id, baseName: id, properties: [] } }) as unknown as ItemRecord

describe('navigation au clavier dans la liste des objets', () => {
  const STUBS = ['ItemTypeIcon', 'ItemBadges', 'ItemTooltip', 'ItemSize', 'SetPanel', 'UniquePanel', 'CharacterLayout']
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    // ceinture repliée par défaut : ses objets ne font pas partie de la navigation
    vi.spyOn(api, 'character').mockResolvedValue({
      items: [
        record('casque', 'equipped'),
        record('potion', 'belt'),
        record('épée', 'inventory'),
        record('anneau', 'inventory'),
      ],
      hiddenCells: [],
    } as never)
  })

  async function sheet() {
    const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    return w
  }
  const press = async (w: Awaited<ReturnType<typeof sheet>>, key: string, target = w.find('.list')) => {
    await target.trigger('keydown', { key })
    await flushPromises()
  }
  const selectedName = (w: Awaited<ReturnType<typeof sheet>>) => w.find('.item.sel .item-text > span').text()

  it('↓ sélectionne le premier objet, puis le suivant en sautant le groupe replié', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('casque')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'casque' })
    await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('épée')
  })

  it('↑ revient en arrière, borné au premier objet', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown')
    await press(w, 'ArrowDown')
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
  })

  it('↓ est borné au dernier objet', async () => {
    const w = await sheet()
    for (let i = 0; i < 5; i++) await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('anneau')
  })

  it('↑ sans sélection prend le premier objet', async () => {
    const w = await sheet()
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
  })

  it("empêche le défilement natif et ramène la ligne sélectionnée à l'écran", async () => {
    const w = await sheet()
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
    w.find('.list').element.dispatchEvent(ev)
    await flushPromises()
    expect(ev.defaultPrevented).toBe(true)
    expect(scrolled).toEqual([w.find('.item.sel').element])
  })

  it('écoute les flèches sur toute la fiche (depuis le filtre aussi)', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown', w.find('input.filter'))
    expect(selectedName(w)).toBe('casque')
  })

  it('laisse les flèches à la liste « Déplacer vers… »', async () => {
    const w = await sheet()
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
    w.find('select').element.dispatchEvent(ev)
    await flushPromises()
    expect(ev.defaultPrevented).toBe(false)
    expect(w.find('.item.sel').exists()).toBe(false)
  })

  it('ignore les autres touches et une liste vide', async () => {
    const w = await sheet()
    await press(w, 'Enter')
    expect(w.find('.item.sel').exists()).toBe(false)
    vi.spyOn(api, 'character').mockResolvedValue({ items: [], hiddenCells: [] } as never)
    const empty = await sheet()
    await press(empty, 'ArrowDown')
    expect(empty.find('.item.sel').exists()).toBe(false)
    expect(scrolled).toEqual([])
  })
})
