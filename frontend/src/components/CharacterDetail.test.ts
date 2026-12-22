import { DOMWrapper, enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterExperience,
  type CharacterInfo,
  type CharacterStats,
  type FavouriteItem,
  type ItemRecord,
  type MercenaryInfo,
  type MercenaryStats,
  type Status,
} from '../api'
import { breakdown, characterStats, statValues } from '../statValues.fixture'
import { favourites } from '../favourites'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import { clearPicks, pickCount, togglePick } from '../selection'
import { CLASS_IMAGE } from '../classIcons'
import CharacterDetail from './CharacterDetail.vue'
import FolderBadge from './FolderBadge.vue'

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
  gameVersion: 2,
  gameVersionLabel: 'LoD',
  gameKind: 'expansion',
  saveVersion: 99,
  lastModified: 0,
  gold: 1234,
  stashGold: 49756,
  itemCount: 0,
  files: [],
  error: null,
  hasMercenary: false,
  hasCube: false,
  homonymFolders: [],
} as CharacterInfo

/** statistiques de l'API : seules la force et la dextérité de chaque jeu d'armes comptent ici */
const stats = (...sets: [number, number][]): CharacterStats => ({
  ...characterStats(),
  equipped: sets.map(([strength, dexterity]) => statValues({ strength, dexterity })),
})
const STATS = stats([100, 50], [120, 60])
/** fiche sans objet renvoyée par l'API */
const EMPTY_SHEET = {
  items: [],
  hiddenCells: [],
  hiddenItems: [],
  inventoryCarryConflicts: [],
  stats: STATS,
  mercenaryStats: null,
  mercenary: null,
  experience: null,
  quests: [],
  skills: { trees: [], itemSkills: [], bonuses: [[], []] },
}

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
  vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET } as never)
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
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

describe("pastilles d'état de la fiche personnage", () => {
  const veteran = { ...CHARACTER, hardcore: true, ladder: true }

  it('en anglais, « Ladder » ; hardcore : le bandeau du coin haut droit, nommé « Hardcore »', async () => {
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Ladder']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Hardcore')
  })

  it('en français, les termes du jeu : « Extrême » et « Tournoi »', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Tournoi']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Extrême')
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
    expect(rows[0].getComponent(FolderBadge).text()).toBe('Archived: old')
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

  it("signale, seul dans la ligne d'état, un personnage présent dans d'autres dossiers", async () => {
    const character = { ...CHARACTER, homonymFolders: ['old'] }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    const badge = rows[0].get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 2 copies')
    expect(badge.attributes('title')).toBe('Also in: old')
  })
})

/** layout d'une partie de la fiche : poupée du personnage ou du mercenaire */
const layoutPart = (w: VueWrapper, part: 'equipment' | 'mercenary') =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === part)!
/** layout entier de la Vue globale : poupées, inventaire et cube, coffre personnel */
const overviewLayout = (w: VueWrapper) =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === undefined)!

/** libellés des onglets de la fiche, dans l'ordre */
const tabLabels = (w: VueWrapper) => w.findAll('[role="tablist"] [role="tab"]').map((b) => b.text())
/** onglet de la fiche qui porte ce libellé */
const tabButton = (w: VueWrapper, label: string) => w.findAll('[role="tab"]').find((b) => b.text() === label)!
/** libellé de l'onglet affiché */
const currentTab = (w: VueWrapper) => w.get('[role="tab"][aria-selected="true"]').text()
/** affiche un onglet de la fiche */
async function openTab(w: VueWrapper, label: string) {
  await tabButton(w, label).trigger('click')
  await flushPromises()
}
/** panneau de l'onglet affiché */
const tabPanel = (w: VueWrapper) => w.get('[role="tabpanel"]')

/** objet minimal : les composants d'affichage sont remplacés par des bouchons */
const record = (id: string, location: string) =>
  ({
    id,
    location,
    locationLabel: location,
    item: { name: id, baseName: id, properties: [], invWidth: 1, invHeight: 1 },
  }) as unknown as ItemRecord

describe('navigation au clavier dans la liste des objets', () => {
  const STUBS = [
    'ItemTypeIcon',
    'ItemBadges',
    'ItemTooltip',
    'ItemSize',
    'SetPanel',
    'UniquePanel',
    'RunewordPanel',
    'CharacterLayout',
  ]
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
      hiddenItems: [],
      inventoryCarryConflicts: [],
      stats: STATS,
      mercenaryStats: null,
    } as never)
  })

  async function sheet() {
    const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(w, 'Items')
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
    expect(w.findComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe('casque')
    // l'encadré des listes de favoris vient après la ligne de la taille
    const size = w.getComponent({ name: 'ItemSize' }).element
    const lists = w.getComponent({ name: 'ItemFavouriteLists' }).element
    expect(size.compareDocumentPosition(lists) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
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
    vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET } as never)
    const empty = await sheet()
    await press(empty, 'ArrowDown')
    expect(empty.find('.item.sel').exists()).toBe(false)
    expect(scrolled).toEqual([])
  })

  it("ne réagit aux flèches que dans l'onglet Objets", async () => {
    const w = await sheet()
    await openTab(w, 'Overview')
    await press(w, 'ArrowDown', w.find('[role="tabpanel"]'))
    expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(false)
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
  'CharacterLayout',
  'FreeSpacePanel',
]

/** objet avec un nom, une base, des propriétés et une catégorie */
const full = (id: string, location: string, over: Partial<ItemRecord['item']> = {}, locationLabel = location) =>
  ({
    id,
    location,
    locationLabel,
    item: {
      name: id,
      baseName: id,
      properties: [],
      quality: 'normal',
      runeword: false,
      categoryLabel: 'Cat',
      invWidth: 1,
      invHeight: 1,
      ...over,
    },
  }) as unknown as ItemRecord

const ITEMS = [
  full('Shako', 'equipped', { baseName: 'Shako', quality: 'unique' }, 'Equipment — Head'),
  full('potion', 'belt'),
  full('Épée', 'inventory', { baseName: 'Long Sword', properties: ['+50% Enhanced Damage'] }),
  full('Anneau', 'inventory', { properties: ['+1 to All Skills'] }),
  full('Jah', 'cube'),
]

describe('fiche du personnage', () => {
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    store.toasts.splice(0)
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    vi.spyOn(api, 'character').mockResolvedValue({
      items: ITEMS,
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      stats: STATS,
      mercenaryStats: null,
      skills: { trees: [], itemSkills: [], bonuses: [[], []] },
    } as never)
  })

  /** fiche ouverte puis l'onglet `tab` affiché (Objets par défaut, celui de la liste) */
  async function sheet(character: CharacterInfo = CHARACTER, extra: Record<string, unknown> = {}, tab = 'Items') {
    const w = mount(CharacterDetail, {
      props: { character, folders: [], ...extra },
      global: { stubs: STUBS },
      ...(extra.attach ? { attachTo: extra.attach as HTMLElement } : {}),
    })
    await flushPromises()
    if (tab !== 'Overview') await openTab(w, tab)
    return w
  }
  /** fiche ouverte sur l'onglet affiché par défaut */
  const overview = (character: CharacterInfo = CHARACTER) => sheet(character, {}, 'Overview')
  type W = Awaited<ReturnType<typeof sheet>>
  /** texte affiché, espaces regroupés, sans le chevron des titres de groupe */
  const text = (s: string) => s.replace(/^▾\s*/, '').replace(/\s+/g, ' ')
  const groupTitles = (w: W) => w.findAll('.list .group-title').map((b) => text(b.text()))
  const listed = (w: W) => w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())
  const groupButton = (w: W, label: string) => w.findAll('.list .group-title').find((b) => text(b.text()).startsWith(label))!
  const tooltipItem = (w: W) => w.findComponent({ name: 'ItemTooltip' })

  it("défile en entier quand elle dépasse la hauteur de la fenêtre, la liste gardant son propre défilement", async () => {
    const w = await sheet()
    expect(w.get('section.detail').classes()).toContain('scroll')
    expect(w.get('[role="tabpanel"] > .list').classes()).toContain('scroll')
    // la fiche de l'objet colle en haut de la fiche défilée, dans sa colonne
    expect(w.find('.body > .preview-column > .preview').exists()).toBe(true)
  })

  describe('onglets', () => {
    const MERC_SHEET = { ...EMPTY_SHEET, items: [...ITEMS, full('Insight', 'mercenary')] }
    const WITH_MERC = { ...CHARACTER, hasMercenary: true }

    it('ouvre la fiche sur la Vue globale : un seul layout entier, sans liste ni barre d’actions', async () => {
      const w = await overview()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual([
        'true',
        'false',
        'false',
        'false',
        'false',
      ])
      expect(w.findAll('[role="tab"]').map((b) => b.classes('on'))).toEqual([true, false, false, false, false])
      const parts = w.findAllComponents({ name: 'CharacterLayout' }).map((c) => c.props('part'))
      expect(parts).toEqual([undefined])
      expect(overviewLayout(w).props()).toMatchObject({ name: 'Azula', items: ITEMS, hasMercenary: false })
      expect(w.find('.list').exists()).toBe(false)
      expect(w.find('.actions').exists()).toBe(false)
      expect(w.find('input.filter').exists()).toBe(false)
      expect(w.findComponent({ name: 'StatsPanel' }).exists()).toBe(false)
    })

    it('montre aussi la poupée du mercenaire, dans le même layout, et son onglet', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Mercenary', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      expect(overviewLayout(w).props()).toMatchObject({ items: MERC_SHEET.items, hasMercenary: true })
    })

    it('affiche « Loading… » pendant la lecture, sans poupée ni grilles', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await overview()
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
    })

    it('ne place la barre d’actions et le filtre que dans l’onglet Objets, au-dessus de la liste', async () => {
      const w = await overview()
      for (const label of ['Overview', 'Character']) {
        await openTab(w, label)
        expect(w.find('.actions').exists(), label).toBe(false)
      }
      await openTab(w, 'Items')
      expect(currentTab(w)).toBe('Items')
      const panel = tabPanel(w).element
      expect(panel.firstElementChild).toBe(w.get('.actions').element)
      expect(w.get('.actions').element.nextElementSibling).toBe(w.get('.list').element)
      expect(w.find('.actions input.filter').exists()).toBe(true)
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
    })

    it('garde l’objet sélectionné en changeant d’onglet', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      await openTab(w, 'Overview')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Anneau' })
      expect(overviewLayout(w).props('selectedId')).toBe('Anneau')
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
    })

    it('revient à la Vue globale quand un autre personnage est affiché, pas quand le même est relu', async () => {
      const w = await sheet()
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      await w.setProps({ character: { ...CHARACTER, id: '/Bob', name: 'Bob' } })
      await flushPromises()
      expect(currentTab(w)).toBe('Overview')
    })

    it('cache l’onglet Mercenaire sans mercenaire, et revient à la Vue globale si on y était', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(currentTab(w)).toBe('Mercenary')
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(overviewLayout(w).exists()).toBe(true)
    })

    it('en français', async () => {
      store.status = { language: 'fr', muleRegex: '' } as Status
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual([
        'Vue globale',
        'Personnage',
        'Mercenaire',
        'Compétences',
        'Quêtes et points de passage',
        'Objets',
      ])
    })

    describe('onglet Compétences', () => {
      const SKILLS = {
        trees: [{ name: 'Fire Spells', skills: [] }],
        itemSkills: [],
        bonuses: [[], []],
      }
      const skillsPanel = (w: W) => tabPanel(w).getComponent({ name: 'SkillTreesPanel' })

      it('montre les arbres de compétences lus avec la fiche, pour le jeu d’armes affiché', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        expect(currentTab(w)).toBe('Skills')
        expect(skillsPanel(w).props()).toEqual({ skills: SKILLS, weaponSet: 0, selectedId: null })
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      it('partage le jeu d’armes avec les autres onglets', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(skillsPanel(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Overview')
        expect(overviewLayout(w).props('weaponSet')).toBe(1)
      })

      /** arbres avec une compétence, et une compétence des objets */
      const BOLT = {
        id: 36,
        name: 'Fire Bolt',
        icon: 'firebolt',
        row: 1,
        column: 2,
        requiredLevel: 1,
        requires: [],
        base: 1,
        levels: [1, 1],
        sources: [[], []],
      }
      const TELEPORT = { id: 54, name: 'Teleport', icon: 'teleport', aura: false, levels: [1, 0], sources: [[], []] }
      const FIRE = { name: 'Fire Spells', skills: [BOLT] }
      const WITH_SKILLS = { trees: [FIRE], itemSkills: [TELEPORT], bonuses: [[], []] }
      const withSkills = async (skills: unknown = WITH_SKILLS) => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills } as never)
        return sheet(CHARACTER, {}, 'Skills')
      }
      /** compétence choisie dans les arbres */
      const choose = async (w: W, key: string | null) => {
        skillsPanel(w).vm.$emit('select', key)
        await flushPromises()
      }
      const detail = (w: W) => w.get('.preview').findComponent({ name: 'SkillDetails' })
      const summary = (w: W) => w.get('.preview').findComponent({ name: 'SkillsSummary' })

      it('sans compétence choisie, le résumé du jeu d’armes affiché, jamais la fiche de l’objet', async () => {
        const w = await withSkills()
        await openTab(w, 'Overview')
        overviewLayout(w).vm.$emit('select', ITEMS[0])
        await flushPromises()
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
        await openTab(w, 'Skills')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(false)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props()).toEqual({ skills: WITH_SKILLS, weaponSet: 0, classId: 1 })
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(summary(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Character')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
      })

      it('les autres onglets invitent toujours à cliquer sur un objet', async () => {
        const w = await withSkills()
        await openTab(w, 'Character')
        expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
      })

      it('une compétence choisie est détaillée à droite avec son arbre et le jeu d’armes affiché', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        expect(skillsPanel(w).props('selectedId')).toBe('tree-36')
        expect(detail(w).props()).toEqual({ skill: BOLT, tree: FIRE, weaponSet: 0 })
        expect(w.get('.preview').findComponent({ name: 'SkillsSummary' }).exists()).toBe(false)
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(detail(w).props('weaponSet')).toBe(1)
      })

      it('une compétence des objets est détaillée sans arbre', async () => {
        const w = await withSkills()
        await choose(w, 'item-54')
        expect(detail(w).props()).toMatchObject({ skill: TELEPORT, tree: null })
      })

      it("une compétence et l'aura d'un objet de même id sont détaillées chacune à part", async () => {
        const bolt = { ...TELEPORT, id: 36, name: 'Fire Bolt' }
        const aura = { ...bolt, aura: true }
        const w = await withSkills({ ...WITH_SKILLS, itemSkills: [bolt, aura] })
        await choose(w, 'aura-36')
        expect(detail(w).props()).toMatchObject({ skill: aura, tree: null })
        await choose(w, 'item-36')
        expect(detail(w).props()).toMatchObject({ skill: bolt, tree: null })
        await choose(w, 'tree-36')
        expect(detail(w).props()).toMatchObject({ skill: BOLT, tree: FIRE })
      })

      it("un bonus venu d'un charme de la fiche est coloré dans le résumé", async () => {
        const torch = full('Torch', 'inventory', { category: 'char', uniqueId: 400 })
        const source = (name: string, itemId: string) => ({
          kind: 'allSkills',
          value: 1,
          target: null,
          source: 'item',
          name,
          pieces: null,
          itemId,
        })
        const bonuses = [[source('Torch', 'Torch'), source('Shako', 'Shako')], []]
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: [...ITEMS, torch],
          skills: { ...WITH_SKILLS, bonuses },
        } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        const rows = summary(w).findAll('table.bonuses tr')
        expect(rows.map((r) => r.classes('tone-torch'))).toEqual([true, false])
      })

      it('la choisir de nouveau ou « Fermer » revient au résumé', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        await choose(w, 'tree-36')
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('le choix est oublié quand on change d’onglet ou de personnage', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await openTab(w, 'Items')
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
        await choose(w, 'tree-36')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('suit la fiche relue ; une compétence disparue revient au résumé', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        const raised = { ...BOLT, levels: [3, 3] }
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: ITEMS,
          skills: { trees: [{ ...FIRE, skills: [raised] }], itemSkills: [], bonuses: [[], []] },
        } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props('skills')).toEqual(SKILLS)
      })

      it('un objet cliqué dans la colonne est montré dans l’onglet Objets, sélectionné, groupe déplié', async () => {
        const w = await withSkills()
        summary(w).vm.$emit('pick', 'potion')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(w.get('.list .item.sel').text()).toContain('potion')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'potion' })
        await openTab(w, 'Skills')
        await choose(w, 'tree-36')
        detail(w).vm.$emit('pick', 'Jah')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
      })

      it('n’est pas proposé pour une mule, et revient à la Vue globale si on y était', async () => {
        const w = await sheet(CHARACTER, {}, 'Skills')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).not.toContain('Skills')
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'SkillTreesPanel' }).exists()).toBe(false)
      })
    })

    describe('onglet Quêtes et points de passage', () => {
      const QUESTS = [
        {
          act: 1,
          quests: [
            {
              id: 'a1q1',
              name: 'Den of Evil',
              difficulties: [
                { state: 'done', reward: null },
                { state: 'done', reward: null },
                { state: 'notStarted', reward: null },
              ],
            },
          ],
          waypoints: [],
        },
      ]

      it('montre les quêtes et les points de passage du personnage lus avec la fiche', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        expect(currentTab(w)).toBe('Quests and Waypoints')
        expect(tabPanel(w).getComponent({ name: 'QuestsPanel' }).props('quests')).toEqual(QUESTS)
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      /** grille de l'onglet et colonne de droite : la quête choisie qu'elles reçoivent */
      const chosen = (w: W) => [
        w.getComponent({ name: 'QuestsPanel' }).props('selectedId'),
        w.getComponent({ name: 'QuestDetails' }).props('selectedId'),
      ]
      /** quête choisie dans la grille */
      const choose = async (w: W, id: string | null) => {
        w.getComponent({ name: 'QuestsPanel' }).vm.$emit('select', id)
        await flushPromises()
      }

      it('la colonne de droite montre le résumé des quêtes à la place de la fiche de l’objet', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        const details = w.get('.preview').getComponent({ name: 'QuestDetails' })
        expect(details.props()).toEqual({ quests: QUESTS, selectedId: null })
        expect(w.find('.preview .empty').exists()).toBe(false)
      })

      it('une quête choisie dans la grille est détaillée à droite, jusqu’au retour au résumé', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        expect(chosen(w)).toEqual(['a1q1', 'a1q1'])
        await choose(w, null)
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        w.getComponent({ name: 'QuestDetails' }).vm.$emit('back')
        await flushPromises()
        expect(chosen(w)).toEqual([null, null])
      })

      it('le choix est oublié quand on change d’onglet ou de personnage', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        await openTab(w, 'Items')
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
      })

      it('n’est pas proposé pour une mule, et revient à la Vue globale si on y était', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Items'])
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'QuestsPanel' }).exists()).toBe(false)
      })
    })

    describe('Vue globale en trois colonnes, comme l’onglet Transfert', () => {
      const BOX = full('Horadric Cube', 'inventory', { code: 'box' })
      /** fiche rendue avec son vrai layout ; titres des panneaux, colonne par colonne */
      async function columns(character: CharacterInfo, items: ItemRecord[]) {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items } as never)
        const w = mount(CharacterDetail, {
          props: { character, folders: [] },
          global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
        })
        await flushPromises()
        return tabPanel(w)
          .findAll('.layout-panels > .column')
          .map((c) => c.findAll('.panel-title').map((t) => text(t.text())))
      }

      it('poupée du personnage puis celle du mercenaire dessous, inventaire et cube, coffre personnel', async () => {
        expect(await columns(WITH_MERC, [...ITEMS, BOX])).toEqual([
          ['Equipment (1)', 'Mercenary (0)'],
          ['Inventory (3)', 'Horadric Cube (1)'],
          ['Personal stash (0)'],
        ])
      })

      it('sans mercenaire ni cube, ni poupée du mercenaire ni cube', async () => {
        expect(await columns(CHARACTER, ITEMS)).toEqual([['Equipment (1)'], ['Inventory (2)'], ['Personal stash (0)']])
      })

      it('pour une mule, ni poupée ni cube : son inventaire, puis son coffre personnel', async () => {
        store.status = { language: 'en', muleRegex: '^Mule' } as Status
        const mule = { ...WITH_MERC, name: 'MuleA' }
        expect(await columns(mule, [...ITEMS, BOX, full('Insight', 'mercenary')])).toEqual([
          ['Inventory (3)'],
          ['Personal stash (0)'],
        ])
      })
    })
  })

  describe('en-tête', () => {
    it('affiche le portrait de la classe, le niveau et la version du jeu', async () => {
      const w = await sheet()
      const img = w.get('header img.portrait')
      expect(img.attributes('alt')).toBe('Sorceress')
      expect(img.attributes('title')).toBe('Sorceress')
      expect(w.get('header h2').text()).toBe('Azula')
      expect(text(w.get('header .sub').text())).toBe('Sorceress level 80 · LoD')
    })

    it("n'ajoute pas de version du jeu quand elle est inconnue", async () => {
      const w = await sheet({ ...CHARACTER, gameVersionLabel: '' })
      expect(w.get('header .sub').text()).toBe('Sorceress level 80')
    })

    it("montre l'abréviation de la classe quand elle n'a pas d'image", async () => {
      const image = CLASS_IMAGE[7]
      CLASS_IMAGE[7] = undefined
      try {
        store.status = { language: 'fr', muleRegex: '' } as Status
        const w = await overview({ ...CHARACTER, classId: 7, className: 'Démoniste' })
        expect(w.find('header img').exists()).toBe(false)
        expect(w.get('header .portrait.abbr').text()).toBe('Dé')
      } finally {
        CLASS_IMAGE[7] = image
      }
    })

    it('montre les deux premières lettres du nom envoyé pour une classe que le front ne connaît pas', async () => {
      const w = await sheet({ ...CHARACTER, classId: 8, className: 'Bard' })
      expect(w.find('header img').exists()).toBe(false)
      expect(w.get('header .portrait.abbr').text()).toBe('Ba')
    })

    it("montre « ? » pour une classe inconnue", async () => {
      const w = await sheet({ ...CHARACTER, classId: 42, className: '?' })
      expect(w.get('header .portrait.abbr').text()).toBe('?')
    })

    it('signale un personnage hardcore, mort ou non, et ladder', async () => {
      // le bandeau hardcore, entre le titre et ✕, remplace la pastille ; la mort reste une pastille
      let w = await sheet({ ...CHARACTER, hardcore: true, ladder: true })
      expect(badges(w)).toEqual(['Ladder', 'Gold on character: 1,234', 'Gold in personal stash: 49,756'])
      expect(w.get('header .hc-banner').element.nextElementSibling).toBe(w.get('header button.close').element)
      w = await sheet({ ...CHARACTER, hardcore: true, dead: true })
      expect(badges(w)).toEqual(['Dead', 'Gold on character: 1,234', 'Gold in personal stash: 49,756'])
      expect(w.find('header .hc-banner').exists()).toBe(true)
      // hardcore, vivant, sans autre état : pas de ligne de pastilles d'état vide
      w = await sheet({ ...CHARACTER, hardcore: true })
      expect(w.findAll('header .badges')).toHaveLength(1)
    })

    it("ne signale pas la mort d'un personnage softcore", async () => {
      const w = await sheet({ ...CHARACTER, dead: true })
      expect(badges(w)).not.toContain('Dead')
      expect(w.find('header .hc-banner').exists()).toBe(false)
    })

    it('se ferme par le bouton ✕', async () => {
      const w = await sheet()
      const close = w.get('header button.close')
      expect(close.attributes('title')).toBe('Close')
      await close.trigger('click')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('liste les fichiers du personnage', async () => {
      const w = await sheet({ ...CHARACTER, files: ['Azula.d2s', 'Azula.key'] })
      expect(w.get('.files').text()).toBe('Files: Azula.d2s, Azula.key · modified')
    })

    it('signale une lecture partielle', async () => {
      let w = await sheet()
      expect(w.find('.partial').exists()).toBe(false)
      w = await sheet({ ...CHARACTER, error: 'fin de fichier' })
      expect(w.get('p.partial.error-text').text()).toBe('⚠ Partial read: fin de fichier')
    })

    describe("objets en double d'un groupe « un seul par inventaire »", () => {
      const conflicts = (w: W) => w.findAll('p.carry-conflict').map((p) => p.text())

      it("n'affiche rien quand l'inventaire n'en a aucun en double", async () => {
        expect(conflicts(await sheet())).toEqual([])
      })

      it('avertit, une ligne par groupe, avec le nom des objets', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({
          items: ITEMS,
          hiddenCells: [],
          hiddenItems: [],
          inventoryCarryConflicts: [{ itemIds: ['Épée', 'Anneau'] }, { itemIds: ['Jah', 'Shako'] }],
          stats: STATS,
          mercenaryStats: null,
        } as never)
        expect(conflicts(await sheet())).toEqual([
          'Inventory: the game allows only one of these, this character holds several: Épée, Anneau.',
          'Inventory: the game allows only one of these, this character holds several: Jah, Shako.',
        ])
        store.status = { language: 'fr', muleRegex: '' } as Status
        expect(conflicts(await overview())[0]).toBe(
          'Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : Épée, Anneau.',
        )
      })
    })
  })

  describe('archivage et restauration', () => {
    const ARCHIVED = { ...CHARACTER, archived: true, folder: 'old' }

    /** bouton qui remet le personnage archivé dans le jeu, dans l'en-tête de la fiche */
    const restoreButton = (w: W) => w.find('header button.restore')

    it("propose d'archiver un personnage actif, sans bouton pour le remettre dans le jeu", async () => {
      const w = await sheet()
      expect(restoreButton(w).exists()).toBe(false)
      expect(w.find('button.primary').exists()).toBe(false)
      expect(w.get('.actions select option').text()).toBe('Archive to…')
    })

    it('ferme la fiche une fois le personnage déplacé par la liste', async () => {
      const w = await sheet()
      w.findComponent({ name: 'MoveMenu' }).vm.$emit('moved')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it("montre le bouton d'un archivé dans l'en-tête, à droite du nom, depuis chaque onglet", async () => {
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET } as never)
      const w = await overview(ARCHIVED)
      for (const tab of ['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items']) {
        await openTab(w, tab)
        expect(currentTab(w)).toBe(tab)
        const button = restoreButton(w)
        expect(button.text()).toBe('Back to active characters')
        expect(button.classes()).toEqual(['primary', 'restore'])
        // après le titre (nom et pastilles), avant ✕
        expect(button.element.previousElementSibling!.classList.contains('title')).toBe(true)
        expect(button.element.nextElementSibling!.classList.contains('close')).toBe(true)
      }
    })

    it("laisse « Déplacer vers… » dans l'onglet Objets seul, sans bouton de restauration dans sa barre", async () => {
      const w = await overview(ARCHIVED)
      expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
      await openTab(w, 'Items')
      expect(w.get('.actions select option').text()).toBe('Move to…')
      expect(w.find('.actions button').exists()).toBe(false)
    })

    it('nomme les mules actives pour une mule archivée', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...ARCHIVED, name: 'MuleA' })
      expect(restoreButton(w).text()).toBe('Back to active mules')
    })

    it('en français, les personnages ou les mules actives', async () => {
      store.status = { language: 'fr', muleRegex: '^Mule' } as Status
      expect(restoreButton(await overview(ARCHIVED)).text()).toBe('Remettre dans les personnages actifs')
      expect(restoreButton(await overview({ ...ARCHIVED, name: 'MuleA' })).text()).toBe(
        'Remettre dans les mules actives',
      )
    })

    it('remet un personnage archivé dans le jeu puis ferme la fiche', async () => {
      const move = vi.spyOn(api, 'move').mockResolvedValue({ moved: [{ name: 'Azula' }] } as never)
      vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', muleRegex: '' } as Status)
      const w = await overview(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(move).toHaveBeenCalledWith([{ folder: 'old', name: 'Azula' }], '', { createTarget: false, force: false })
      expect(w.emitted('close')).toHaveLength(1)
    })

    it("garde la fiche ouverte si la restauration échoue", async () => {
      vi.spyOn(api, 'move').mockRejectedValue(new ApiError(500, 'IO', 'disque plein'))
      const w = await sheet(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(w.emitted('close')).toBeUndefined()
      expect(store.toasts.map((t) => t.text)).toEqual(['disque plein'])
    })
  })

  describe('chargement des objets', () => {
    it('affiche « Loading… » pendant la lecture', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet()
      expect(w.get('.list .empty').text()).toBe('Loading…')
    })

    it('lit les objets du personnage, rangés par groupe dans l’ordre du jeu', async () => {
      const w = await sheet({ ...CHARACTER, folder: 'old' })
      expect(api.character).toHaveBeenCalledWith('old', 'Azula')
      expect(groupTitles(w)).toEqual(['Equipment (1)', 'Inventory (2)', 'Belt (1)', 'Horadric Cube (1)'])
      // ceinture repliée par défaut
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
      expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
    })

    it("décrit chaque ligne : base si elle diffère du nom, sinon catégorie, et l'emplacement de l'équipement", async () => {
      const w = await sheet()
      const subs = w.findAll('.list .item .item-text .faint').map((s) => text(s.text()))
      expect(subs).toEqual(['Cat · Head', 'Long Sword', 'Cat', 'Cat'])
      expect(w.get('.list .item .item-text > span').classes()).toContain('q-unique')
    })

    it('transmet au layout les cases cachées', async () => {
      const hidden = [{ location: 'belt', x: 0, y: 0, width: 1, height: 1 }]
      vi.spyOn(api, 'character').mockResolvedValue({
        items: ITEMS,
        hiddenCells: hidden,
        hiddenItems: [],
        inventoryCarryConflicts: [],
        stats: STATS,
        mercenaryStats: null,
      } as never)
      const w = await overview()
      expect(overviewLayout(w).props('hidden')).toEqual(hidden)
    })

    it('transmet aux layouts ses objets cachés, sans ligne dans la liste ; un clic montre leur fiche', async () => {
      const potion = full('Super Healing Potion', 'inventory', { categoryLabel: 'Potion' })
      const quiver = full('Arrows', 'equipped', { categoryLabel: 'Quiver' })
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        hiddenItems: [potion, quiver],
      } as never)
      const w = await sheet()
      expect(listed(w)).not.toContain('Super Healing Potion')
      expect(groupTitles(w)).toContain('Inventory (2)')
      await openTab(w, 'Overview')
      const layout = overviewLayout(w)
      expect(layout.props('hiddenItems')).toEqual([potion, quiver])
      layout.vm.$emit('select', potion)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Super Healing Potion' })
      // le carquois équipé est aussi sur la poupée de l'onglet Personnage
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('hiddenItems')).toEqual([potion, quiver])
    })

    it('transmet au layout le nom du personnage (jamais de cube horadrique pour une mule)', async () => {
      const w = await overview()
      expect(overviewLayout(w).props('name')).toBe('Azula')
    })

    it("affiche l'erreur de lecture, sans statistiques dans l'onglet Personnage", async () => {
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const w = await sheet()
      expect(store.toasts.map((t) => t.text)).toEqual(['introuvable'])
      expect(w.get('.list .empty').text()).toBe('No items')
      await openTab(w, 'Character')
      expect(tabPanel(w).text()).toBe('')
    })

    it('relit les objets et efface la sélection quand le personnage est rechargé', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[1].trigger('click')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Épée' })
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(api.character).toHaveBeenCalledTimes(2)
      expect(tooltipItem(w).exists()).toBe(false)
    })
  })

  describe('sélection', () => {
    it("montre la fiche de l'objet cliqué dans la liste", async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
      for (const name of ['ItemTooltip', 'ItemSize', 'SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('item')).toMatchObject({ name: 'Anneau' })
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('Anneau')
      expect(w.findComponent({ name: 'RunewordPanel' }).props('itemId')).toBe('Anneau')
      // liens vers les propriétaires
      for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('readOnly'), name).toBe(false)
      expect(w.find('.preview .empty').exists()).toBe(false)
    })

    it('ou dans le layout', async () => {
      const w = await overview()
      overviewLayout(w).vm.$emit('select', ITEMS[4])
      await flushPromises()
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })
  })

  describe('exigences des objets', () => {
    const MERC_ITEM = full('Insight', 'mercenary')
    const MERC_STATS: MercenaryStats = {
      level: 75,
      base: statValues(),
      equipped: statValues({ strength: 90, dexterity: 40 }),
      equippedSources: breakdown(),
      defense: { base: 0, withItems: 0, sources: [] },
      damage: [],
      unusableItems: [],
    }
    const wearer = (w: W) => tooltipItem(w).props('wearer')
    const pick = async (w: W, r: ItemRecord) => {
      overviewLayout(w).vm.$emit('select', r)
      await flushPromises()
    }
    const withMerc = (mercenaryStats: MercenaryStats | null) =>
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...ITEMS, MERC_ITEM],
        mercenaryStats,
      } as never)

    it('jugées pour le personnage, avec ses objets et le jeu d’armes affiché', async () => {
      const w = await overview()
      await pick(w, ITEMS[2])
      expect(wearer(w)).toEqual({ level: 80, strength: 100, dexterity: 50, classId: 1 })
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
      overviewLayout(w).vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(wearer(w)).toEqual({ level: 80, strength: 120, dexterity: 60, classId: 1 })
    })

    it('jugées pour le mercenaire pour ses objets, sans classe', async () => {
      withMerc(MERC_STATS)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(wearer(w)).toEqual({ level: 75, strength: 90, dexterity: 40, classId: null })
    })

    it('jamais jugées pour un mercenaire sans statistiques', async () => {
      withMerc(null)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(wearer(w)).toBeUndefined()
    })
  })

  describe('filtre', () => {
    const filter = async (w: W, text: string) => {
      await w.get('input.filter').setValue(text)
    }

    it('cherche dans le nom, la base et les propriétés, sans accents ni casse, tous les mots', async () => {
      const w = await sheet()
      expect(w.get('input.filter').attributes('placeholder')).toBe('Filter items…')
      await filter(w, 'epee')
      expect(listed(w)).toEqual(['Épée'])
      await filter(w, '  LONG  enhanced ')
      expect(listed(w)).toEqual(['Épée'])
      await filter(w, 'skills')
      expect(listed(w)).toEqual(['Anneau'])
      await filter(w, 'long skills')
      expect(listed(w)).toEqual([])
      expect(w.get('.list .empty').text()).toBe('No items')
    })

    it('déplie tous les groupes pendant une recherche', async () => {
      const w = await sheet()
      await filter(w, 'potion')
      expect(groupTitles(w)).toEqual(['Belt (1)'])
      expect(listed(w)).toEqual(['potion'])
      await filter(w, ' ')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
    })
  })

  describe('groupes repliés', () => {
    it('replie et déplie un groupe au clic, et retient le choix', async () => {
      const w = await sheet()
      const inventory = groupButton(w, 'Inventory')
      expect(inventory.attributes('aria-expanded')).toBe('true')
      await inventory.trigger('click')
      expect(groupButton(w, 'Inventory').classes()).toContain('folded')
      expect(groupButton(w, 'Inventory').attributes('aria-expanded')).toBe('false')
      expect(listed(w)).toEqual(['Shako', 'Jah'])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['belt', 'inventory'])
      await groupButton(w, 'Belt').trigger('click')
      expect(listed(w)).toEqual(['Shako', 'potion', 'Jah'])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['inventory'])
    })

    it('reprend les groupes retenus, en ignorant les valeurs qui ne sont pas des noms', async () => {
      localStorage.setItem('d2r.collapsedGroups', JSON.stringify(['inventory', 3]))
      const w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'potion', 'Jah'])
    })

    it('garde le défaut si la valeur retenue est illisible', async () => {
      localStorage.setItem('d2r.collapsedGroups', '{')
      let w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
      localStorage.setItem('d2r.collapsedGroups', '"inventory"')
      w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
    })

    it("replie aussi l'équipement d'une mule, et retient ses groupes à part", async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await sheet({ ...CHARACTER, name: 'MuleA' })
      expect(listed(w)).toEqual(['Épée', 'Anneau', 'Jah'])
      await groupButton(w, 'Horadric Cube').trigger('click')
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.mule')!)).toEqual(['belt', 'equipped', 'cube'])
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('change de groupes retenus quand le personnage devient une mule', async () => {
      const w = await sheet()
      expect(listed(w)).toContain('Shako')
      store.status = { language: 'en', muleRegex: '^Azu' } as Status
      await flushPromises()
      expect(listed(w)).not.toContain('Shako')
    })
  })

  describe('onglets Personnage et Mercenaire', () => {
    const line = (value: number) => ({ kind: 'item' as const, name: 'Shako', pieces: null, itemId: null, value })
    const SET_I = statValues({ strength: 45 })
    const SET_II = statValues({ strength: 60 })
    const STATS: CharacterStats = {
      unusedStatPoints: 5,
      unusedSkillPoints: 1,
      base: statValues(),
      equipped: [SET_I, SET_II],
      equippedSources: [breakdown({ strength: [line(45)] }), breakdown({ strength: [line(60)] })],
      unusableItems: [['Shako'], ['Épée']],
    }
    const MERC: MercenaryStats = {
      level: 72,
      base: statValues({ strength: 100 }),
      equipped: statValues({ strength: 130 }),
      equippedSources: breakdown({ strength: [line(130)] }),
      defense: { base: 200, withItems: 450, sources: [] },
      damage: [{ kind: 'cold', min: 5, max: 12, seconds: null, sources: [] }],
      unusableItems: ['Insight'],
    }
    const INFO: MercenaryInfo = {
      name: 'Hazade',
      kind: 'Desert Mercenary',
      act: 2,
      difficulty: 2,
      variant: 'Prayer',
      variantSkill: 'Prayer',
      variantSkillLevel: 15,
      variantSkillLevelWithItems: 15,
      variantSkillLevelSources: [{ kind: 'base', name: null, pieces: null, itemId: null, value: 15 }],
      auras: [],
      dead: false,
      level: 72,
      experience: 150,
      levelExperience: 100,
      nextLevelExperience: 200,
    }
    const MERC_ITEM = full('Insight', 'mercenary')
    const WITH_MERC = { ...CHARACTER, hasMercenary: true }
    type Answer = {
      mercenaryStats?: MercenaryStats | null
      mercenary?: MercenaryInfo | null
      items?: ItemRecord[]
      experience?: CharacterExperience | null
    }
    const answer = (over: Answer = {}) =>
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        stats: STATS,
        mercenaryStats: null,
        mercenary: null,
        ...over,
      } as never)
    const wearer = (w: W, who: 'character' | 'mercenary') => tabPanel(w).find(`.wearer.${who}`)
    /** sous-titres des colonnes de statistiques d'un porteur, colonne par colonne */
    const columns = (w: W, who: 'character' | 'mercenary') =>
      wearer(w, who)
        .findAll('.stats-column')
        .map((c) => c.findAll('.panel-title').map((h) => h.text()))
    /** rangées d'un onglet de porteur (celles du bloc `.merc-body` pour le mercenaire), chacune la suite de ses
     * cases : la poupée (« doll »), les sous-titres d'une colonne de statistiques, ou le panneau des auras (« auras ») */
    const rows = (w: W, who: 'character' | 'mercenary' = 'character') =>
      [...(who === 'character' ? wearer(w, who) : wearer(w, who).get('.merc-body')).element.children].map((row) =>
        row.classList.contains('merc-auras-row')
          ? ['auras']
          : [...row.querySelectorAll('.wearer-doll, .stats-column')].map((c) =>
              c.classList.contains('wearer-doll')
                ? 'doll'
                : [...c.querySelectorAll('.panel-title')].map((h) => h.textContent).join(' + '),
            ),
      )
    /** partie des statistiques sous un sous-titre : le sous-titre et son tableau */
    const column = (w: W, who: 'character' | 'mercenary', title: string) =>
      new DOMWrapper(
        wearer(w, who)
          .findAll('.panel-title')
          .find((h) => h.text() === title)!.element.parentElement!,
      )
    /** force de base et avec objets d'une colonne */
    const strength = (w: W, who: 'character' | 'mercenary', title: string) =>
      column(w, who, title)
        .findAll('tbody tr')[0]
        .findAll('td')
        .map((c) => c.text())

    it('Personnage : sa poupée et ses statistiques, puis dessous ses résistances et les autres côte à côte', async () => {
      answer()
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).find('.group-title').exists()).toBe(false)
      expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
      const own = wearer(w, 'character')
      const doll = layoutPart(w, 'equipment')
      expect(own.get('.wearer-body').element.firstElementChild).toBe(doll.element)
      expect(doll.props()).toMatchObject({ name: 'Azula', items: ITEMS, weaponSet: 0 })
      expect(layoutPart(w, 'mercenary')).toBeUndefined()
      expect(rows(w)).toEqual([
        ['doll', 'Statistics'],
        ['Resistances', 'Other'],
      ])
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '45'])
      expect(column(w, 'character', 'Statistics').text()).toContain('Stat points remaining55')
      expect(column(w, 'character', 'Resistances').findAll('table.resistances tbody tr')).toHaveLength(4)
      expect(column(w, 'character', 'Other').get('.none').text()).toBe('—')
      doll.vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    })

    it('Personnage : son niveau et sa barre d’expérience en tête, au-dessus de sa poupée et de ses stats', async () => {
      answer({ experience: { experience: 150, levelExperience: 100, nextLevelExperience: 300 } })
      const w = await sheet(CHARACTER, {}, 'Character')
      const xp = tabPanel(w).get('.character-xp')
      expect(tabPanel(w).element.firstElementChild).toBe(xp.element)
      expect(xp.findComponent({ name: 'ExperienceBar' }).props()).toEqual({
        level: 80,
        experience: 150,
        levelExperience: 100,
        nextLevelExperience: 300,
      })
      expect(xp.get('.xp-level').text()).toBe('Level 80')
      expect(xp.get('.xp-text').text()).toBe('Experience: 150 (25%)')
    })

    it('Personnage : ni niveau ni barre d’expérience sans expérience connue', async () => {
      answer()
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).find('.character-xp').exists()).toBe(false)
      expect(tabPanel(w).find('[role="progressbar"]').exists()).toBe(false)
    })

    it('Personnage et Mercenaire : chaque colonne de statistiques porte la classe de sa partie', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const parts = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => c.classes().filter((k) => k !== 'stats-column' && k !== 'panel'))
      expect(parts('character')).toEqual([['stats-main'], ['stats-resistances'], ['stats-others']])
      await openTab(w, 'Mercenary')
      expect(parts('mercenary')).toEqual([['stats-main'], ['stats-resistances'], ['stats-others']])
    })

    it('Personnage et Mercenaire : chaque colonne de statistiques est un panneau, titre à l’intérieur', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      /** titre de chaque colonne de statistiques, lu dans le premier enfant de son panneau */
      const panels = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => {
            const title = c.element.firstElementChild!
            return [c.classes('panel'), title.className, title.textContent]
          })
      expect(panels('character')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Other'],
      ])
      await openTab(w, 'Mercenary')
      expect(panels('mercenary')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Other'],
      ])
    })

    it('le jeu d’armes choisi sur la Vue globale est celui de l’onglet Personnage', async () => {
      answer()
      const w = await overview()
      overviewLayout(w).vm.$emit('update:weaponSet', 1)
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    })

    it('Mercenaire : sa carte, sa poupée et ses statistiques, puis dessous ses résistances et les autres', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
      const merc = wearer(w, 'mercenary')
      const children = [...merc.element.children]
      const card = merc.findComponent({ name: 'MercenaryCard' })
      expect(card.props('mercenary')).toEqual(INFO)
      expect(children.indexOf(card.element)).toBe(0)
      // les deux rangées de statistiques dans un bloc à la largeur de la plus large, que les auras ne dépassent pas
      const body = merc.get('.merc-body')
      expect(children.indexOf(body.element)).toBe(1)
      expect(rows(w, 'mercenary')).toEqual([
        ['doll', 'Statistics'],
        ['Resistances', 'Other'],
      ])
      expect(body.element.lastElementChild!.classList.contains('stats-row')).toBe(true)
      const doll = layoutPart(w, 'mercenary')
      expect(merc.get('.wearer-body').element.firstElementChild).toBe(doll.element)
      expect(doll.props()).toMatchObject({ name: 'Azula', items: [...ITEMS, MERC_ITEM], hasMercenary: true })
      expect(layoutPart(w, 'equipment')).toBeUndefined()
      expect(columns(w, 'mercenary')).toEqual([['Statistics'], ['Resistances'], ['Other']])
      expect(strength(w, 'mercenary', 'Statistics')).toEqual(['100', '130'])
      // sa défense et ses dégâts avec ses statistiques principales, seulement là ; chaque panneau montre sa partie
      const tables = (title: string) =>
        column(w, 'mercenary', title)
          .findAll('table')
          .map((t) => t.classes().join(' '))
      expect(tables('Statistics')).toEqual(['stats', 'stats combat'])
      expect(tables('Resistances')).toEqual(['resistances'])
      expect(tables('Other')).not.toContain('stats combat')
      const panels = w.findAllComponents({ name: 'StatsPanel' })
      expect(panels.map((p) => [p.props('only'), p.props('defense'), p.props('damage')])).toEqual([
        ['main', MERC.defense, MERC.damage],
        ['resistances', undefined, []],
        ['others', undefined, []],
      ])
      for (const p of panels)
        expect(p.props()).toMatchObject({
          base: MERC.base,
          equipped: MERC.equipped,
          sources: MERC.equippedSources,
        })
      expect(column(w, 'mercenary', 'Statistics').text()).not.toContain('points')
      expect(tabPanel(w).find('.group-title').exists()).toBe(false)
    })

    it('Mercenaire : les auras de ses objets sous la rangée de sa poupée et de ses stats ; un objet cliqué y est choisi', async () => {
      const auras = [
        {
          skill: 'Meditation',
          name: 'Meditation',
          element: null,
          level: 17,
          sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 17 }],
        },
      ]
      answer({ mercenaryStats: MERC, mercenary: { ...INFO, auras }, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      const merc = wearer(w, 'mercenary')
      const panel = merc.findComponent({ name: 'MercenaryAuras' })
      expect(panel.props('auras')).toEqual(auras)
      // sous les deux rangées de statistiques, dans le bloc à leur largeur : pas plus large qu'elles
      expect(rows(w, 'mercenary')).toEqual([['doll', 'Statistics'], ['Resistances', 'Other'], ['auras']])
      expect(merc.get('.stats-row').element.nextElementSibling).toBe(panel.element)
      expect(panel.element.parentElement).toBe(merc.get('.merc-body').element)
      expect(panel.get('.panel-title').text()).toBe('Auras')
      await panel.get('button.link').trigger('click')
      expect(currentTab(w)).toBe('Mercenary')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
    })

    describe('aura du mercenaire détaillée à droite', () => {
      /** Conviction d'Infinity, pour l'objet du mercenaire (« Insight » ici) */
      const CONVICTION = {
        skill: 'Conviction',
        name: 'Conviction',
        element: null,
        level: 12,
        sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 12 }],
      }
      const withAura = (mercenary: MercenaryInfo | null = { ...INFO, auras: [CONVICTION] }) =>
        answer({ mercenaryStats: MERC, mercenary, items: [...ITEMS, MERC_ITEM] })
      const auras = (w: W) => tabPanel(w).getComponent({ name: 'MercenaryAuras' })
      const detail = (w: W) => w.get('.preview').findComponent({ name: 'SkillDetails' })
      /** aura choisie dans le panneau des auras */
      const choose = async (w: W, skill: string | null) => {
        auras(w).vm.$emit('select', skill)
        await flushPromises()
      }

      it('une aura choisie est détaillée à droite, à la place de la fiche de l’objet choisi', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM)
        await flushPromises()
        expect(auras(w).props('selectedId')).toBeNull()
        await choose(w, 'Conviction')
        expect(auras(w).props('selectedId')).toBe('Conviction')
        expect(detail(w).props('skill')).toEqual(CONVICTION)
        expect(tooltipItem(w).exists()).toBe(false)
        // l'objet n'est plus choisi : la refermer invite à cliquer sur un objet
        expect(layoutPart(w, 'mercenary').props('selectedId')).toBeUndefined()
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(auras(w).props('selectedId')).toBeNull()
        expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
      })

      it('la choisir de nouveau revient à la colonne habituelle', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(true)
      })

      it('un objet choisi (poupée, lien du panneau ou du détail) remplace l’aura, onglet gardé', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        const picks: (() => void)[] = [
          () => layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM),
          () => auras(w).vm.$emit('pick', 'Insight'),
          () => detail(w).vm.$emit('pick', 'Insight'),
        ]
        for (const pick of picks) {
          await choose(w, 'Conviction')
          pick()
          await flushPromises()
          expect(currentTab(w)).toBe('Mercenary')
          expect(detail(w).exists()).toBe(false)
          expect(auras(w).props('selectedId')).toBeNull()
          expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
          expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
        }
      })

      it('le choix est oublié quand on change d’onglet ou de personnage', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await openTab(w, 'Character')
        expect(detail(w).exists()).toBe(false)
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
        await choose(w, 'Conviction')
        await w.setProps({ character: { ...WITH_MERC, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
      })

      it('suit la fiche relue ; une aura disparue, ou le mercenaire, rend la colonne habituelle', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        const raised = { ...CONVICTION, level: 15 }
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        withAura({ ...INFO, auras: [] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(true)
        withAura(null)
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(currentTab(w)).toBe('Mercenary')
        expect(detail(w).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(true)
      })
    })

    it('montre l’onglet du mercenaire dès qu’il a une poupée, des objets, des statistiques ou un nom', async () => {
      const merc = async (character: CharacterInfo, over: Answer) => {
        answer(over)
        const w = await sheet(character, {}, 'Mercenary')
        return {
          doll: layoutPart(w, 'mercenary') !== undefined,
          card: wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists(),
          stats: columns(w, 'mercenary').length,
        }
      }
      expect(await merc(WITH_MERC, {})).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { items: [...ITEMS, MERC_ITEM] })).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { mercenaryStats: MERC })).toEqual({ doll: true, card: false, stats: 3 })
      expect(await merc(CHARACTER, { mercenary: INFO })).toEqual({ doll: true, card: true, stats: 0 })
    })

    it('sélectionne et marque l’objet cliqué dans chaque poupée de la Vue globale', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await overview(WITH_MERC)
      overviewLayout(w).vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(overviewLayout(w).props('selectedId')).toBe('Insight')
      overviewLayout(w).vm.$emit('select', ITEMS[0])
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('et dans les poupées des onglets Personnage et Mercenaire', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('selectedId')).toBe('Insight')
      layoutPart(w, 'equipment').vm.$emit('select', ITEMS[0])
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
    })

    it('donne à chaque colonne le détail par source de ses valeurs, celui du jeu d’armes affiché', async () => {
      answer({ mercenaryStats: MERC })
      const w = await sheet(CHARACTER, {}, 'Character')
      const sources = () => w.findAllComponents({ name: 'StatsPanel' }).map((p) => p.props('sources'))
      expect(sources()).toEqual(Array(3).fill(STATS.equippedSources[0]))
      layoutPart(w, 'equipment').vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(sources()).toEqual(Array(3).fill(STATS.equippedSources[1]))
      await openTab(w, 'Mercenary')
      expect(sources()).toEqual(Array(3).fill(MERC.equippedSources))
    })

    it('donne aux poupées de chaque onglet les objets inutilisables du personnage et du mercenaire', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('unusable')).toEqual(STATS.unusableItems)
      expect(overviewLayout(w).props('mercenaryUnusable')).toEqual(['Insight'])
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('unusable')).toEqual(STATS.unusableItems)
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toEqual(['Insight'])
    })

    it('ne marque aucun objet du mercenaire sans ses statistiques, ni aucun objet sans fiche lue', async () => {
      answer()
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('mercenaryUnusable')).toBeUndefined()
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toBeUndefined()
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const failed = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(failed).props('unusable')).toBeUndefined()
    })

    it('donne au mercenaire seul sa défense et ses dégâts, dans ses statistiques principales', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const panels = () =>
        w.findAllComponents({ name: 'StatsPanel' }).map((p) => [p.props('defense'), p.props('damage')])
      expect(panels()).toEqual(Array(3).fill([undefined, []]))
      await openTab(w, 'Mercenary')
      expect(panels()).toEqual([[MERC.defense, MERC.damage], ...Array(2).fill([undefined, []])])
      expect(wearer(w, 'mercenary').get('table.combat tr:nth-child(2) td').text()).toBe('5–12')
    })

    it('en français', async () => {
      store.status = { language: 'fr' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Personnage')
      expect(rows(w)).toEqual([['doll', 'Statistiques'], ['Résistances', 'Autres']])
      await openTab(w, 'Mercenaire')
      expect(rows(w, 'mercenary')).toEqual([
        ['doll', 'Statistiques'],
        ['Résistances', 'Autres'],
      ])
    })

    it('pour une mule : ses statistiques et la carte de son mercenaire, sans poupée', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet({ ...WITH_MERC, name: 'MuleA' }, {}, 'Character')
      expect(rows(w)).toEqual([['Statistics'], ['Resistances', 'Other']])
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      await openTab(w, 'Mercenary')
      expect(wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists()).toBe(true)
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      expect(rows(w, 'mercenary')).toEqual([['Statistics'], ['Resistances', 'Other']])
    })

    it('n’en montre aucun pendant la lecture', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.find('.wearer').exists()).toBe(false)
    })
  })

  describe('place libre d’une mule', () => {
    it("n'est montrée que pour une mule", async () => {
      const w = await overview()
      expect(w.findComponent({ name: 'FreeSpacePanel' }).exists()).toBe(false)
    })

    it('dans la Vue globale, au-dessus des grilles qu’elle surligne aux emplacements survolés', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...CHARACTER, name: 'MuleA' })
      const panel = w.findComponent({ name: 'FreeSpacePanel' })
      expect(panel.element.parentElement).toBe(tabPanel(w).element)
      expect(panel.element.nextElementSibling).toBe(overviewLayout(w).element)
      expect(panel.props('items')).toEqual(ITEMS)
      const spots = [{ location: 'stash', x: 1, y: 2, width: 2, height: 3 }]
      panel.vm.$emit('highlight', spots)
      await flushPromises()
      expect(overviewLayout(w).props('highlight')).toEqual(spots)
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      for (const label of ['Character', 'Items']) {
        await openTab(w, label)
        expect(w.findComponent({ name: 'FreeSpacePanel' }).exists(), label).toBe(false)
      }
    })
  })

  describe('objet demandé par un autre écran', () => {
    it('sélectionne l’objet, déplie son groupe, efface le filtre et l’amène à l’écran', async () => {
      const drawer = document.createElement('div')
      drawer.className = 'drawer'
      document.body.appendChild(drawer)
      const w = await sheet(CHARACTER, { attach: drawer })
      await w.get('input.filter').setValue('Jah')
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      await flushPromises()
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('')
      expect(w.get('.list .item.sel').text()).toContain('potion')
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
      w.unmount()
      drawer.remove()
    })

    it("passe à l'onglet Objets pour le montrer dans la liste", async () => {
      const w = await overview()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
    })

    it("attend la lecture des objets d'un autre personnage pour le sélectionner", async () => {
      let resolve!: (v: unknown) => void
      const w = await sheet()
      vi.spyOn(api, 'character').mockReturnValue(new Promise((r) => (resolve = r)) as never)
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' }, focus: { itemId: 'Jah', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      resolve({ ...EMPTY_SHEET, items: [...ITEMS] })
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })

    it('ignore un objet absent et une demande déjà traitée', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'absent', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
      await w.setProps({ focus: null })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('un clic replie le groupe ouvert pour l’objet s’il est replié par défaut, sans retenir ce choix', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await groupButton(w, 'Belt').trigger('click')
      expect(listed(w)).not.toContain('potion')
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('un clic replie le groupe ouvert pour l’objet s’il était déplié, et le retient', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await groupButton(w, 'Horadric Cube').trigger('click')
      expect(listed(w)).not.toContain('Jah')
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['belt', 'cube'])
    })

    it("oublie les groupes ouverts de force en changeant de personnage", async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' } })
      await flushPromises()
      expect(listed(w)).not.toContain('potion')
    })
  })
})

describe('choix des objets à déplacer, sur la fiche du personnage', () => {
  /** objet de l'API, de son propriétaire */
  const owned = (id: string, name: string, location: string, ownerId = '/Azula') =>
    ({ ...full(name, location), id, ownerId }) as ItemRecord
  const AZULA_ITEMS = [
    owned('/Azula#1', 'Shako', 'equipped'),
    owned('/Azula#2', 'Insight', 'mercenary'),
    owned('/Azula#3', 'potion', 'belt'),
    owned('/Azula#4', 'Épée', 'inventory'),
    owned('/Azula#5', 'Anneau', 'stash'),
    owned('/Azula#6', 'Jah', 'cube'),
  ]
  const OTHER = { ...CHARACTER, id: '/Bob', name: 'Bob' }
  const BOB_ITEMS = [owned('/Bob#1', 'Lance', 'inventory', '/Bob')]

  beforeEach(() => {
    // tous les groupes dépliés, ceinture comprise
    localStorage.setItem('d2r.collapsedGroups', '[]')
    vi.spyOn(api, 'character').mockImplementation(async (_folder, name) =>
      ({ ...EMPTY_SHEET, items: name === 'Bob' ? BOB_ITEMS : AZULA_ITEMS }) as never,
    )
  })
  afterEach(() => {
    clearPicks()
    localStorage.clear()
  })

  /** fiche ouverte sur l'onglet Objets, celui de la liste */
  async function sheet(character: CharacterInfo = CHARACTER) {
    const w = mount(CharacterDetail, { props: { character, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }
  type W = Awaited<ReturnType<typeof sheet>>
  /** ligne de la liste qui montre l'objet de ce nom */
  const row = (w: W, name: string) => w.findAll('.list .row').find((r) => r.find('.item-text').text().startsWith(name))
  const box = (w: W, name: string) => row(w, name)?.find('input[type="checkbox"]')
  const bar = (w: W) => w.find('.move-selection')

  it('ne propose plus le tampon dans la barre de sélection', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    expect(bar(w).findAll('button').map((b) => b.text())).not.toContain('Put in the buffer')
  })

  it("place la barre de sélection sous la barre d'onglets, une seule fois, dans chaque onglet", async () => {
    const w = await sheet()
    await box(w, 'Épée')!.trigger('click')
    for (const label of ['Overview', 'Character', 'Items']) {
      await openTab(w, label)
      expect(w.findAll('.move-selection'), label).toHaveLength(1)
      expect(w.get('[role="tablist"]').element.nextElementSibling, label).toBe(bar(w).element)
      expect(bar(w).element.nextElementSibling, label).toBe(tabPanel(w).element)
    }
  })

  it("offre une case pour chaque objet qu'on peut déplacer, pas pour la ceinture", async () => {
    const w = await sheet()
    for (const name of ['Shako', 'Insight', 'Épée', 'Anneau', 'Jah']) {
      expect(box(w, name)?.exists(), name).toBe(true)
      expect(box(w, name)!.attributes('aria-label')).toBe('Select for moving')
    }
    expect(row(w, 'potion')?.exists()).toBe(true)
    expect(box(w, 'potion')!.exists()).toBe(false)
  })

  it("cocher une case choisit l'objet et le marque, sans changer l'objet affiché", async () => {
    const w = await sheet()
    expect(bar(w).exists()).toBe(false)
    expect(box(w, 'Épée')?.exists()).toBe(true)

    await box(w, 'Épée')!.trigger('click')

    expect(bar(w).exists()).toBe(true)
    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect(row(w, 'Épée')!.classes()).toContain('picked')
    expect(row(w, 'Jah')!.classes()).not.toContain('picked')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
    expect(w.find('.item.sel').exists()).toBe(false)
  })

  it('décocher la case retire l\'objet de la sélection', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Jah')!.trigger('click')
    expect(bar(w).find('.count').text()).toBe('2 items selected')

    await box(w, 'Épée')!.trigger('click')

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect(row(w, 'Épée')!.classes()).not.toContain('picked')
  })

  it("« Unselect all » décoche toutes les cases", async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Shako')!.trigger('click')

    await bar(w).get('button').trigger('click')

    expect(bar(w).exists()).toBe(false)
    expect(w.findAll('.list .row.picked')).toHaveLength(0)
    expect(w.findAll('.list input[type="checkbox"]').some((b) => (b.element as HTMLInputElement).checked)).toBe(false)
  })

  describe('cases montrées au survol', () => {
    const list = (w: W) => w.get('.list')

    it('garde chaque case en place et atteignable au clavier, avec les classes du survol', async () => {
      const w = await sheet()
      expect(box(w, 'Épée')?.exists()).toBe(true)
      expect(row(w, 'Épée')!.classes()).toContain('hover-check-host')
      expect(box(w, 'Épée')!.classes()).toContain('hover-check')
      expect(box(w, 'Épée')!.attributes('tabindex')).toBeUndefined()
      expect((box(w, 'Épée')!.element as HTMLInputElement).disabled).toBe(false)
    })

    it("montre toutes les cases dès qu'un objet de la liste est coché, plus quand aucun ne l'est", async () => {
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')

      await box(w, 'Épée')!.trigger('click')
      expect(list(w).classes()).toContain('checking')

      await box(w, 'Épée')!.trigger('click')
      expect(list(w).classes()).not.toContain('checking')
    })

    it("ne montre pas les cases pour un objet coché sur la fiche d'un autre personnage", async () => {
      togglePick(BOB_ITEMS[0])
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')
    })

    it("Ctrl+clic sur la ligne coche puis décoche l'objet, sans changer l'objet affiché", async () => {
      const w = await sheet()
      await row(w, 'Épée')!.get('button.item').trigger('click', { ctrlKey: true })

      expect(bar(w).find('.count').text()).toBe('1 item selected')
      expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)

      await row(w, 'Épée')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("Ctrl+clic sur un objet qu'on ne peut pas déplacer l'affiche, sans le choisir", async () => {
      const w = await sheet()
      await row(w, 'potion')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('potion')
    })

    it("un clic simple sur la ligne affiche l'objet, sans le choisir", async () => {
      const w = await sheet()
      await row(w, 'Épée')!.get('button.item').trigger('click')
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('Épée')
    })
  })

  it("garde la sélection en passant à un autre personnage, et l'y complète", async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')

    await w.setProps({ character: OTHER })
    await flushPromises()
    expect(bar(w).find('.count').text()).toBe('1 item selected')
    await openTab(w, 'Items')
    await box(w, 'Lance')!.trigger('click')
    expect(bar(w).find('.count').text()).toBe('2 items selected')

    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    await openTab(w, 'Items')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
    expect(bar(w).find('.count').text()).toBe('2 items selected')
  })

  it('garde la sélection après un rechargement où les objets choisis sont toujours là', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')

    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
  })

  it('garde la sélection après un rechargement où la potion choisie (onglet Transfert) est toujours là', async () => {
    const potion = owned('/Azula#7', 'Super Healing Potion', 'inventory')
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: AZULA_ITEMS, hiddenItems: [potion] } as never)
    togglePick(potion)

    const w = await sheet()

    expect(bar(w).find('.count').text()).toBe('1 item selected')
  })

  it('vide la sélection après un rechargement où un objet choisi a disparu', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Jah')!.trigger('click')

    vi.mocked(api.character).mockResolvedValue({
      items: AZULA_ITEMS.filter((r) => r.id !== '/Azula#6'),
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      stats: STATS,
      mercenaryStats: null,
    } as never)
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()

    expect(bar(w).exists()).toBe(false)
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(false)
  })

  it("marque d'un « ⧉ » orange, après son nom, l'objet à l'identifiant du jeu en double, et lui seul", async () => {
    const items = AZULA_ITEMS.map((r) => ({ ...r, duplicateId: r.id === '/Azula#4' }))
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
    const w = await sheet()
    expect(row(w, 'Épée')!.find('.item-text .duplicate-mark').exists()).toBe(true)
    expect(w.findAll('.list .duplicate-mark')).toHaveLength(1)
  })

  it("n'offre pas le tampon à un objet compact (rune, gemme…), mais garde sa case de choix", async () => {
    const items = AZULA_ITEMS.map((r) => ({ ...r, compact: r.id === '/Azula#6' }))
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
    const w = await sheet()
    expect(row(w, 'Jah')!.find('button.buffer-toggle').exists()).toBe(false)
    expect(row(w, 'Jah')!.find('input[type="checkbox"]').exists()).toBe(true)
    expect(row(w, 'Épée')!.find('button.buffer-toggle').exists()).toBe(true)
  })

  describe('tampon, depuis la ligne de chaque objet', () => {
    const toggle = (w: W, name: string) => row(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => row(w, name)?.find('.item-text .buffer-mark')

    it("offre un bouton pour chaque objet que le tampon accepte, pas pour la ceinture", async () => {
      const w = await sheet()
      for (const name of ['Shako', 'Insight', 'Épée', 'Anneau', 'Jah']) {
        expect(toggle(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.attributes('title'), name).toBe('Put in the buffer')
      }
      expect(row(w, 'potion')?.exists()).toBe(true)
      expect(toggle(w, 'potion')!.exists()).toBe(false)
    })

    it("met l'objet dans le tampon, le confirme et le marque à côté de son nom, sans changer l'objet affiché", async () => {
      const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
      const w = await sheet()
      expect(mark(w, 'Épée')?.exists()).toBe(false)

      await toggle(w, 'Épée')!.trigger('click')
      await flushPromises()

      expect(add).toHaveBeenCalledWith('/Azula#4')
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Épée put in the buffer']])
      expect(mark(w, 'Épée')!.attributes('title')).toBe('In the buffer')
      expect(toggle(w, 'Épée')!.attributes('title')).toBe('Remove from the buffer')
      expect(mark(w, 'Jah')!.exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("retire du tampon, par sa référence, l'objet qui y est", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#6', 'Jah')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await sheet()
      await toggle(w, 'Jah')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|/Azula#6')
      expect(mark(w, 'Jah')!.exists()).toBe(false)
    })

    it("lit le tampon à l'ouverture de la fiche, et le relit quand les sauvegardes changent", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#6', 'Jah')] }))
      const w = await sheet()
      expect(api.buffer).toHaveBeenCalledOnce()
      expect(mark(w, 'Jah')!.exists()).toBe(true)
      expect(mark(w, 'Épée')!.exists()).toBe(false)

      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
      store.revision++
      await flushPromises()
      expect(mark(w, 'Jah')!.exists()).toBe(false)
      expect(mark(w, 'Épée')!.exists()).toBe(true)
      w.unmount()
    })
  })

  describe('favoris, depuis la ligne de chaque objet', () => {
    /** objet d'une liste, porté par ces objets de la fiche */
    const entry = (id: string, ...copies: string[]) =>
      ({ id, copies: copies.map((c) => ({ id: c })) }) as unknown as FavouriteItem
    const LISTS = {
      lists: [
        { name: 'Build', entries: [entry('0000aaaa', '/Azula#4')] },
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
      const last = row(w, 'Épée')!.element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Épée').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Jah').find('.star').attributes('title')).toBe('In no favourite list')
    })

    it("marque d'une ★ dorée, après la marque du tampon, le nom d'un objet d'une liste, et lui seul", async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
      const w = await sheet()
      const mark = row(w, 'Épée')!.get('.item-text .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(row(w, 'Jah')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('les désactive sur un objet compact', async () => {
      const items = AZULA_ITEMS.map((r) => ({ ...r, compact: r.id === '/Azula#6' }))
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
      const w = await sheet()
      expect(buttons(w, 'Jah').find('.add').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Épée').find('.add').attributes('disabled')).toBeUndefined()
    })

    it("★ ouvre Transfert › Favoris sur les listes de l'objet", async () => {
      const w = await sheet()
      await buttons(w, 'Épée').find('.star').trigger('click')
      expect(store.openFavourites).toEqual({ itemId: '/Azula#4' })
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it("+ retire l'objet de la liste décochée, par l'identifiant du jeu de la liste", async () => {
      const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Épée').find('.add').trigger('click')
      await buttons(w, 'Épée').findAll('.menu input[type="checkbox"]')[0].setValue(false)
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('Build', '0000aaaa')
    })

    it("+ crée une liste et y ajoute l'objet", async () => {
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Jah').find('.add').trigger('click')
      await buttons(w, 'Jah').find('.menu .new').trigger('click')
      await buttons(w, 'Jah').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Jah').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', '/Azula#6')
    })
  })
})

describe("fiche d'un personnage d'une copie de sauvegarde, en lecture seule", () => {
  const BACKUP_ITEMS = [
    { ...full('Shako', 'equipped'), id: '/Azula#1' },
    { ...full('Épée', 'inventory'), id: '/Azula#4' },
  ] as ItemRecord[]

  beforeEach(() => {
    localStorage.setItem('d2r.collapsedGroups', '[]')
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
  })
  afterEach(() => {
    clearPicks()
    localStorage.clear()
  })

  /** fiche de la copie du 16 décembre 2026, ouverte sur l'onglet Objets */
  async function backupSheet(character: CharacterInfo = { ...CHARACTER, folder: 'old', archived: true }) {
    const w = mount(CharacterDetail, {
      props: { character, folders: [], backupDay: '20261216-ROTW' },
      global: { stubs: STUBS },
    })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }

  it('lit la fiche dans la copie de ce jour, jamais celle des sauvegardes', async () => {
    const w = await backupSheet()
    expect(api.backupCharacter).toHaveBeenCalledWith('20261216-ROTW', 'old', 'Azula')
    expect(api.character).not.toHaveBeenCalled()
    expect(w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())).toEqual(['Shako', 'Épée'])
  })

  it("n'offre ni restauration, ni déplacement, ni choix pour le déplacement, ni tampon, ni favoris", async () => {
    const w = await backupSheet()
    expect(w.find('header button.restore').exists()).toBe(false)
    expect(w.find('button.primary').exists()).toBe(false)
    expect(w.find('.actions button').exists()).toBe(false)
    expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
    expect(w.find('.list input.pick').exists()).toBe(false)
    expect(w.find('.list .pick').exists()).toBe(false)
    expect(w.find('.list button.buffer-toggle').exists()).toBe(false)
    expect(w.find('.list .favourite-buttons').exists()).toBe(false)
    expect(api.favourites).not.toHaveBeenCalled()
    // le filtre reste
    expect(w.find('.actions input.filter').exists()).toBe(true)
  })

  it('ignore sélection, tampon et favoris des sauvegardes, objets du même id compris, sans y toucher', async () => {
    // objets choisis et mis dans le tampon sur la fiche du personnage des sauvegardes, qui a le même id
    const live = (id: string) => ({ ...full('Épée', 'inventory'), id, ownerId: '/Azula' }) as ItemRecord
    togglePick(live('/Azula#4'))
    togglePick(live('/Azula#9'))
    moveBuffer.entries = [buffered('/Azula#4', 'Épée')]
    favourites.lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [live('/Azula#4')] }] }] as never
    const w = await backupSheet()
    expect(w.find('.move-selection').exists()).toBe(false)
    expect(w.find('.list .row.picked').exists()).toBe(false)
    expect(w.find('.list').classes()).not.toContain('checking')
    expect(w.find('.list .buffer-mark').exists()).toBe(false)
    expect(w.find('.list .favourite-mark').exists()).toBe(false)
    expect(api.buffer).not.toHaveBeenCalled()
    // la sélection des sauvegardes reste entière (/Azula#9 n'est pas dans la copie)
    expect(pickCount()).toBe(2)
  })

  const WITH_MERC_BACKUP = { ...CHARACTER, folder: 'old', archived: true, hasMercenary: true }

  it('met ses dispositions en lecture seule, celles de la fiche des sauvegardes non', async () => {
    const w = await backupSheet()
    await openTab(w, 'Overview')
    expect(overviewLayout(w).props('readOnly')).toBe(true)
    await openTab(w, 'Character')
    expect(layoutPart(w, 'equipment').props('readOnly')).toBe(true)
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    expect(overviewLayout(live).props('readOnly')).toBe(false)
    await openTab(live, 'Character')
    expect(layoutPart(live, 'equipment').props('readOnly')).toBe(false)
    const merc = await backupSheet(WITH_MERC_BACKUP)
    await openTab(merc, 'Mercenary')
    expect(layoutPart(merc, 'mercenary').props('readOnly')).toBe(true)
  })

  it("Ctrl+clic montre la fiche de l'objet sans le choisir pour le déplacement", async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click', { ctrlKey: true })
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.findComponent({ name: 'ItemSize' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(pickCount()).toBe(0)
  })

  it("ne montre pas l'encadré des listes de favoris de l'objet lu, que montre la fiche du personnage", async () => {
    const lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [{ id: '/Azula#4' }] }] }] as never
    vi.mocked(api.favourites).mockResolvedValue({ lists })
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
    favourites.lists = lists
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(live, 'Items')
    await live.findAll('.list .item')[1].trigger('click')
    expect(live.find('.item-favourite-lists').text()).toContain('Build')
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.find('.item-favourite-lists').exists()).toBe(false)
  })

  it("montre l'ensemble et les exemplaires de l'unique sans lien vers les personnages des sauvegardes", async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[0].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Shako' })
    for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel']) {
      expect(w.findComponent({ name }).props('item'), name).toMatchObject({ name: 'Shako' })
      expect(w.findComponent({ name }).props('readOnly'), name).toBe(true)
    }
  })
})
