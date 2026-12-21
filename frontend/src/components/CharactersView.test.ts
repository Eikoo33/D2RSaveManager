import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import {
  api,
  type CharacterInfo,
  type FolderInfo,
  type GameMode,
  type OccupiedCells,
  type Settings,
  type StashInfo,
  type Status,
} from '../api'
import { store } from '../store'
import { config } from '../config'
import CharactersView from './CharactersView.vue'
import FolderBadge from './FolderBadge.vue'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'
import CharacterDetail from './CharacterDetail.vue'
import MoveMenu from './MoveMenu.vue'
import SizeSelect from './SizeSelect.vue'
import StashDetail from './StashDetail.vue'
import GameModePicker from './GameModePicker.vue'
import { characterStats } from '../statValues.fixture'

// une vue restée montée réagirait aux changements de store (nouveau scan, navigation) des tests suivants
enableAutoUnmount(afterEach)

function character(name: string, over: Partial<CharacterInfo> = {}): CharacterInfo {
  return {
    id: `/${name}`,
    name,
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
    gold: 0,
    stashGold: 0,
    itemCount: 3,
    files: [],
    error: null,
    hasMercenary: false,
    hasCube: false,
    homonymFolders: [],
    ...over,
  } as CharacterInfo
}

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }
const FOLDERS: FolderInfo[] = [{ name: '', label: 'Saves', active: true, characterCount: 3, holdsOtherModes: false }]

beforeEach(() => {
  // mode affiché qui a des sauvegardes (le cas d'un mode vide est testé à part)
  store.status = { language: 'en', muleRegex: '', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.revision = 0
  store.navigate = null
  store.toasts.splice(0)
  vi.spyOn(api, 'folders').mockResolvedValue(FOLDERS)
  vi.spyOn(api, 'stashes').mockResolvedValue([])
  vi.spyOn(api, 'characters').mockResolvedValue([character('Azula'), character('Brutus'), character('Cyra')])
})

async function view() {
  const w = mount(CharactersView)
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof view>>

const button = (w: W, label: string) => w.findAll('.toolbar button').find((b) => b.text() === label)!
const checked = (w: W) =>
  w
    .findAll('article.card')
    .filter((a) => (a.get('input[type="checkbox"]').element as HTMLInputElement).checked)
    .map((a) => a.get('.name').text())

describe('sélection des personnages', () => {
  it('« Select all » coche toutes les cartes affichées, sans rien cocher avant', async () => {
    const w = await view()
    expect(checked(w)).toEqual([])
    expect(button(w, 'Unselect all').attributes('disabled')).toBeDefined()

    await button(w, 'Select all').trigger('click')

    expect(checked(w)).toEqual(['Azula', 'Brutus', 'Cyra'])
    expect(w.get('.selection-bar').text()).toContain('3')
    expect(button(w, 'Select all').attributes('disabled')).toBeDefined()
    expect(button(w, 'Unselect all').attributes('disabled')).toBeUndefined()
  })

  it.each([
    ['en', ['0 selected', '1 selected', '2 selected']],
    ['fr', ['0 sélectionné', '1 sélectionné', '2 sélectionnés']],
  ] as const)('accorde le nombre de personnages cochés en %s', async (language, texts) => {
    store.status = { ...store.status!, language }
    const w = await view()
    const shown = [w.get('.selection-bar > span').text()]
    for (const box of w.findAll('article.card input[type="checkbox"]').slice(0, 2)) {
      await box.trigger('click')
      shown.push(w.get('.selection-bar > span').text())
    }
    expect(shown).toEqual(texts)
  })

  it('les deux boutons de sélection restent ensemble dans le conteneur .select-actions de la barre', async () => {
    const w = await view()
    const actions = w.findAll('.toolbar .select-actions')
    expect(actions).toHaveLength(1)
    expect(actions[0].findAll('button').map((b) => b.text())).toEqual(['Select all', 'Unselect all'])
  })

  it('en français, les boutons de sélection sont « Tout cocher » et « Tout décocher »', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await view()
    expect(w.findAll('.select-actions button').map((b) => b.text())).toEqual(['Tout cocher', 'Tout décocher'])
  })

  it('les boutons de sélection sont encadrés (pas « ghost ») et portent une icône décorative', async () => {
    const w = await view()
    for (const b of w.findAll('.select-actions button')) {
      expect(b.classes()).not.toContain('ghost')
      expect(b.get('svg').attributes('aria-hidden')).toBe('true')
    }
  })

  it('« Select all » respecte le filtre de nom', async () => {
    const w = await view()
    await w.get('input[type="search"]').setValue('y')

    await button(w, 'Select all').trigger('click')

    expect(checked(w)).toEqual(['Cyra'])
    await w.get('input[type="search"]').setValue('')
    expect(checked(w)).toEqual(['Cyra'])
  })

  it('« Unselect all » vide la sélection', async () => {
    const w = await view()
    await w.findAll('article.card input[type="checkbox"]')[1].trigger('click')
    expect(checked(w)).toEqual(['Brutus'])
    expect(button(w, 'Select all').attributes('disabled')).toBeUndefined()

    await button(w, 'Unselect all').trigger('click')

    expect(checked(w)).toEqual([])
    expect(button(w, 'Unselect all').attributes('disabled')).toBeDefined()
  })

  it('« Select all » est désactivé quand aucune carte n’est affichée', async () => {
    vi.spyOn(api, 'characters').mockResolvedValue([])
    const w = await view()

    expect(button(w, 'Select all').attributes('disabled')).toBeDefined()
    expect(button(w, 'Unselect all').attributes('disabled')).toBeDefined()
  })

  it('la barre de sélection ne porte plus de bouton bascule', async () => {
    const w = await view()
    await button(w, 'Select all').trigger('click')

    expect(w.get('.selection-bar').text()).toContain('3 selected')
    expect(w.findAll('.selection-bar > button')).toHaveLength(0)
  })
})

describe('vue des coffres partagés', () => {
  it('pose la classe stash-view sur la mise en page en vue coffres, et seulement là', async () => {
    const w = await view()
    expect(w.get('.layout').classes()).not.toContain('stash-view')
    w.getComponent(FolderSidebar).vm.$emit('select', STASH_VIEW)
    await flushPromises()
    expect(w.get('.layout').classes()).toContain('stash-view')
  })
})

describe('cartes des coffres partagés', () => {
  function stash(over: Partial<StashInfo> = {}): StashInfo {
    return {
      id: '/SharedStashSoftCoreV2.d2i',
      name: 'Softcore',
      file: 'SharedStashSoftCoreV2.d2i',
      gameKind: 'expansion',
      hardcore: false,
      lastModified: 0,
      tabCount: 8,
      itemCount: 187,
      error: null,
      normalTabs: 5,
      materialsTab: true,
      gold: 0,
      runes: 0,
      gems: 0,
      materials: 0,
      uniques: 0,
      sets: 0,
      runewords: 0,
      ...over,
    }
  }
  async function stashCard(s: StashInfo) {
    vi.spyOn(api, 'stashes').mockResolvedValue([s])
    const w = await view()
    w.getComponent(FolderSidebar).vm.$emit('select', STASH_VIEW)
    await flushPromises()
    return w.get('article.card.stash')
  }

  it('affiche quantités et or en pastilles, uniques, sets et mots runiques en couleur de qualité', async () => {
    const card = await stashCard(
      stash({ runes: 1234, gems: 5, materials: 7, uniques: 12, sets: 3, runewords: 2, gold: 2500000 }),
    )
    const badges = card.findAll('.tags .badge')
    expect(badges.map((b) => b.text())).toEqual([
      'Runes: 1,234',
      'Gems: 5',
      'Materials: 7',
      'Uniques: 12',
      'Sets: 3',
      'Runewords: 2',
      'Gold: 2,500,000',
    ])
    expect(badges[3].classes()).toContain('q-unique')
    expect(badges[4].classes()).toContain('q-set')
    expect(badges[5].classes()).toContain('q-runeword')
  })

  it('n\'affiche aucune pastille pour une quantité nulle', async () => {
    const card = await stashCard(stash())
    expect(card.findAll('.tags .badge')).toHaveLength(0)
  })
})

const ARCHIVE: FolderInfo = { name: 'old', label: 'old', active: false, characterCount: 1, holdsOtherModes: false }
const STUBS = ['CharacterDetail', 'StashDetail', 'MoveMenu', 'SizeSelect']

function stashInfo(over: Partial<StashInfo> = {}): StashInfo {
  return {
    id: '/SharedStashSoftCoreV2.d2i',
    name: 'Softcore',
    file: 'SharedStashSoftCoreV2.d2i',
    gameKind: 'expansion',
    hardcore: false,
    lastModified: 0,
    tabCount: 3,
    itemCount: 10,
    error: null,
    normalTabs: 3,
    materialsTab: false,
    gold: 0,
    runes: 0,
    gems: 0,
    materials: 0,
    uniques: 0,
    sets: 0,
    runewords: 0,
    ...over,
  }
}

describe('onglet Characters', () => {
  async function page(attachTo?: HTMLElement) {
    const w = mount(CharactersView, { global: { stubs: STUBS }, attachTo })
    await flushPromises()
    return w
  }
  type P = Awaited<ReturnType<typeof page>>
  const text = (s: string) => s.replace(/\s+/g, ' ').trim()
  const names = (w: P) => w.findAll('article.card .name').map((n) => n.text())
  const card = (w: P, name: string) => w.findAll('article.card').find((a) => a.get('.name').text() === name)!
  const tags = (w: P, name: string) => card(w, name).findAll('.tags .badge').map((b) => text(b.text()))
  const empty = (w: P) => text(w.get('.grid-wrap .empty').text())
  const sidebar = (w: P) => w.getComponent(FolderSidebar)
  const select = async (w: P, entry: string) => {
    sidebar(w).vm.$emit('select', entry)
    await flushPromises()
  }
  const classSelect = (w: P) => w.get('.toolbar select[title="Filter by class"]')
  const sortSelect = (w: P) => w.get('.toolbar select[title="Sort"]')
  /** choisit une classe dans le filtre (valeur numérique : on passe par l'option, comme le navigateur) */
  const filterClass = async (w: P, classId: number) => {
    const el = classSelect(w).element as HTMLSelectElement
    el.selectedIndex = [...el.options].findIndex((o) => o.value === String(classId))
    await classSelect(w).trigger('change')
  }
  const characters = (list: CharacterInfo[]) => vi.spyOn(api, 'characters').mockImplementation(async () => [...list])
  const mules = () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
  }

  describe('chargement', () => {
    it('affiche « Loading… » et le titre par défaut tant que les listes ne sont pas lues', async () => {
      vi.spyOn(api, 'folders').mockReturnValue(new Promise(() => {}))
      const w = await page()
      expect(w.get('.toolbar h2').text()).toBe('Characters')
      expect(empty(w)).toBe('Loading…')
      expect(sidebar(w).props('kindCounts')).toBeNull()
    })

    it("affiche l'erreur de lecture", async () => {
      vi.spyOn(api, 'characters').mockRejectedValue(new Error('backend injoignable'))
      const w = await page()
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'backend injoignable']])
      expect(empty(w)).toBe('No character in this folder.')
    })

    it('titre le dossier actif par son libellé ; sans personnage, « No character in this folder. »', async () => {
      characters([])
      const w = await page()
      expect(w.get('.toolbar h2').text()).toBe('Saves')
      expect(w.find('.toolbar .badge.archived').exists()).toBe(false)
      expect(empty(w)).toBe('No character in this folder.')
    })

    it("un dossier d'archive est signalé invisible du jeu et invite à y glisser des personnages", async () => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([])
      const w = await page()
      await select(w, 'old')
      expect(w.get('.toolbar h2').text()).toBe('old')
      const badge = w.get('.toolbar').getComponent(FolderBadge)
      expect(badge.text()).toBe('hidden from the game')
      expect(badge.attributes('title')).toBe('The game does not see these characters')
      expect(empty(w)).toBe('No character in this folder. Drag characters here from “Active characters”.')
    })

    it('mode affiché sans aucune sauvegarde : le dit, dossier actif comme dossier d’archive', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [] }
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([])
      const w = await page()
      expect(empty(w)).toBe('No save in Reign of the Warlock, Hardcore.')
      await select(w, 'old')
      expect(empty(w)).toBe('No save in Reign of the Warlock, Hardcore. Drag characters here from “Active characters”.')
    })

    it('après un nouveau scan, garde la sélection et la fiche ouverte des personnages encore là', async () => {
      characters([character('Azula'), character('Brutus')])
      const w = await page()
      await w.findAll('article.card input[type="checkbox"]')[0].trigger('click')
      await w.findAll('article.card input[type="checkbox"]')[1].trigger('click')
      await card(w, 'Azula').trigger('click')
      characters([character('Azula', { level: 81 })])
      store.revision++
      await flushPromises()
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([{ folder: '', name: 'Azula' }])
      expect(w.getComponent(CharacterDetail).props('character')).toMatchObject({ name: 'Azula', level: 81 })

      characters([character('Brutus')])
      store.revision++
      await flushPromises()
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
      expect(w.findComponent(CharacterDetail).exists()).toBe(false)
    })

    it("ferme sans erreur la fiche d'un personnage absent du mode choisi par les sélecteurs de l'en-tête", async () => {
      const rotw = { gameKind: 'rotw', hardcore: false } as const
      const expansion = { gameKind: 'expansion', hardcore: false } as const
      store.status = { language: 'en', muleRegex: '', gameMode: rotw } as Status
      characters([character('Azula', { gameKind: 'rotw' })])
      const w = await page()
      // configuration gardée : mode non verrouillé, interface en anglais
      const settings = { language: 'en', gameModeLocked: false } as Settings
      config.settings = settings
      const picker = mount(GameModePicker)
      await flushPromises()
      await card(w, 'Azula').trigger('click')
      expect(w.findComponent(CharacterDetail).exists()).toBe(true)

      // le backend relit les sauvegardes du mode Expansion : Azula n'y est pas
      vi.spyOn(api, 'saveSettings').mockResolvedValue(settings)
      vi.spyOn(api, 'status').mockResolvedValue({ ...store.status, gameMode: expansion } as Status)
      characters([character('Cid', { gameKind: 'expansion' })])
      await picker.get('select.kind').setValue('expansion')
      await picker.get('button').trigger('click')
      await flushPromises()
      expect(names(w)).toEqual(['Cid'])
      expect(w.findComponent(CharacterDetail).exists()).toBe(false)
      expect(store.toasts).toEqual([])
    })

    it("revient au dossier actif quand le dossier affiché n'existe plus", async () => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([character('Azula'), character('Olga', { folder: 'old', archived: true })])
      const w = await page()
      await select(w, 'old')
      expect(names(w)).toEqual(['Olga'])
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS])
      store.revision++
      await flushPromises()
      expect(w.get('.toolbar h2').text()).toBe('Saves')
      expect(sidebar(w).props('selected')).toBe('')
    })
  })

  describe('cartes', () => {
    it('portent le portrait, le nom en couleur de la classe, la classe, le niveau, les badges et la date', async () => {
      characters([
        character('Azula', { classId: 0, className: 'Amazon', level: 90, hardcore: true, dead: true, lastModified: 1 }),
        character('Brutus', { classId: 4, className: 'Barbarian', ladder: true, gameVersion: 3, itemCount: 1 }),
        character('Cyra', { dead: true, error: 'fin de fichier' }),
        character('Zed', { classId: 9, className: '?' }),
      ])
      const w = await page()
      const img = card(w, 'Azula').get('img.avatar')
      expect(img.attributes('alt')).toBe('Amazon')
      expect(img.attributes('title')).toBe('Amazon')
      expect(img.attributes('src')).toContain('amazon')
      expect(img.attributes('style')).toContain('border-color: #d9b04e')
      expect(card(w, 'Azula').get('.name').attributes('style')).toContain('color: #d9b04e')
      expect(text(card(w, 'Azula').get('.muted').text())).toBe('Amazon · lvl 90')
      expect(card(w, 'Azula').get('.date').text()).not.toBe('')
      expect(card(w, 'Brutus').get('.date').text()).toBe('')

      expect(tags(w, 'Azula')).toEqual(['Dead', '3 items'])
      expect(tags(w, 'Brutus')).toEqual(['Ladder', 'RotW', '1 item'])
      expect(tags(w, 'Cyra')).toEqual(['⚠ partial read', '3 items'])
      expect(card(w, 'Cyra').get('.badge.warn').attributes('title')).toBe('fin de fichier')

      // classe inconnue : pas de portrait, un « ? » à la place de l'abréviation
      expect(card(w, 'Zed').find('img').exists()).toBe(false)
      expect(card(w, 'Zed').get('div.avatar').text()).toBe('?')
    })

    it("un clic ouvre la fiche du personnage, que son bouton ✕ referme ; la case à cocher ne l'ouvre pas", async () => {
      const w = await page()
      await card(w, 'Brutus').get('input[type="checkbox"]').trigger('click')
      expect(w.find('.drawer').exists()).toBe(false)
      expect(w.get('.layout').classes()).not.toContain('has-drawer')

      await card(w, 'Brutus').trigger('click')
      const detail = w.getComponent(CharacterDetail)
      expect(detail.props()).toEqual({ character: character('Brutus'), folders: FOLDERS, focus: null })
      expect(card(w, 'Brutus').classes()).toEqual(expect.arrayContaining(['selected', 'open']))
      expect(w.get('.layout').classes()).toContain('has-drawer')

      detail.vm.$emit('close')
      await flushPromises()
      expect(w.findComponent(CharacterDetail).exists()).toBe(false)
    })
  })

  describe('filtres et tri', () => {
    beforeEach(() => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([
        character('Élodie', { classId: 0, className: 'Amazon', level: 50, lastModified: 3 }),
        character('Azula', { classId: 1, className: 'Sorceress', level: 90, lastModified: 1 }),
        character('Brutus', { classId: 1, className: 'Sorceress', level: 90, lastModified: 2 }),
        character('Olga', { classId: 4, className: 'Barbarian', folder: 'old', archived: true }),
      ])
    })

    it('trie par nom, par niveau (puis nom) ou par date', async () => {
      const w = await page()
      expect(names(w)).toEqual(['Azula', 'Brutus', 'Élodie'])
      await sortSelect(w).setValue('level')
      expect(names(w)).toEqual(['Azula', 'Brutus', 'Élodie'])
      await sortSelect(w).setValue('date')
      expect(names(w)).toEqual(['Élodie', 'Brutus', 'Azula'])
    })

    it('filtre par nom sans tenir compte des accents ni de la casse', async () => {
      const w = await page()
      await w.get('input[type="search"]').setValue('  ELO ')
      expect(names(w)).toEqual(['Élodie'])
      await w.get('input[type="search"]').setValue('xyz')
      expect(empty(w)).toBe('No character matches.')
    })

    it('filtre par classe : toutes les classes des sauvegardes, comptées dans le dossier affiché', async () => {
      const w = await page()
      const options = classSelect(w).findAll('option')
      expect(options.map((o) => o.text())).toEqual(['All classes', 'Amazon (1)', 'Sorceress (2)', 'Barbarian (0)'])
      expect(classSelect(w).classes()).not.toContain('on')
      await card(w, 'Élodie').get('input[type="checkbox"]').trigger('click')

      await filterClass(w, 1)
      expect(names(w)).toEqual(['Azula', 'Brutus'])
      expect(classSelect(w).classes()).toContain('on')
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])

      await filterClass(w, 4)
      expect(empty(w)).toBe('No character matches.')

      await select(w, 'old')
      expect(classSelect(w).findAll('option').map((o) => o.text())).toEqual([
        'All classes',
        'Amazon (0)',
        'Sorceress (0)',
        'Barbarian (1)',
      ])
      expect(names(w)).toEqual(['Olga'])
    })

    it("dans un dossier d'archive, n'invite pas à glisser des personnages quand un filtre est posé", async () => {
      const w = await page()
      await select(w, 'old')
      await w.get('input[type="search"]').setValue('xyz')
      expect(empty(w)).toBe('No character matches.')
      await w.get('input[type="search"]').setValue('')
      await filterClass(w, 1)
      expect(empty(w)).toBe('No character matches.')
    })

    it("changer de dossier vide la sélection et ferme la fiche", async () => {
      const w = await page()
      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      await card(w, 'Azula').trigger('click')
      await select(w, 'old')
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
      expect(w.find('.drawer').exists()).toBe(false)
    })
  })

  describe('sélection', () => {
    it('Maj-clic coche la plage depuis la dernière case cliquée, dans les deux sens', async () => {
      characters(['A', 'B', 'C', 'D', 'E'].map((n) => character(n)))
      const w = await page()
      const box = (n: string) => card(w, n).get('input[type="checkbox"]')
      await box('B').trigger('click')
      await box('D').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['B', 'C', 'D'])
      await box('A').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['A', 'B', 'C', 'D'])
      // Maj-clic sur la case cliquée en dernier : simple bascule
      await box('A').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['B', 'C', 'D'])
      expect(w.get('.selection-bar').classes()).toContain('show')
    })

    it('les cases apparaissent au survol de leur carte, et toutes dès que la sélection est non vide', async () => {
      const w = await page()
      const cards = w.findAll('article.card')
      expect(cards.every((a) => a.classes('hover-check-host'))).toBe(true)
      expect(cards.every((a) => a.get('label.check').classes('hover-check'))).toBe(true)
      expect(w.get('.grid-wrap').classes()).not.toContain('checking')
      await card(w, 'Brutus').get('input[type="checkbox"]').trigger('click')
      expect(w.get('.grid-wrap').classes()).toContain('checking')
      await button(w, 'Unselect all').trigger('click')
      expect(w.get('.grid-wrap').classes()).not.toContain('checking')
    })

    it('Ctrl-clic sur une carte la coche ou la décoche sans ouvrir sa fiche ; un clic simple ouvre la fiche', async () => {
      const w = await page()
      await card(w, 'Brutus').trigger('click', { ctrlKey: true })
      expect(checked(w)).toEqual(['Brutus'])
      expect(w.find('.drawer').exists()).toBe(false)
      await card(w, 'Brutus').trigger('click', { ctrlKey: true })
      expect(checked(w)).toEqual([])
      expect(w.find('.drawer').exists()).toBe(false)
      await card(w, 'Azula').trigger('click')
      expect(checked(w)).toEqual([])
      expect(w.find('.drawer').exists()).toBe(true)
    })

    it('Maj-clic sur le corps de la carte étend la plage comme sur la case, sans ouvrir la fiche', async () => {
      characters(['A', 'B', 'C', 'D'].map((n) => character(n)))
      const w = await page()
      await card(w, 'A').trigger('click', { ctrlKey: true })
      await card(w, 'C').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['A', 'B', 'C'])
      expect(w.find('.drawer').exists()).toBe(false)
    })

    it('la barre de sélection déplace les personnages cochés, puis vide la sélection', async () => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      const w = await page()
      expect(w.get('.selection-bar').classes()).not.toContain('show')
      await card(w, 'Cyra').get('input[type="checkbox"]').trigger('click')
      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      const menu = w.getComponent(MoveMenu)
      expect(menu.props()).toMatchObject({
        refs: [
          { folder: '', name: 'Azula' },
          { folder: '', name: 'Cyra' },
        ],
        folders: [...FOLDERS, ARCHIVE],
      })
      menu.vm.$emit('moved')
      await flushPromises()
      expect(checked(w)).toEqual([])
    })
  })

  describe('glisser-déposer', () => {
    function dataTransfer() {
      const data: Record<string, string> = {}
      return { data, effectAllowed: 'none', setData: (k: string, v: string) => (data[k] = v) }
    }

    it("glisse le personnage saisi, ou toute la sélection s'il en fait partie", async () => {
      const w = await page()
      let dt = dataTransfer()
      await card(w, 'Brutus').trigger('dragstart', { dataTransfer: dt })
      expect(dt.data).toEqual({
        'application/x-d2r-characters': JSON.stringify([{ folder: '', name: 'Brutus' }]),
        'text/plain': 'Brutus',
      })
      expect(dt.effectAllowed).toBe('move')

      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      await card(w, 'Cyra').get('input[type="checkbox"]').trigger('click')
      dt = dataTransfer()
      await card(w, 'Cyra').trigger('dragstart', { dataTransfer: dt })
      expect(dt.data).toEqual({
        'application/x-d2r-characters': JSON.stringify([
          { folder: '', name: 'Azula' },
          { folder: '', name: 'Cyra' },
        ]),
        'text/plain': 'Azula, Cyra',
      })
    })
  })

  describe('personnages joués et mules', () => {
    beforeEach(() => {
      mules()
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([
        character('Azula'),
        character('MuleOne'),
        character('Brutus'),
        character('MuleOld', { folder: 'old', archived: true }),
        character('Olga', { folder: 'old', archived: true }),
      ])
    })
    const sectionTitles = (w: P) => w.findAll('main .section-title').map((h) => text(h.text()))

    it('le dossier actif sépare les personnages joués des mules ; badge Mule', async () => {
      const w = await page()
      expect(sectionTitles(w)).toEqual(['Played characters (2)', 'Mules (1)'])
      expect(names(w)).toEqual(['Azula', 'Brutus', 'MuleOne'])
      expect(tags(w, 'MuleOne')).toEqual(['Mule', '3 items'])
      expect(sidebar(w).props('kindCounts')).toEqual({ played: 2, mules: 1 })
      expect(sidebar(w).props('selected')).toBe('')
    })

    it('sans mule, seule la section des personnages joués est affichée', async () => {
      characters([character('Azula')])
      const w = await page()
      expect(sectionTitles(w)).toEqual(['Played characters (1)'])
    })

    it("un dossier d'archive reste une seule liste", async () => {
      const w = await page()
      await select(w, 'old')
      expect(sectionTitles(w)).toEqual([])
      expect(names(w)).toEqual(['MuleOld', 'Olga'])
    })

    it('sans motif de mules, une seule liste et pas de compteurs pour le menu', async () => {
      store.status = { language: 'en', muleRegex: '' } as Status
      const w = await page()
      expect(sectionTitles(w)).toEqual([])
      expect(sidebar(w).props('kindCounts')).toBeNull()
    })

    it('les vues « Played characters » et « Mules » filtrent le dossier actif, sans titre de section', async () => {
      const w = await page()
      await select(w, 'old')
      await select(w, PLAYED_VIEW)
      expect(w.get('.toolbar h2').text()).toBe('Played characters')
      expect(sidebar(w).props('selected')).toBe(PLAYED_VIEW)
      expect(sectionTitles(w)).toEqual([])
      expect(names(w)).toEqual(['Azula', 'Brutus'])

      await select(w, MULES_VIEW)
      expect(w.get('.toolbar h2').text()).toBe('Mules')
      expect(sidebar(w).props('selected')).toBe(MULES_VIEW)
      expect(names(w)).toEqual(['MuleOne'])

      await select(w, '')
      expect(w.get('.toolbar h2').text()).toBe('Saves')
      expect(sectionTitles(w)).toEqual(['Played characters (2)', 'Mules (1)'])
    })

    it('une vue sans personnage affiche « No character matches. »', async () => {
      characters([character('Azula')])
      const w = await page()
      await select(w, MULES_VIEW)
      expect(empty(w)).toBe('No character matches.')
    })

    it('changer de vue vide la sélection', async () => {
      const w = await page()
      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      await select(w, PLAYED_VIEW)
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
    })
  })

  describe('place libre sur les mules', () => {
    /** cases cachées : inventaire plein, coffre plein sauf un trou de `holes` emplacements 2×2 dans le bas */
    function fullBut(holes: number): OccupiedCells[] {
      return [
        { location: 'inventory', x: 0, y: 0, width: 10, height: 4 },
        { location: 'stash', x: 0, y: 0, width: 10, height: 8 },
        { location: 'stash', x: 2 * holes, y: 8, width: 10 - 2 * holes, height: 2 },
      ]
    }
    const HOLES: Record<string, number> = { MuleA: 1, MuleB: 3, MuleC: 0, MuleD: 3 }
    let detail: MockInstance<typeof api.character>

    beforeEach(() => {
      mules()
      characters([
        character('Azula'),
        character('MuleA'),
        character('MuleB'),
        character('MuleC'),
        character('MuleD', { classId: 4, className: 'Barbarian' }),
      ])
      detail = vi.spyOn(api, 'character').mockImplementation(async (_folder, name) => ({
        character: character(name),
        items: [],
        hiddenCells: fullBut(HOLES[name]),
        hiddenItems: [],
        inventoryCarryConflicts: [],
        stats: characterStats(),
        mercenaryStats: null,
        mercenary: null,
        experience: null,
        quests: [],
        skills: { trees: [], itemSkills: [], bonuses: [[], []] },
      }))
    })
    const size = async (w: P, value: string) => {
      w.getComponent(SizeSelect).vm.$emit('update:modelValue', value)
      await flushPromises()
    }

    it("montre les mules où la taille tient encore, les plus libres d'abord, avec leur nombre de places", async () => {
      const w = await page()
      expect(w.getComponent(SizeSelect).props('modelValue')).toBe('')
      expect(detail).not.toHaveBeenCalled()

      await size(w, '2x2')
      expect(detail.mock.calls).toEqual([
        ['', 'MuleA'],
        ['', 'MuleB'],
        ['', 'MuleC'],
        ['', 'MuleD'],
      ])
      expect(names(w)).toEqual(['MuleB', 'MuleD', 'MuleA'])
      expect(sortSelect(w).attributes('disabled')).toBeDefined()
      const badge = card(w, 'MuleB').get('.badge.space')
      expect(text(badge.text())).toBe('3 free spots')
      expect(badge.attributes('title')).toBe('3 more 2×2 items fit (inventory and personal stash)')
      expect(badge.findAll('.shape .cell')).toHaveLength(4)
      expect(badge.get('.shape').attributes('style')).toBe('--w: 2; --h: 2;')
      const one = card(w, 'MuleA').get('.badge.space')
      expect(text(one.text())).toBe('1 free spot')
      expect(one.attributes('title')).toBe('1 more 2×2 item fits (inventory and personal stash)')
      store.status = { ...store.status!, language: 'fr' }
      await flushPromises()
      expect(text(one.text())).toBe('1 place libre')
      expect(one.attributes('title')).toBe('On peut encore y ranger 1 objet 2×2 (inventaire et coffre personnel)')
    })

    it('affiche « Loading… » pendant la lecture des fiches', async () => {
      detail.mockReturnValue(new Promise(() => {}))
      const w = await page()
      await size(w, '2x2')
      expect(empty(w)).toBe('Loading…')
    })

    it("signale qu'aucune mule n'a de place", async () => {
      const w = await page()
      await size(w, '2x4')
      expect(empty(w)).toBe('No mule has room for a 2×4 item.')
    })

    it("garde les fiches lues jusqu'au prochain scan", async () => {
      const w = await page()
      await size(w, '2x2')
      await size(w, '1x1')
      expect(detail).toHaveBeenCalledTimes(4)
      expect(text(card(w, 'MuleA').get('.badge.space').text())).toBe('4 free spots')
      store.revision++
      await flushPromises()
      expect(detail).toHaveBeenCalledTimes(8)
    })

    it('ne lit que les mules de la classe filtrée', async () => {
      const w = await page()
      await filterClass(w, 4)
      await size(w, '2x2')
      expect(detail.mock.calls).toEqual([['', 'MuleD']])
      expect(names(w)).toEqual(['MuleD'])
    })

    it("affiche l'erreur de lecture d'une fiche", async () => {
      detail.mockRejectedValue(new Error('fiche illisible'))
      const w = await page()
      await size(w, '2x2')
      expect(store.toasts.map((t) => t.text)).toEqual(['fiche illisible'])
      expect(empty(w)).toBe('No mule has room for a 2×2 item.')
    })

    it("s'arrête dans la vue des personnages joués, et n'est pas proposée sans mule", async () => {
      const w = await page()
      await size(w, '2x2')
      await select(w, PLAYED_VIEW)
      expect(w.findComponent(SizeSelect).exists()).toBe(false)
      expect(names(w)).toEqual(['Azula'])
      await select(w, MULES_VIEW)
      expect(w.getComponent(SizeSelect).props('modelValue')).toBe('')

      characters([character('Azula')])
      store.revision++
      await flushPromises()
      expect(w.findComponent(SizeSelect).exists()).toBe(false)
    })
  })

  describe('coffres partagés', () => {
    it('affiche « Loading… » puis « No shared stash found. »', async () => {
      vi.spyOn(api, 'folders').mockReturnValue(new Promise(() => {}))
      let w = await page()
      await select(w, STASH_VIEW)
      expect(w.get('.toolbar h2').text()).toBe('Shared stash')
      expect(empty(w)).toBe('Loading…')
      w.unmount()

      vi.spyOn(api, 'folders').mockResolvedValue(FOLDERS)
      w = await page()
      await select(w, STASH_VIEW)
      expect(empty(w)).toBe('No shared stash found.')
    })

    it('mode affiché sans aucune sauvegarde : le dit en nommant le mode', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'expansion', hardcore: true }, gameModes: [] }
      const w = await page()
      await select(w, STASH_VIEW)
      expect(empty(w)).toBe('No save in Expansion, Hardcore.')
    })

    it('liste les coffres par nom, avec leurs badges, sans badge de dossier', async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([
        stashInfo({ id: '/z', name: 'Zeta', tabCount: 1, itemCount: 1 }),
        stashInfo({ id: '/h', name: 'Hardcore', error: 'tronqué', lastModified: 1 }),
        stashInfo({ id: '/s', name: 'Softcore' }),
        stashInfo({ id: '/a', name: 'Alpha' }),
        stashInfo({ id: '/c', name: 'Classic' }),
      ])
      const w = await page()
      expect(sidebar(w).props('stashCount')).toBe(5)
      await select(w, STASH_VIEW)
      expect(names(w)).toEqual(['Alpha', 'Classic', 'Hardcore', 'Softcore', 'Zeta'])
      expect(tags(w, 'Hardcore')).toEqual(['⚠ partial read'])
      expect(card(w, 'Hardcore').get('.badge.warn').attributes('title')).toBe('tronqué')
      expect(tags(w, 'Zeta')).toEqual([])
      expect(w.get('.grid-wrap').findComponent(FolderBadge).exists()).toBe(false)
      expect(text(card(w, 'Softcore').get('.muted').text())).toBe('3 tabs · 10 items')
      expect(text(card(w, 'Zeta').get('.muted').text())).toBe('1 tab · 1 item')
      expect(card(w, 'Hardcore').get('.date').text()).not.toBe('')
      expect(w.find('.grid-wrap .empty').exists()).toBe(false)
    })

    it("un clic ouvre la fiche du coffre, que son bouton ✕ referme ; elle suit le coffre après un scan", async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      const w = await page()
      await select(w, STASH_VIEW)
      await card(w, 'Softcore').trigger('click')
      expect(w.getComponent(StashDetail).props()).toEqual({ stash: stashInfo(), focus: null })
      expect(card(w, 'Softcore').classes()).toContain('open')
      expect(w.get('.layout').classes()).toEqual(expect.arrayContaining(['has-drawer', 'stash-view']))

      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo({ itemCount: 11 })])
      store.revision++
      await flushPromises()
      expect(w.getComponent(StashDetail).props('stash')).toMatchObject({ itemCount: 11 })

      w.getComponent(StashDetail).vm.$emit('close')
      await flushPromises()
      expect(w.find('.drawer').exists()).toBe(false)
      expect(card(w, 'Softcore').classes()).not.toContain('open')
    })

    it('ferme la fiche du coffre disparu après un scan', async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      const w = await page()
      await select(w, STASH_VIEW)
      await card(w, 'Softcore').trigger('click')
      vi.spyOn(api, 'stashes').mockResolvedValue([])
      store.revision++
      await flushPromises()
      expect(w.find('.drawer').exists()).toBe(false)
      expect(sidebar(w).props('selected')).toBe(STASH_VIEW)
    })
  })

  describe('navigation depuis un autre écran', () => {
    beforeEach(() => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      characters([character('Azula'), character('Olga', { folder: 'old', archived: true })])
    })

    it("ouvre la fiche d'un personnage dans son dossier, filtres effacés, sur l'objet demandé", async () => {
      Element.prototype.scrollIntoView = vi.fn()
      const w = await page(document.body)
      await w.get('input[type="search"]').setValue('zzz')
      await filterClass(w, 1)
      await select(w, MULES_VIEW)
      store.navigate = { kind: 'character', id: '/Olga', itemId: 'i1' }
      await flushPromises()
      expect(store.navigate).toBeNull()
      expect(sidebar(w).props('selected')).toBe('old')
      expect((w.get('input[type="search"]').element as HTMLInputElement).value).toBe('')
      expect(names(w)).toEqual(['Olga'])
      expect(w.getComponent(CharacterDetail).props()).toMatchObject({
        character: { name: 'Olga' },
        focus: { itemId: 'i1', seq: expect.any(Number) },
      })
      expect(Element.prototype.scrollIntoView).toHaveBeenCalledWith({ block: 'nearest' })
      expect(vi.mocked(Element.prototype.scrollIntoView).mock.contexts[0]).toBe(card(w, 'Olga').element)
    })

    it("ouvre la fiche d'un coffre partagé, sans objet à sélectionner", async () => {
      const w = await page()
      store.navigate = { kind: 'stash', id: '/SharedStashSoftCoreV2.d2i' }
      await flushPromises()
      expect(sidebar(w).props('selected')).toBe(STASH_VIEW)
      expect(w.getComponent(StashDetail).props()).toEqual({ stash: stashInfo(), focus: null })
    })

    it("attend la fin du chargement des listes", async () => {
      let resolve!: (v: FolderInfo[]) => void
      vi.spyOn(api, 'folders').mockReturnValue(new Promise((r) => (resolve = r)))
      store.navigate = { kind: 'character', id: '/Azula' }
      const w = await page()
      expect(store.navigate).not.toBeNull()
      resolve(FOLDERS)
      await flushPromises()
      expect(store.navigate).toBeNull()
      expect(w.getComponent(CharacterDetail).props('character')).toMatchObject({ name: 'Azula' })
    })

    it('ignore une fiche introuvable', async () => {
      const w = await page()
      store.navigate = { kind: 'character', id: '/Inconnu' }
      await flushPromises()
      store.navigate = { kind: 'stash', id: '/inconnu.d2i' }
      await flushPromises()
      expect(store.navigate).toBeNull()
      expect(w.find('.drawer').exists()).toBe(false)
      expect(sidebar(w).props('selected')).toBe('')
    })

    it('une seconde navigation vers le même objet relance sa sélection', async () => {
      const w = await page()
      store.navigate = { kind: 'character', id: '/Azula', itemId: 'i1' }
      await flushPromises()
      const first = w.getComponent(CharacterDetail).props('focus')!.seq
      store.navigate = { kind: 'character', id: '/Azula', itemId: 'i1' }
      await flushPromises()
      expect(w.getComponent(CharacterDetail).props('focus')).toEqual({ itemId: 'i1', seq: first + 1 })
    })
  })
})

describe("pastilles d'état des cartes de personnage", () => {
  const tags = (w: W) => w.get('article.card').findAll('.tags .badge')

  beforeEach(() => {
    vi.mocked(api.characters).mockResolvedValue([character('Azula', { hardcore: true, ladder: true, gameVersion: 3 })])
  })

  it('en anglais, le bandeau « Hardcore », « Ladder » et « RotW » avec le nom complet en info-bulle', async () => {
    const w = await view()
    expect(w.get('article.card .hc-banner').attributes('aria-label')).toBe('Hardcore')
    expect(tags(w).map((b) => b.text())).toEqual(['Ladder', 'RotW', '3 items'])
    expect(tags(w)[1].attributes('title')).toBe('Reign of the Warlock')
  })

  it('en français, les termes du jeu « Extrême » et « Tournoi » ; RotW reste un nom propre', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await view()
    expect(w.get('article.card .hc-banner').attributes('aria-label')).toBe('Extrême')
    expect(tags(w).map((b) => b.text())).toEqual(['Tournoi', 'RotW', '3 objets'])
    expect(tags(w)[1].attributes('title')).toBe('Reign of the Warlock')
  })
})
