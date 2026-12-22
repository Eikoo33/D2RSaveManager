import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type FavouriteItem,
  type ItemRecord,
  type StashDetail as StashContent,
  type StashInfo,
  type Status,
} from '../api'
import { favourites } from '../favourites'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import { clearPicks, isPicked, togglePick } from '../selection'
import FolderBadge from './FolderBadge.vue'
import StashDetail from './StashDetail.vue'

const STASH: StashInfo = {
  id: '/SharedStashSoftCoreV2.d2i',
  name: 'Softcore',
  file: 'SharedStashSoftCoreV2.d2i',
  gameKind: 'expansion',
  hardcore: false,
  lastModified: 0,
  tabCount: 3,
  itemCount: 0,
  error: null,
  normalTabs: 3,
  materialsTab: false,
  gold: 2500000,
  runes: 0,
  gems: 0,
  materials: 0,
  uniques: 0,
  sets: 0,
  runewords: 0,
}

/** détail du coffre renvoyé par l'API : ses objets listés, sans objet caché */
const stashOf = (items: ItemRecord[]): StashContent => ({ items, hiddenCells: [], hiddenItems: [] })

/** vue du tampon renvoyée par l'API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })
/** objet du tampon qui a cet id */
const buffered = (itemId: string, name: string) => ({ reference: `ref|${itemId}`, name, itemId }) as BufferedItem

// les vues qui suivent les favoris se ferment après chaque test : la suivante les relit à son ouverture
enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
  store.toasts.splice(0)
  moveBuffer.entries = []
  vi.spyOn(api, 'stash').mockResolvedValue(stashOf([]))
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

async function detail() {
  const w = mount(StashDetail, { props: { stash: STASH } })
  await flushPromises()
  return w
}

const badges = (w: Awaited<ReturnType<typeof detail>>) =>
  w.findAll('header .badges .badge').map((b) => b.text().replace(/\s/g, ' '))

/** gold line of the header, its number with plain spaces */
const goldLine = (w: Awaited<ReturnType<typeof detail>>) =>
  w.get('header .badges .gold-line').text().replace(/\s/g, ' ')

describe('gold of the shared stash', () => {
  it('shows the total gold of the stash', async () => {
    expect(goldLine(await detail())).toBe('Stash: 2,500,000')
  })

  it('in French', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    expect(goldLine(await detail())).toBe('Coffre : 2 500 000')
  })
})

const STUBS = [
  'ItemTypeIcon',
  'ItemBadges',
  'ItemTooltip',
  'ItemSize',
  'SetPanel',
  'UniquePanel',
  'RunewordPanel',
  'ItemGrid',
]

const LABELS: Record<string, string> = {
  'stash-tab-1': 'Tab 1',
  'stash-runes': 'Runes',
  'stash-gems': 'Gems',
  'stash-materials': 'Materials',
}

/** objet du coffre : un nom, un code, une quantité (pile) */
const rec = (id: string, location: string, item: Partial<ItemRecord['item']> = {}) =>
  ({
    id,
    location,
    locationLabel: LABELS[location],
    item: {
      name: id,
      baseName: id,
      code: 'xxx',
      properties: [],
      quality: 'normal',
      runeword: false,
      categoryLabel: 'Misc',
      quantity: null,
      ...item,
    },
  }) as unknown as ItemRecord

const ITEMS = [
  rec('Shako', 'stash-tab-1', { quality: 'unique', categoryLabel: 'Helm' }),
  rec('Épée', 'stash-tab-1', { baseName: 'Long Sword', properties: ['+50% Enhanced Damage'] }),
  rec('Clé', 'stash-tab-1', { quantity: 5 }),
  rec('Lem Rune', 'stash-runes', { code: 'r10', quantity: 2 }),
  rec('El Rune', 'stash-runes', { code: 'r01', quantity: 3 }),
  rec('Perfect Amethyst', 'stash-gems', { code: 'gpv', quantity: 1 }),
  rec('Perfect Skull', 'stash-gems', { code: 'skz', quantity: 2 }),
  rec('Chipped Topaz', 'stash-gems', { code: 'gcy', quantity: 1 }),
  rec('Flawless Amethyst', 'stash-gems', { code: 'gzv', quantity: 4 }),
  rec('Zeta', 'stash-materials', { code: 'zzz', quantity: 1 }),
  rec('Key of Hate', 'stash-materials', { code: 'pk2', quantity: 1 }),
  rec('Alpha', 'stash-materials', { code: 'zza', quantity: 1 }),
  rec("Mephisto's Brain", 'stash-materials', { code: 'mbr', quantity: 1 }),
  rec('Key of Terror', 'stash-materials', { code: 'pk1', quantity: 3 }),
]

const MODERN: StashInfo = { ...STASH, normalTabs: 2, materialsTab: true, tabCount: 5, itemCount: 14 }

describe('fiche du coffre partagé', () => {
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    store.toasts.splice(0)
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    vi.spyOn(api, 'stash').mockResolvedValue(stashOf(ITEMS))
  })

  async function sheet(stash: StashInfo = MODERN, attachTo?: HTMLElement) {
    const w = mount(StashDetail, { props: { stash }, global: { stubs: STUBS }, attachTo })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof sheet>>
  /** texte affiché, espaces regroupés, sans chevron */
  const text = (s: string) => s.replace(/^▾\s*/, '').replace(/\s+/g, ' ').trim()
  const chips = (w: W) => w.findAll('.chips .chip').map((c) => text(c.text()))
  const chip = (w: W, label: string) => w.findAll('.chips .chip').find((c) => text(c.text()).startsWith(label + ' '))!
  const groupTitles = (w: W) => w.findAll('.list .group-title').map((g) => text(g.text()))
  const listed = (w: W) => w.findAll('.list .item .item-text > span:first-child').map((s) => text(s.text()))
  const layoutTitles = (w: W) => w.findAll('.layout-tab-title').map((b) => text(b.text()))
  const tooltip = (w: W) => w.findComponent({ name: 'ItemTooltip' })

  it("défile en entier quand elle dépasse la hauteur de la fenêtre, la liste gardant son propre défilement", async () => {
    const w = await sheet()
    expect(w.get('section.detail').classes()).toContain('scroll')
    expect(w.get('.body > .list').classes()).toContain('scroll')
    // la fiche de l'objet colle en haut de la fiche défilée, dans sa colonne
    expect(w.find('.body > .preview-column > .preview').exists()).toBe(true)
  })

  describe('en-tête', () => {
    it.each([
      ['en', 1, '1 tab · 1 item'],
      ['fr', 1, '1 onglet · 1 objet'],
      ['fr', 0, '0 onglet · 0 objet'],
    ] as const)('accorde le résumé en %s pour %i', async (language, n, said) => {
      store.status = { ...store.status!, language }
      const w = await sheet({ ...MODERN, tabCount: n, itemCount: n })
      expect(w.get('header .sub').text().replace(/\s+/g, ' ')).toBe(said)
    })

    it('shows the name, the summary, the file and the modification date', async () => {
      const w = await sheet()
      expect(w.get('header h2').text()).toBe('Softcore')
      expect(w.get('header .sub').text()).toBe('5 tabs · 14 items')
      expect(badges(w)).toEqual(['SharedStashSoftCoreV2.d2i'])
      expect(text(w.get('.files').text())).toBe('Modified')
      expect(w.find('.partial').exists()).toBe(false)
    })

    it('signale une lecture partielle', async () => {
      const w = await sheet({ ...MODERN, error: 'fin de fichier' })
      expect(w.findComponent(FolderBadge).exists()).toBe(false)
      expect(w.get('p.partial.error-text').text()).toBe('⚠ Partial read: fin de fichier')
    })

    it('se ferme par le bouton ✕', async () => {
      const w = await sheet()
      const close = w.get('header button.close')
      expect(close.attributes('title')).toBe('Close')
      await close.trigger('click')
      expect(w.emitted('close')).toHaveLength(1)
    })
  })

  describe('chargement', () => {
    it('lit les objets du coffre', async () => {
      await sheet()
      expect(api.stash).toHaveBeenCalledWith('/SharedStashSoftCoreV2.d2i')
    })

    it('affiche « Loading… » pendant la première lecture', async () => {
      vi.spyOn(api, 'stash').mockReturnValue(new Promise(() => {}))
      const w = await sheet()
      expect(w.get('.list .empty').text()).toBe('Loading…')
    })

    it('affiche « No items » pour un coffre vide', async () => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([]))
      const w = await sheet()
      expect(w.get('.list .empty').text()).toBe('No items')
    })

    it("affiche l'erreur de lecture", async () => {
      vi.spyOn(api, 'stash').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      await sheet()
      expect(store.toasts.map((t) => t.text)).toEqual(['introuvable'])
    })

    it("garde la liste pendant une relecture, et l'objet sélectionné s'il est toujours là", async () => {
      const w = await sheet()
      await w.findAll('.list .item')[1].trigger('click')
      let resolve!: (v: StashContent) => void
      vi.spyOn(api, 'stash').mockReturnValue(new Promise((r) => (resolve = r)))
      await w.setProps({ stash: { ...MODERN } })
      expect(w.find('.list .empty').exists()).toBe(false)
      resolve(stashOf([...ITEMS]))
      await flushPromises()
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Épée' })
      expect(w.findComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe('Épée')
      // l'encadré des listes de favoris vient après la ligne de la taille
      const size = w.getComponent({ name: 'ItemSize' }).element
      const lists = w.getComponent({ name: 'ItemFavouriteLists' }).element
      expect(size.compareDocumentPosition(lists) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    })

    it("désélectionne l'objet qui n'est plus dans le coffre", async () => {
      const w = await sheet()
      await w.findAll('.list .item')[1].trigger('click')
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf(ITEMS.filter((r) => r.id !== 'Épée')))
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(tooltip(w).exists()).toBe(false)
    })

    it('revient à tous les onglets, sans sélection, en changeant de coffre', async () => {
      const w = await sheet()
      await chip(w, 'Tab 1').trigger('click')
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ stash: { ...MODERN, id: '/Autre.d2i' } })
      await flushPromises()
      expect(chip(w, 'All tabs').classes()).toContain('on')
      expect(tooltip(w).exists()).toBe(false)
    })
  })

  describe('onglets', () => {
    it('liste tous les onglets dans l’ordre du jeu, vides compris, avec leur nombre d’objets', async () => {
      const w = await sheet()
      expect(chips(w)).toEqual(['All tabs 14', 'Tab 1 3', 'Tab 2 0', 'Runes 2', 'Gems 4', 'Materials 5'])
      expect(chip(w, 'All tabs').classes()).toContain('on')
      expect(chip(w, 'Tab 2').classes()).toContain('empty')
      expect(chip(w, 'Tab 1').classes()).not.toContain('empty')
    })

    it("n'a pas d'onglets Runes / Gems / Materials dans un ancien coffre", async () => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf(ITEMS.slice(0, 3)))
      const w = await sheet({ ...STASH, normalTabs: 1 })
      expect(chips(w)).toEqual(['All tabs 3', 'Tab 1 3'])
    })

    /** objet d'un emplacement que la fiche ne connaît pas d'avance, avec son libellé servi par l'API */
    const elsewhere = (id: string, location: string, locationLabel: string) => ({ ...rec(id, location), locationLabel })

    it("garde dans un onglet à lui, après les onglets connus, l'objet d'un emplacement inconnu", async () => {
      // sans chiffre (rangé en tête si l'ordre en déduisait 0) et avec un chiffre (rangé avant Runes s'il comptait)
      const odd = elsewhere('Mystère', 'stash-odd', 'Odd')
      const other = elsewhere('Énigme', 'stash-x7', 'Other 7')
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([odd, ...ITEMS, other]))
      const w = await sheet()
      expect(chips(w)).toEqual([
        'All tabs 16',
        'Tab 1 3',
        'Tab 2 0',
        'Runes 2',
        'Gems 4',
        'Materials 5',
        'Odd 1',
        'Other 7 1',
      ])
      expect(groupTitles(w).slice(-2)).toEqual(['Odd (1)', 'Other 7 (1)'])
      expect(listed(w).slice(-2)).toEqual(['Mystère', 'Énigme'])
      // pas de grille d'aperçu pour un emplacement inconnu : seulement la liste
      expect(layoutTitles(w)).toEqual(['Tab 1 (3)', 'Tab 2 (0)'])
    })

    it("montre seul l'onglet inconnu choisi : sa liste, sans grille, et la fiche de son objet", async () => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([...ITEMS, elsewhere('Mystère', 'stash-odd', 'Odd')]))
      const w = await sheet()
      await chip(w, 'Odd').trigger('click')
      expect(groupTitles(w)).toEqual(['Odd (1)'])
      expect(w.find('.layout').exists()).toBe(false)
      expect(w.get('.body').classes()).not.toContain('full')
      await w.get('.list .item').trigger('click')
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Mystère' })
    })

    it('range un onglet normal au-delà de ceux annoncés à sa place numérique, avec sa grille', async () => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([...ITEMS, elsewhere('Bâton', 'stash-tab-9', 'Tab 9')]))
      const w = await sheet()
      expect(chips(w)).toEqual([
        'All tabs 15',
        'Tab 1 3',
        'Tab 2 0',
        'Tab 9 1',
        'Runes 2',
        'Gems 4',
        'Materials 5',
      ])
      expect(layoutTitles(w)).toEqual(['Tab 1 (3)', 'Tab 2 (0)', 'Tab 9 (1)'])
    })

    it("n'affiche que l'onglet choisi, et désélectionne l'objet en changeant d'onglet", async () => {
      const w = await sheet()
      await w.findAll('.list .item')[0].trigger('click')
      await chip(w, 'Tab 1').trigger('click')
      expect(chip(w, 'Tab 1').classes()).toContain('on')
      expect(groupTitles(w)).toEqual(['Tab 1 (3)'])
      expect(tooltip(w).exists()).toBe(false)
      await w.findAll('.list .item')[0].trigger('click')
      await chip(w, 'Tab 1').trigger('click')
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Shako' })
      await chip(w, 'All tabs').trigger('click')
      expect(groupTitles(w)).toHaveLength(4)
    })
  })

  describe('liste', () => {
    it("décrit chaque objet : nom, quantité d'une pile, base si elle diffère du nom, sinon catégorie", async () => {
      const w = await sheet()
      expect(groupTitles(w)[0]).toBe('Tab 1 (3)')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Clé ×5'])
      expect(w.findAll('.list .item .item-text .small').map((s) => text(s.text()))).toEqual([
        'Helm',
        'Long Sword',
        'Misc',
      ])
      expect(w.get('.list .item .item-text > span').classes()).toContain('q-unique')
    })

    it("n'indique pas la quantité d'une pile d'un seul objet", async () => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([rec('Clé', 'stash-tab-1', { quantity: 1 })]))
      const w = await sheet()
      expect(listed(w)).toEqual(['Clé'])
    })

    it("montre la fiche de l'objet cliqué dans la liste ou la grille", async () => {
      const w = await sheet()
      expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
      await w.findAll('.list .item')[1].trigger('click')
      expect(w.get('.list .item.sel').text()).toContain('Épée')
      for (const name of ['ItemTooltip', 'ItemSize', 'SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('item')).toMatchObject({ name: 'Épée' })
      expect(w.findComponent({ name: 'UniquePanel' }).props('itemId')).toBe('Épée')
      expect(w.findComponent({ name: 'RunewordPanel' }).props('itemId')).toBe('Épée')
      expect(w.find('.preview .empty').exists()).toBe(false)
      w.findComponent({ name: 'ItemGrid' }).vm.$emit('select', ITEMS[0])
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Shako')
      expect(w.findComponent({ name: 'ItemGrid' }).props('selectedId')).toBe('Shako')
    })
  })

  describe('navigation au clavier dans la liste des objets', () => {
    // deux onglets normaux, puis des piles de runes : celles-ci ne se sélectionnent pas, au clic comme au clavier
    const KEY_ITEMS = [
      rec('Shako', 'stash-tab-1'),
      rec('Épée', 'stash-tab-1'),
      { ...rec('Bague', 'stash-tab-2'), locationLabel: 'Tab 2' },
      rec('El Rune', 'stash-runes', { code: 'r01', quantity: 3 }),
    ]
    beforeEach(() => {
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf(KEY_ITEMS))
    })
    const press = async (w: W, key: string, target = w.find('.list')) => {
      await target.trigger('keydown', { key })
      await flushPromises()
    }
    const selectedName = (w: W) => text(w.get('.list .item.sel .item-text > span').text())

    it("↓ prend le premier objet, puis les suivants d'un onglet à l'autre ; fiche et grille suivent", async () => {
      const w = await sheet()
      await press(w, 'ArrowDown')
      expect(selectedName(w)).toBe('Shako')
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Shako' })
      expect(w.findComponent({ name: 'ItemGrid' }).props('selectedId')).toBe('Shako')
      await press(w, 'ArrowDown')
      expect(selectedName(w)).toBe('Épée')
      await press(w, 'ArrowDown')
      expect(selectedName(w)).toBe('Bague')
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Bague' })
    })

    it("↓ s'arrête au dernier objet, sans passer aux piles", async () => {
      const w = await sheet()
      for (let i = 0; i < 6; i++) await press(w, 'ArrowDown')
      expect(selectedName(w)).toBe('Bague')
    })

    it('↑ revient en arrière, borné au premier objet ; sans sélection, il prend le premier', async () => {
      const w = await sheet()
      await press(w, 'ArrowUp')
      expect(selectedName(w)).toBe('Shako')
      await press(w, 'ArrowDown')
      await press(w, 'ArrowDown')
      await press(w, 'ArrowUp')
      expect(selectedName(w)).toBe('Épée')
      await press(w, 'ArrowUp')
      await press(w, 'ArrowUp')
      expect(selectedName(w)).toBe('Shako')
    })

    it('saute les objets des groupes repliés', async () => {
      localStorage.setItem('d2r.collapsedGroups.stash', JSON.stringify(['stash-tab-1']))
      const w = await sheet()
      await press(w, 'ArrowDown')
      expect(selectedName(w)).toBe('Bague')
      await press(w, 'ArrowUp')
      expect(selectedName(w)).toBe('Bague')
    })

    it("ne parcourt que l'onglet choisi", async () => {
      const w = await sheet()
      await chip(w, 'Tab 2').trigger('click')
      await press(w, 'ArrowDown')
      await press(w, 'ArrowUp')
      expect(selectedName(w)).toBe('Bague')
    })

    it("empêche le défilement natif et ramène la ligne sélectionnée à l'écran", async () => {
      const w = await sheet()
      const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
      w.get('.list').element.dispatchEvent(ev)
      await flushPromises()
      expect(ev.defaultPrevented).toBe(true)
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
    })

    it('écoute les flèches sur toute la fiche, depuis le filtre aussi, qui reste saisissable', async () => {
      const w = await sheet()
      await press(w, 'ArrowDown', w.find('input.filter'))
      expect(selectedName(w)).toBe('Shako')
      await w.get('input.filter').setValue('epee')
      expect(listed(w)).toEqual(['Épée'])
      await press(w, 'ArrowDown', w.find('input.filter'))
      expect(selectedName(w)).toBe('Épée')
    })

    it('ignore les autres touches et une liste vide', async () => {
      const w = await sheet()
      const ev = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
      w.get('.list').element.dispatchEvent(ev)
      await flushPromises()
      expect(ev.defaultPrevented).toBe(false)
      expect(w.find('.list .item.sel').exists()).toBe(false)
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([]))
      const empty = await sheet()
      await press(empty, 'ArrowDown')
      expect(empty.find('.list .item.sel').exists()).toBe(false)
      expect(scrolled).toEqual([])
    })
  })

  describe('piles des onglets Runes / Gems / Materials', () => {
    const stacks =(w: W, group: number) =>
      w.findAll('.list .group')[group].findAll('.subgroup').map((sg) => ({
        title: sg.find('.subgroup-title').exists() ? text(sg.get('.subgroup-title').text()) : null,
        stacks: sg.findAll('.stack').map((s) => `${s.get('.stack-name').text()} ${s.get('.qty').text()}`),
      }))

    it('résume chaque onglet en types et en quantité totale', async () => {
      const w = await sheet()
      expect(groupTitles(w).slice(1)).toEqual([
        'Runes (2 types · 5 in total)',
        'Gems (4 types · 8 in total)',
        'Materials (5 types · 7 in total)',
      ])
    })

    it.each([
      ['en', 'Runes (1 type · 3 in total)'],
      ['fr', 'Runes (1 type · 3 au total)'],
    ] as const)('met un seul type au singulier en %s', async (language, said) => {
      store.status = { ...store.status!, language }
      vi.spyOn(api, 'stash').mockResolvedValue(stashOf([rec('El Rune', 'stash-runes', { code: 'r01', quantity: 3 })]))
      expect(groupTitles(await sheet()).at(-1)).toBe(said)
    })

    it("range les runes dans l'ordre du jeu, sans sous-catégorie", async () => {
      const w = await sheet()
      expect(stacks(w, 1)).toEqual([{ title: null, stacks: ['El Rune ×3', 'Lem Rune ×2'] }])
      const stack = w.findAll('.list .group')[1].get('.stack')
      expect(stack.attributes('title')).toBe('El Rune')
      expect(stack.find('img.stack-icon').attributes('src')).toBeTruthy()
    })

    it('range les gemmes par type puis par qualité, les crânes à part', async () => {
      const w = await sheet()
      expect(stacks(w, 2)).toEqual([
        { title: 'Amethyst (5)', stacks: ['Flawless Amethyst ×4', 'Perfect Amethyst ×1'] },
        { title: 'Topaz (1)', stacks: ['Chipped Topaz ×1'] },
        { title: 'Skull (2)', stacks: ['Perfect Skull ×2'] },
      ])
    })

    it('range les matériaux par famille, les inconnus à la fin par nom et sans image', async () => {
      const w = await sheet()
      expect(stacks(w, 3)).toEqual([
        { title: 'Keys (4)', stacks: ['Key of Terror ×3', 'Key of Hate ×1'] },
        { title: 'Organs (1)', stacks: ["Mephisto's Brain ×1"] },
        { title: 'Other (2)', stacks: ['Alpha ×1', 'Zeta ×1'] },
      ])
      const unknown = w.findAll('.list .group')[3].findAll('.stack').at(-1)!
      expect(unknown.find('img').exists()).toBe(false)
    })

    it('ne se sélectionnent pas : un onglet de piles seul prend toute la largeur, sans layout ni fiche', async () => {
      const w = await sheet()
      await chip(w, 'Gems').trigger('click')
      expect(w.get('.body').classes()).toContain('full')
      expect(w.find('.layout').exists()).toBe(false)
      expect(w.find('.preview').exists()).toBe(false)
      expect(w.find('.list .item').exists()).toBe(false)
      expect(groupTitles(w)).toEqual(['Gems (4 types · 8 in total)'])
    })
  })

  describe('layout', () => {
    it("montre la grille de chaque onglet normal, vides compris, avec tous les onglets", async () => {
      const w = await sheet()
      expect(layoutTitles(w)).toEqual(['Tab 1 (3)', 'Tab 2 (0)'])
      expect(w.get('.layout-tab-title').attributes('title')).toBe('Tab 1')
      expect(w.get('.layout-grids').classes()).not.toContain('single')
      // disposition (fiche de l'objet depuis le haut ou layout au-dessus) selon la largeur (@container) : aucune classe
      expect(w.get('.body').classes()).toEqual(['body'])
      const grids = w.findAllComponents({ name: 'ItemGrid' })
      expect(grids.map((g) => (g.props('items') as ItemRecord[]).map((r) => r.id))).toEqual([
        ['Shako', 'Épée', 'Clé'],
        [],
      ])
      expect(grids[0].props('cols')).toBe(10)
      expect(grids[0].props('rows')).toBe(10)
    })

    it("dessine les objets cachés dans la grille de leur onglet, hors de la liste et des comptes", async () => {
      const tome = { ...rec('Tome of Town Portal', 'stash-tab-2', { categoryLabel: 'Tome' }), x: 4, y: 5 }
      const tomeCell = { location: 'stash-tab-2', x: 4, y: 5, width: 1, height: 2 }
      // case cachée sans objet servi : passée à la grille, qui la hachure et la compte comme prise
      const unserved = { location: 'stash-tab-1', x: 0, y: 9, width: 1, height: 1 }
      vi.spyOn(api, 'stash').mockResolvedValue({ items: ITEMS, hiddenCells: [tomeCell, unserved], hiddenItems: [tome] })
      const w = await sheet()
      expect(layoutTitles(w)).toEqual(['Tab 1 (3)', 'Tab 2 (0)'])
      expect(chip(w, 'Tab 2').text()).not.toContain('1')
      expect(listed(w)).not.toContain('Tome of Town Portal')
      const grids = w.findAllComponents({ name: 'ItemGrid' })
      expect(grids.map((g) => (g.props('items') as ItemRecord[]).map((r) => r.id))).toEqual([
        ['Shako', 'Épée', 'Clé'],
        ['Tome of Town Portal'],
      ])
      expect(grids.map((g) => g.props('hidden'))).toEqual([[unserved], []])
      // un clic sur l'objet caché montre sa fiche, gardée à la relecture tant qu'il est là
      grids[1].vm.$emit('select', tome)
      await flushPromises()
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Tome of Town Portal' })
      await w.setProps({ stash: { ...MODERN } })
      await flushPromises()
      expect(tooltip(w).props('item')).toMatchObject({ name: 'Tome of Town Portal' })
    })

    it("ne montre que la grille de l'onglet choisi, à gauche de la fiche comme avec tous les onglets", async () => {
      const w = await sheet()
      await w.findAll('.layout-tab-title')[1].trigger('click')
      expect(chip(w, 'Tab 2').classes()).toContain('on')
      expect(layoutTitles(w)).toEqual(['Tab 2 (0)'])
      expect(w.get('.layout-grids').classes()).toContain('single')
      // même règle de largeur qu'avec tous les onglets : aucune variante de la fiche
      expect(w.get('.body').classes()).toEqual(['body'])
      expect(w.get('.list .empty').text()).toBe('No items')
    })

    it('se replie et se déplie, et retient le choix', async () => {
      const w = await sheet()
      const title = () => w.get('.layout-title')
      expect(text(title().text())).toBe('Layout')
      await title().trigger('click')
      expect(title().classes()).toContain('folded')
      expect(title().attributes('aria-expanded')).toBe('false')
      expect(w.find('.layout-grids').exists()).toBe(false)
      expect(localStorage.getItem('stashLayout')).toBe('closed')
      await title().trigger('click')
      expect(w.find('.layout-grids').exists()).toBe(true)
      expect(localStorage.getItem('stashLayout')).toBe('open')
    })

    it('reste replié si le choix retenu le demande', async () => {
      localStorage.setItem('stashLayout', 'closed')
      const w = await sheet()
      expect(w.find('.layout-grids').exists()).toBe(false)
    })
  })

  describe('filtre', () => {
    it('cherche dans le nom, la base et les propriétés, sans accents ni casse, tous les mots', async () => {
      const w = await sheet()
      const input = w.get('input.filter')
      expect(input.attributes('placeholder')).toBe('Filter items…')
      await input.setValue('epee')
      expect(listed(w)).toEqual(['Épée'])
      expect(groupTitles(w)).toEqual(['Tab 1 (1)'])
      await input.setValue('  LONG  enhanced ')
      expect(listed(w)).toEqual(['Épée'])
      await input.setValue('rune el')
      expect(groupTitles(w)).toEqual(['Runes (1 type · 3 in total)'])
      await input.setValue('long rune')
      expect(w.get('.list .empty').text()).toBe('No items')
    })
  })

  describe('groupes repliés', () => {
    const groupButton = (w: W, label: string) =>
      w.findAll('.list button.group-title').find((b) => text(b.text()).startsWith(label + ' '))!
    const stackNames = (w: W) => w.findAll('.list .stack-name').map((s) => s.text())

    it('ne replie aucun groupe par défaut', async () => {
      const w = await sheet()
      const titles = w.findAll('.list button.group-title')
      expect(titles.map((b) => b.attributes('aria-expanded'))).toEqual(['true', 'true', 'true', 'true'])
      expect(w.findAll('.list .group-title .chevron')).toHaveLength(4)
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Clé ×5'])
      expect(stackNames(w)).toHaveLength(11)
    })

    it('replie et déplie un groupe au clic, et retient le choix à part de la fiche de personnage', async () => {
      const w = await sheet()
      await groupButton(w, 'Tab 1').trigger('click')
      expect(groupButton(w, 'Tab 1').classes()).toContain('folded')
      expect(groupButton(w, 'Tab 1').attributes('aria-expanded')).toBe('false')
      expect(groupTitles(w)[0]).toBe('Tab 1 (3)')
      expect(listed(w)).toEqual([])
      await groupButton(w, 'Gems').trigger('click')
      expect(stackNames(w)).toEqual([
        'El Rune',
        'Lem Rune',
        'Key of Terror',
        'Key of Hate',
        "Mephisto's Brain",
        'Alpha',
        'Zeta',
      ])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.stash')!)).toEqual(['stash-tab-1', 'stash-gems'])
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
      await groupButton(w, 'Tab 1').trigger('click')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Clé ×5'])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.stash')!)).toEqual(['stash-gems'])
    })

    it('reprend les groupes retenus', async () => {
      localStorage.setItem('d2r.collapsedGroups.stash', JSON.stringify(['stash-tab-1']))
      const w = await sheet()
      expect(listed(w)).toEqual([])
      expect(groupButton(w, 'Runes').attributes('aria-expanded')).toBe('true')
    })

    it('déplie tous les groupes pendant une recherche', async () => {
      localStorage.setItem('d2r.collapsedGroups.stash', JSON.stringify(['stash-tab-1']))
      const w = await sheet()
      await w.get('input.filter').setValue('epee')
      expect(listed(w)).toEqual(['Épée'])
      await w.get('input.filter').setValue(' ')
      expect(listed(w)).toEqual([])
    })

    it("déplie le groupe de l'objet demandé par un autre écran, sans retenir ce choix", async () => {
      localStorage.setItem('d2r.collapsedGroups.stash', JSON.stringify(['stash-tab-1']))
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'Clé', seq: 1 } })
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Clé')
      await groupButton(w, 'Tab 1').trigger('click')
      expect(listed(w)).toEqual([])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.stash')!)).toEqual(['stash-tab-1'])
    })

    it('oublie les groupes ouverts de force en changeant de coffre', async () => {
      localStorage.setItem('d2r.collapsedGroups.stash', JSON.stringify(['stash-tab-1']))
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'Clé', seq: 1 } })
      await flushPromises()
      expect(listed(w)).toContain('Clé ×5')
      await w.setProps({ stash: { ...MODERN, id: '/Autre.d2i' } })
      await flushPromises()
      expect(listed(w)).toEqual([])
    })
  })

  describe('objet demandé par un autre écran', () => {
    it("ouvre son onglet, le sélectionne, efface le filtre et l'amène à l'écran", async () => {
      const drawer = document.createElement('div')
      drawer.className = 'drawer'
      document.body.appendChild(drawer)
      const w = await sheet(MODERN, drawer)
      await w.get('input.filter').setValue('Shako')
      await w.setProps({ focus: { itemId: 'Clé', seq: 1 } })
      await flushPromises()
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('')
      expect(chip(w, 'Tab 1').classes()).toContain('on')
      expect(w.get('.list .item.sel').text()).toContain('Clé')
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
      w.unmount()
      drawer.remove()
    })

    it("ouvre l'onglet d'une pile sans la sélectionner", async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'El Rune', seq: 1 } })
      await flushPromises()
      expect(chip(w, 'Runes').classes()).toContain('on')
      expect(groupTitles(w)).toEqual(['Runes (2 types · 5 in total)'])
      expect(scrolled).toEqual([])
    })

    it("attend la lecture d'un autre coffre pour le sélectionner", async () => {
      const w = await sheet()
      let resolve!: (v: StashContent) => void
      vi.spyOn(api, 'stash').mockReturnValue(new Promise((r) => (resolve = r)))
      await w.setProps({ stash: { ...MODERN, id: '/Autre.d2i' }, focus: { itemId: 'Épée', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      resolve(stashOf([...ITEMS]))
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Épée')
    })

    it('ignore un objet absent et une demande déjà traitée', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'absent', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      expect(chip(w, 'All tabs').classes()).toContain('on')
      await w.setProps({ focus: { itemId: 'Épée', seq: 2 } })
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ focus: { itemId: 'Épée', seq: 2 } })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
      await w.setProps({ focus: null })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })
  })
})

describe('choix des objets à déplacer, sur le coffre partagé', () => {
  /** objet de l'API, du coffre MODERN */
  const owned = (id: string, name: string, location: string, label: string, item: Partial<ItemRecord['item']> = {}) =>
    ({ ...rec(name, location, item), id, ownerId: MODERN.id, locationLabel: label }) as ItemRecord
  const STASH_ITEMS = [
    owned('/Shared#1', 'Shako', 'stash-tab-1', 'Tab 1'),
    owned('/Shared#2', 'Épée', 'stash-tab-1', 'Tab 1'),
    owned('/Shared#3', 'Lance', 'stash-tab-2', 'Tab 2'),
    owned('/Shared#4', 'El Rune', 'stash-runes', 'Runes', { code: 'r01', quantity: 3 }),
  ]

  beforeEach(() => {
    localStorage.clear()
    vi.spyOn(api, 'stash').mockResolvedValue(stashOf(STASH_ITEMS))
  })
  afterEach(clearPicks)

  async function sheet() {
    const w = mount(StashDetail, { props: { stash: MODERN }, global: { stubs: STUBS } })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof sheet>>
  const row = (w: W, name: string) => w.findAll('.list .row').find((r) => r.find('.item-text').text().startsWith(name))
  const box = (w: W, name: string) => row(w, name)?.find('input[type="checkbox"]')
  const bar = (w: W) => w.find('.move-selection')
  const chip = (w: W, label: string) => w.findAll('.chips .chip').find((c) => c.text().startsWith(label))!

  it('ne propose plus le tampon dans la barre de sélection', async () => {
    const w = await sheet()
    expect(box(w, 'Shako')?.exists()).toBe(true)
    await box(w, 'Shako')!.trigger('click')
    expect(bar(w).findAll('button').map((b) => b.text())).not.toContain('Put in the buffer')
  })

  it('offre une case pour les objets des onglets normaux, pas pour les piles de Runes', async () => {
    const w = await sheet()
    for (const name of ['Shako', 'Épée', 'Lance']) {
      expect(box(w, name)?.exists(), name).toBe(true)
      expect(box(w, name)!.attributes('aria-label')).toBe('Select for moving')
    }
    expect(w.find('.stacks').exists()).toBe(true)
    expect(w.find('.stacks input[type="checkbox"]').exists()).toBe(false)
  })

  it("cocher une case choisit l'objet et le marque, sans changer l'objet affiché", async () => {
    const w = await sheet()
    expect(box(w, 'Shako')?.exists()).toBe(true)

    await box(w, 'Shako')!.trigger('click')

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect(row(w, 'Shako')!.classes()).toContain('picked')
    expect(row(w, 'Épée')!.classes()).not.toContain('picked')
    expect(w.find('.item.sel').exists()).toBe(false)
  })

  describe('cases montrées au survol', () => {
    const list = (w: W) => w.get('.list')

    it('garde chaque case en place et atteignable au clavier, avec les classes du survol', async () => {
      const w = await sheet()
      expect(box(w, 'Shako')?.exists()).toBe(true)
      expect(row(w, 'Shako')!.classes()).toContain('hover-check-host')
      expect(box(w, 'Shako')!.classes()).toContain('hover-check')
      expect(box(w, 'Shako')!.attributes('tabindex')).toBeUndefined()
      expect((box(w, 'Shako')!.element as HTMLInputElement).disabled).toBe(false)
    })

    it("montre toutes les cases dès qu'un objet de la liste est coché, plus quand aucun ne l'est", async () => {
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')

      await box(w, 'Shako')!.trigger('click')
      expect(list(w).classes()).toContain('checking')

      await box(w, 'Shako')!.trigger('click')
      expect(list(w).classes()).not.toContain('checking')
    })

    it("ne montre pas les cases pour un objet coché ailleurs que dans ce coffre", async () => {
      togglePick({ ...STASH_ITEMS[0], id: '/Other#1', ownerId: '/Other' })
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')
    })

    it("Ctrl+clic sur la ligne coche puis décoche l'objet, sans changer l'objet affiché", async () => {
      const w = await sheet()
      await row(w, 'Shako')!.get('button.item').trigger('click', { ctrlKey: true })

      expect(bar(w).find('.count').text()).toBe('1 item selected')
      expect((box(w, 'Shako')!.element as HTMLInputElement).checked).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)

      await row(w, 'Shako')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("un clic simple sur la ligne affiche l'objet, sans le choisir", async () => {
      const w = await sheet()
      await row(w, 'Shako')!.get('button.item').trigger('click')
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })
  })

  it("garde la sélection en changeant d'onglet", async () => {
    const w = await sheet()
    expect(box(w, 'Shako')?.exists()).toBe(true)
    await box(w, 'Shako')!.trigger('click')

    await chip(w, 'Tab 2').trigger('click')
    expect(bar(w).find('.count').text()).toBe('1 item selected')
    await box(w, 'Lance')!.trigger('click')
    expect(bar(w).find('.count').text()).toBe('2 items selected')

    await chip(w, 'Tab 1').trigger('click')
    expect((box(w, 'Shako')!.element as HTMLInputElement).checked).toBe(true)
  })

  it("garde après un rechargement l'objet caché choisi dans l'onglet Transfert", async () => {
    const tome = owned('/Shared#5', 'Tome of Town Portal', 'stash-tab-2', 'Tab 2')
    vi.mocked(api.stash).mockResolvedValue({ items: STASH_ITEMS, hiddenCells: [], hiddenItems: [tome] })
    togglePick(tome)

    await sheet()

    expect(isPicked(tome.id)).toBe(true)
  })

  it('vide la sélection après un rechargement où un objet choisi a disparu', async () => {
    const w = await sheet()
    expect(box(w, 'Lance')?.exists()).toBe(true)
    await box(w, 'Lance')!.trigger('click')

    vi.mocked(api.stash).mockResolvedValue(stashOf(STASH_ITEMS.filter((r) => r.id !== '/Shared#3')))
    await w.setProps({ stash: { ...MODERN } })
    await flushPromises()

    expect(bar(w).exists()).toBe(false)
  })

  it("marque d'un « ⧉ » orange, après son nom, l'objet à l'identifiant du jeu en double, et lui seul", async () => {
    const items = STASH_ITEMS.map((r) => ({ ...r, duplicateId: r.id === '/Shared#2' }))
    vi.mocked(api.stash).mockResolvedValue(stashOf(items))
    const w = await sheet()
    expect(row(w, 'Épée')!.find('.item-text .duplicate-mark').exists()).toBe(true)
    expect(w.findAll('.list .duplicate-mark')).toHaveLength(1)
  })

  it("n'offre pas le tampon à un objet compact (rune, gemme…), mais garde sa case de choix", async () => {
    const items = STASH_ITEMS.map((r) => ({ ...r, compact: r.id === '/Shared#3' }))
    vi.mocked(api.stash).mockResolvedValue(stashOf(items))
    const w = await sheet()
    expect(row(w, 'Lance')!.find('button.buffer-toggle').exists()).toBe(false)
    expect(row(w, 'Lance')!.find('input[type="checkbox"]').exists()).toBe(true)
    expect(row(w, 'Shako')!.find('button.buffer-toggle').exists()).toBe(true)
  })

  describe('tampon, depuis la ligne de chaque objet', () => {
    const toggle = (w: W, name: string) => row(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => row(w, name)?.find('.item-text .buffer-mark')

    it('offre un bouton pour chaque objet des onglets normaux, pas pour les piles de Runes', async () => {
      const w = await sheet()
      for (const name of ['Shako', 'Épée', 'Lance']) {
        expect(toggle(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.attributes('aria-label'), name).toBe('Put in the buffer')
      }
      expect(w.find('.stacks button.buffer-toggle').exists()).toBe(false)
    })

    it("met l'objet dans le tampon, le confirme et le marque à côté de son nom, sans changer l'objet affiché", async () => {
      const add = vi
        .spyOn(api, 'addToBuffer')
        .mockResolvedValue(bufferView({ entries: [buffered('/Shared#2', 'Épée')] }))
      const w = await sheet()
      await toggle(w, 'Épée')!.trigger('click')
      await flushPromises()
      expect(add).toHaveBeenCalledWith('/Shared#2')
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Épée put in the buffer']])
      expect(mark(w, 'Épée')!.attributes('title')).toBe('In the buffer')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("retire du tampon, par sa référence, l'objet qui y est", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await sheet()
      await toggle(w, 'Shako')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|/Shared#1')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
    })

    it("lit le tampon à l'ouverture du coffre, et le relit quand les sauvegardes changent", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const w = await sheet()
      expect(api.buffer).toHaveBeenCalledOnce()
      expect(mark(w, 'Shako')!.exists()).toBe(true)

      vi.mocked(api.buffer).mockResolvedValue(bufferView())
      store.revision++
      await flushPromises()
      expect(mark(w, 'Shako')!.exists()).toBe(false)
      w.unmount()
    })
  })

  describe('favoris, depuis la ligne de chaque objet', () => {
    /** objet d'une liste, porté par ces objets de la fiche */
    const entry = (id: string, ...copies: string[]) =>
      ({ id, copies: copies.map((c) => ({ id: c })) }) as unknown as FavouriteItem
    const LISTS = {
      lists: [
        { name: 'Build', entries: [entry('0000aaaa', '/Shared#1')] },
        { name: 'Runes', entries: [] },
      ],
    }
    const buttons = (w: W, name: string) => row(w, name)!.find('.favourite-buttons')

    beforeEach(() => {
      vi.mocked(api.favourites).mockResolvedValue(LISTS)
      store.openFavourites = null
    })

    it("montre ★ et + au bout de chaque ligne, après le tampon : ★ dorée si l'objet est dans une liste", async () => {
      const w = await sheet()
      // une seule lecture, bien que la fiche et sa barre de sélection les suivent toutes les deux
      expect(api.favourites).toHaveBeenCalledOnce()
      const last = row(w, 'Shako')!.element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Shako').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Épée').find('.star').attributes('title')).toBe('In no favourite list')
      expect(w.find('.stacks .favourite-buttons').exists()).toBe(false)
    })

    it("marque d'une ★ dorée, après la marque du tampon, le nom d'un objet d'une liste, et lui seul", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Shared#1', 'Shako')] }))
      const w = await sheet()
      const mark = row(w, 'Shako')!.get('.item-text .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(row(w, 'Épée')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('les désactive sur un objet compact', async () => {
      vi.mocked(api.stash).mockResolvedValue(stashOf(STASH_ITEMS.map((r) => ({ ...r, compact: r.id === '/Shared#3' }))))
      const w = await sheet()
      expect(buttons(w, 'Lance').find('.star').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Shako').find('.star').attributes('disabled')).toBeUndefined()
    })

    it("★ ouvre Transfert › Favoris sur les listes de l'objet", async () => {
      const w = await sheet()
      await buttons(w, 'Shako').find('.star').trigger('click')
      expect(store.openFavourites).toEqual({ itemId: '/Shared#1' })
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("+ ajoute l'objet à la liste cochée", async () => {
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Épée').find('.add').trigger('click')
      await buttons(w, 'Épée').findAll('.menu input[type="checkbox"]')[1].setValue(true)
      await flushPromises()
      expect(add).toHaveBeenCalledWith('Runes', '/Shared#2')
    })

    it("+ crée une liste et y ajoute l'objet", async () => {
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Épée').find('.add').trigger('click')
      await buttons(w, 'Épée').find('.menu .new').trigger('click')
      await buttons(w, 'Épée').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Épée').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', '/Shared#2')
    })
  })
})
