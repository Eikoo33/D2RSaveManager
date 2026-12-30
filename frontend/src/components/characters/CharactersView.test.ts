/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
import { defineComponent, h, KeepAlive, nextTick, ref } from 'vue'
import {
  api,
  type CharacterInfo,
  type FolderInfo,
  type GameMode,
  type ItemRecord,
  type OccupiedCells,
  type Settings,
  type StashInfo,
  type Status,
} from '../../api'
import { store } from '../../store'
import { config } from '../../config'
import { views } from '../../views'
import CharactersView from './CharactersView.vue'
import CharacterCard from './CharacterCard.vue'
import CharacterRow from '../common/owner/CharacterRow.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'
import FolderSidebar, { MULES_VIEW, PLAYED_VIEW, STASH_VIEW } from './FolderSidebar.vue'
import CharacterDetail from '../character-sheet/CharacterDetail.vue'
import MoveMenu from '../common/owner/MoveMenu.vue'
import SizeSelect from './SizeSelect.vue'
import StashDetail from '../stash/StashDetail.vue'
import GameModePicker from '../shell/GameModePicker.vue'
import { breakdown, characterStats } from '../../statValues.fixture'
import { EMPTY_SHEET, full, openTab, resetSheet } from '../../characterSheet.fixture'
import { confirmDialog, dialog } from '../../dialogs'
import { clearPicks, togglePick } from '../../selection'
import DialogHost from '../common/DialogHost.vue'

// a view left mounted would react to the store changes (new scan, navigation) of the next tests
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
  // mode shown that has saves (an empty mode is tested apart)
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

/** a character of the list: a card, or a row beside an open sheet */
const ENTRY = 'article:is(.card, .character-row)'
const button = (w: W, label: string) => w.findAll('.toolbar button').find((b) => b.text() === label)!
const checked = (w: W) =>
  w
    .findAll(ENTRY)
    .filter((a) => (a.get('input[type="checkbox"]').element as HTMLInputElement).checked)
    .map((a) => a.get('.name').text())

describe('selection of the characters', () => {
  it('"Select all" ticks every card shown, with nothing ticked before', async () => {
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
  ] as const)('agrees the number of ticked characters in %s', async (language, texts) => {
    store.status = { ...store.status!, language }
    const w = await view()
    const shown = [w.get('.selection-bar > span').text()]
    for (const box of w.findAll('article.card input[type="checkbox"]').slice(0, 2)) {
      await box.trigger('click')
      shown.push(w.get('.selection-bar > span').text())
    }
    expect(shown).toEqual(texts)
  })

  it('the two selection buttons stay together in the .select-actions container of the bar', async () => {
    const w = await view()
    const actions = w.findAll('.toolbar .select-actions')
    expect(actions).toHaveLength(1)
    expect(actions[0].findAll('button').map((b) => b.text())).toEqual(['Select all', 'Unselect all'])
  })

  it('in French, the selection buttons are « Tout cocher » and « Tout décocher »', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await view()
    expect(w.findAll('.select-actions button').map((b) => b.text())).toEqual(['Tout cocher', 'Tout décocher'])
  })

  it('the selection buttons are framed (not "ghost") and carry a decorative icon', async () => {
    const w = await view()
    for (const b of w.findAll('.select-actions button')) {
      expect(b.classes()).not.toContain('ghost')
      expect(b.get('svg').attributes('aria-hidden')).toBe('true')
    }
  })

  it('"Select all" follows the name filter', async () => {
    const w = await view()
    await w.get('input[type="search"]').setValue('y')

    await button(w, 'Select all').trigger('click')

    expect(checked(w)).toEqual(['Cyra'])
    await w.get('input[type="search"]').setValue('')
    expect(checked(w)).toEqual(['Cyra'])
  })

  it('"Unselect all" empties the selection', async () => {
    const w = await view()
    await w.findAll('article.card input[type="checkbox"]')[1].trigger('click')
    expect(checked(w)).toEqual(['Brutus'])
    expect(button(w, 'Select all').attributes('disabled')).toBeUndefined()

    await button(w, 'Unselect all').trigger('click')

    expect(checked(w)).toEqual([])
    expect(button(w, 'Unselect all').attributes('disabled')).toBeDefined()
  })

  it('"Select all" is disabled when no card is shown', async () => {
    vi.spyOn(api, 'characters').mockResolvedValue([])
    const w = await view()

    expect(button(w, 'Select all').attributes('disabled')).toBeDefined()
    expect(button(w, 'Unselect all').attributes('disabled')).toBeDefined()
  })

  it('the selection bar has no toggle button any more', async () => {
    const w = await view()
    await button(w, 'Select all').trigger('click')

    expect(w.get('.selection-bar').text()).toContain('3 selected')
    expect(w.findAll('.selection-bar > button')).toHaveLength(0)
  })
})

const ARCHIVE: FolderInfo = { name: 'old', label: 'old', active: false, characterCount: 1, holdsOtherModes: false }
/** the sheet, in place of the one loaded on demand: a stub made by the test tool would not have its props */
const SheetStub = defineComponent({
  name: 'CharacterDetail',
  props: ['character', 'folders', 'focus'],
  emits: ['close'],
  setup: () => () => h('div'),
})
const STUBS = { CharacterDetail: SheetStub, StashDetail: true, MoveMenu: true, SizeSelect: true }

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

describe('Characters tab', () => {
  async function page(attachTo?: HTMLElement) {
    const w = mount(CharactersView, { global: { stubs: STUBS }, attachTo })
    await flushPromises()
    return w
  }
  type P = Awaited<ReturnType<typeof page>>
  const text = (s: string) => s.replace(/\s+/g, ' ').trim()
  const names = (w: P) => w.findAll(`${ENTRY} .name`).map((n) => n.text())
  const card = (w: P, name: string) => w.findAll(ENTRY).find((a) => a.get('.name').text() === name)!
  const tags = (w: P, name: string) => card(w, name).findAll('.tags .badge').map((b) => text(b.text()))
  const empty = (w: P) => text(w.get('.grid-wrap .empty').text())
  const sidebar = (w: P) => w.getComponent(FolderSidebar)
  const select = async (w: P, entry: string) => {
    sidebar(w).vm.$emit('select', entry)
    await flushPromises()
  }
  const classSelect = (w: P) => w.get('.toolbar select[title="Filter by class"]')
  const sortSelect = (w: P) => w.get('.toolbar select[title="Sort"]')
  /** chooses a class in the filter (numeric value: through the option, like the browser) */
  const filterClass = async (w: P, classId: number) => {
    const el = classSelect(w).element as HTMLSelectElement
    el.selectedIndex = [...el.options].findIndex((o) => o.value === String(classId))
    await classSelect(w).trigger('change')
  }
  const characters = (list: CharacterInfo[]) => vi.spyOn(api, 'characters').mockImplementation(async () => [...list])
  const mules = () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
  }

  describe('loading', () => {
    it('shows "Loading…" and the default title until the lists are read', async () => {
      vi.spyOn(api, 'folders').mockReturnValue(new Promise(() => {}))
      const w = await page()
      expect(w.get('.main > h2.window-title').text()).toBe('Characters')
      expect(empty(w)).toBe('Loading…')
      expect(sidebar(w).props('kindCounts')).toBeNull()
    })

    it('shows the reading error', async () => {
      vi.spyOn(api, 'characters').mockRejectedValue(new Error('backend injoignable'))
      const w = await page()
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'backend injoignable']])
      expect(empty(w)).toBe('No character in this folder.')
    })

    it('titles the active folder by its label; without a character, "No character in this folder."', async () => {
      characters([])
      const w = await page()
      expect(w.get('.main > h2.window-title').text()).toBe('Saves')
      expect(w.find('.toolbar .badge.archived').exists()).toBe(false)
      expect(empty(w)).toBe('No character in this folder.')
    })

    it('an archive folder is marked as invisible to the game and invites to drag characters into it', async () => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([])
      const w = await page()
      await select(w, 'old')
      expect(w.get('.main > h2.window-title').text()).toBe('old')
      const badge = w.get('.toolbar').getComponent(FolderBadge)
      expect(badge.text()).toBe('hidden from the game')
      expect(badge.attributes('title')).toBe('The game does not see these characters')
      expect(empty(w)).toBe('No character in this folder. Drag characters here from “Active characters”.')
    })

    it('mode shown without any save: says so, for the active folder as for an archive folder', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [] }
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([])
      const w = await page()
      expect(empty(w)).toBe('No save in Reign of the Warlock, Hardcore.')
      await select(w, 'old')
      expect(empty(w)).toBe('No save in Reign of the Warlock, Hardcore. Drag characters here from “Active characters”.')
    })

    it('after a new scan, keeps the selection and the open sheet of the characters still there', async () => {
      characters([character('Azula'), character('Brutus')])
      const w = await page()
      await w.findAll('article.card input[type="checkbox"]')[0].trigger('click')
      await w.findAll('article.card input[type="checkbox"]')[1].trigger('click')
      await card(w, 'Azula').trigger('click')
      characters([character('Azula', { level: 81 })])
      store.revision++
      await flushPromises()
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([{ folder: '', name: 'Azula' }])
      expect(w.getComponent(SheetStub).props('character')).toMatchObject({ name: 'Azula', level: 81 })

      characters([character('Brutus')])
      store.revision++
      await flushPromises()
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
      expect(w.findComponent(SheetStub).exists()).toBe(false)
    })

    it('closes without an error the sheet of a character missing from the mode chosen in the header', async () => {
      const rotw = { gameKind: 'rotw', hardcore: false } as const
      const expansion = { gameKind: 'expansion', hardcore: false } as const
      store.status = { language: 'en', muleRegex: '', gameMode: rotw } as Status
      characters([character('Azula', { gameKind: 'rotw' })])
      const w = await page()
      // settings kept: mode not locked, interface in English
      const settings = { language: 'en', gameModeLocked: false } as Settings
      config.settings = settings
      const picker = mount(GameModePicker)
      await flushPromises()
      await card(w, 'Azula').trigger('click')
      expect(w.findComponent(SheetStub).exists()).toBe(true)

      // the backend reads the saves of the Expansion mode again: Azula is not there
      vi.spyOn(api, 'saveSettings').mockResolvedValue(settings)
      vi.spyOn(api, 'status').mockResolvedValue({ ...store.status, gameMode: expansion } as Status)
      characters([character('Cid', { gameKind: 'expansion' })])
      await picker.get('select.kind').setValue('expansion')
      await picker.get('button').trigger('click')
      await flushPromises()
      expect(names(w)).toEqual(['Cid'])
      expect(w.findComponent(SheetStub).exists()).toBe(false)
      expect(store.toasts).toEqual([])
    })

    it('shows "Loading…" while the lists are read again after a reading that failed', async () => {
      vi.mocked(api.characters).mockRejectedValueOnce(new Error('unreachable'))
      const w = await page()
      expect(empty(w)).toBe('No character in this folder.')
      vi.mocked(api.characters).mockReturnValueOnce(new Promise(() => {}))
      store.revision++
      await flushPromises()
      expect(empty(w)).toBe('Loading…')
    })

    describe('crossed readings of the lists', () => {
      /** two readings of the lists, the second one after a scan: `requests` holds those of the characters */
      async function twoReadings() {
        type Request = { resolve: (list: CharacterInfo[]) => void; reject: (e: Error) => void }
        const requests: Request[] = []
        vi.mocked(api.characters).mockImplementation(
          () => new Promise((resolve, reject) => requests.push({ resolve, reject })),
        )
        const w = await page()
        store.revision++
        await flushPromises()
        expect(requests).toHaveLength(2)
        const answer = async (i: number, name: string) => {
          requests[i].resolve([character(name)])
          await flushPromises()
        }
        const fail = async (i: number) => {
          requests[i].reject(new Error('unreachable'))
          await flushPromises()
        }
        return { w, answer, fail }
      }

      it('keeps the lists of the last reading when an older one answers after it', async () => {
        const { w, answer } = await twoReadings()
        await answer(1, 'Newer')
        await answer(0, 'Older')
        expect(names(w)).toEqual(['Newer'])
      })

      it('says nothing of the failure of an older reading once the lists are read', async () => {
        const { answer, fail } = await twoReadings()
        await answer(1, 'Newer')
        await fail(0)
        expect(store.toasts).toEqual([])
      })

      it('says "Loading…" when the last reading fails before an older one, then shows the older one', async () => {
        const { w, answer, fail } = await twoReadings()
        await fail(1)
        expect(empty(w)).toBe('Loading…')
        await answer(0, 'Older')
        expect(names(w)).toEqual(['Older'])
      })
    })

    it('goes back to the active folder when the folder shown no longer exists', async () => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([character('Azula'), character('Olga', { folder: 'old', archived: true })])
      const w = await page()
      await select(w, 'old')
      expect(names(w)).toEqual(['Olga'])
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS])
      store.revision++
      await flushPromises()
      expect(w.get('.main > h2.window-title').text()).toBe('Saves')
      expect(sidebar(w).props('selected')).toBe('')
    })
  })

  describe('cards', () => {
    it('carry the portrait, the name in the colour of the class, the class, the level, the badges, the items and the date', async () => {
      characters([
        character('Azula', { classId: 0, className: 'Amazon', level: 90, hardcore: true, dead: true, lastModified: 1 }),
        character('Brutus', { classId: 4, className: 'Barbarian', ladder: true, gameVersion: 3, itemCount: 1 }),
        character('Cyra', { dead: true, error: 'fin de fichier' }),
        character('Zed', { classId: 9, className: '?' }),
      ])
      const w = await page()
      const img = card(w, 'Azula').get('img.avatar')
      expect(img.attributes('alt')).toBe('')
      expect(img.attributes('title')).toBe('Amazon')
      expect(img.attributes('src')).toContain('amazon')
      expect(card(w, 'Azula').get('.portrait').attributes('style')).toContain('border-color: #d9b04e')
      expect(card(w, 'Azula').get('.name').attributes('style')).toContain('color: #d9b04e')
      expect(card(w, 'Azula').get('.class').text()).toBe('Amazon')
      expect(card(w, 'Azula').get('.level').text()).toBe('lvl 90')
      expect(card(w, 'Azula').get('.items').text()).toBe('3 items')
      expect(card(w, 'Brutus').get('.items').text()).toBe('1 item')
      expect(card(w, 'Azula').get('.date').text()).not.toBe('')
      expect(card(w, 'Brutus').get('.date').text()).toBe('')

      expect(tags(w, 'Azula')).toEqual(['Dead'])
      expect(tags(w, 'Brutus')).toEqual(['Ladder'])
      expect(tags(w, 'Cyra')).toEqual(['⚠ partial read'])
      expect(card(w, 'Cyra').get('.badge.warn').attributes('title')).toBe('fin de fichier')

      // unknown class: no portrait, a "?" in the place of the abbreviation
      expect(card(w, 'Zed').find('img').exists()).toBe(false)
      expect(card(w, 'Zed').get('div.avatar').text()).toBe('?')
    })

    it('a click opens the sheet of the character, closed by its ✕ button; the checkbox does not open it', async () => {
      const w = await page()
      await card(w, 'Brutus').get('input[type="checkbox"]').trigger('click')
      expect(w.find('.drawer').exists()).toBe(false)
      expect(w.get('.layout').classes()).not.toContain('has-drawer')

      await card(w, 'Brutus').trigger('click')
      const detail = w.getComponent(SheetStub)
      expect(detail.props()).toEqual({ character: character('Brutus'), folders: FOLDERS, focus: null })
      expect(card(w, 'Brutus').classes()).toEqual(expect.arrayContaining(['selected', 'open']))
      expect(w.get('.layout').classes()).toContain('has-drawer')

      detail.vm.$emit('close')
      await flushPromises()
      expect(w.findComponent(SheetStub).exists()).toBe(false)
    })
  })

  describe('rows beside an open sheet', () => {
    const rows = (w: P) => w.findAllComponents(CharacterRow).map((r) => r.props('character').name)
    const cards = (w: P) => w.findAllComponents(CharacterCard).map((c) => c.props('character').name)

    it('opening a sheet turns the cards into rows, closing it brings the cards back', async () => {
      const w = await page()
      expect(cards(w)).toEqual(['Azula', 'Brutus', 'Cyra'])
      expect(rows(w)).toEqual([])
      // only a row marks the open sheet
      expect(w.findAll('article.card[open]')).toHaveLength(0)

      await card(w, 'Brutus').trigger('click')
      expect(cards(w)).toEqual([])
      expect(rows(w)).toEqual(['Azula', 'Brutus', 'Cyra'])
      expect(w.findAll('.character-row.open .name').map((n) => n.text())).toEqual(['Brutus'])

      w.getComponent(SheetStub).vm.$emit('close')
      await flushPromises()
      expect(cards(w)).toEqual(['Azula', 'Brutus', 'Cyra'])
      expect(rows(w)).toEqual([])
    })

    it('a click on another row opens its sheet; Ctrl and Shift tick the rows without opening them', async () => {
      const w = await page()
      await card(w, 'Azula').trigger('click')
      await card(w, 'Azula').trigger('click', { ctrlKey: true })
      await card(w, 'Cyra').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['Azula', 'Brutus', 'Cyra'])
      expect(w.getComponent(SheetStub).props('character').name).toBe('Azula')

      await card(w, 'Brutus').get('input[type="checkbox"]').trigger('click')
      expect(checked(w)).toEqual(['Azula', 'Cyra'])
      expect(w.findAll('.character-row.selected .name').map((n) => n.text())).toEqual(['Azula', 'Cyra'])

      await card(w, 'Cyra').trigger('click')
      expect(w.getComponent(SheetStub).props('character').name).toBe('Cyra')
      expect(checked(w)).toEqual(['Azula', 'Cyra'])
    })

    it('a row is dragged to a folder, with the whole selection when it is part of it', async () => {
      const w = await page()
      await card(w, 'Azula').trigger('click')
      await card(w, 'Azula').trigger('click', { ctrlKey: true })
      await card(w, 'Cyra').trigger('click', { ctrlKey: true })
      expect(card(w, 'Cyra').attributes('draggable')).toBe('true')
      const setData = vi.fn()
      await card(w, 'Cyra').trigger('dragstart', { dataTransfer: { setData } })
      expect(setData).toHaveBeenCalledWith('text/plain', 'Azula, Cyra')
    })
  })

  describe('filters and sort', () => {
    beforeEach(() => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      characters([
        character('Élodie', { classId: 0, className: 'Amazon', level: 50, lastModified: 3 }),
        character('Azula', { classId: 1, className: 'Sorceress', level: 90, lastModified: 1 }),
        character('Brutus', { classId: 1, className: 'Sorceress', level: 90, lastModified: 2 }),
        character('Olga', { classId: 4, className: 'Barbarian', folder: 'old', archived: true }),
      ])
    })

    it('sorts by name, by level (then name) or by date', async () => {
      const w = await page()
      expect(names(w)).toEqual(['Azula', 'Brutus', 'Élodie'])
      await sortSelect(w).setValue('level')
      expect(names(w)).toEqual(['Azula', 'Brutus', 'Élodie'])
      await sortSelect(w).setValue('date')
      expect(names(w)).toEqual(['Élodie', 'Brutus', 'Azula'])
    })

    it.each([
      ['en', 'Sort', ['Name', 'Level', 'Last played']],
      ['fr', 'Trier', ['Nom', 'Niveau', 'Dernière partie']],
    ] as const)('writes a label above the sort list, tied to it, full values (%s)', async (language, label, all) => {
      store.status = { ...store.status!, language }
      const w = await page()
      const field = w.get('.toolbar label.form-field')
      expect(field.get('.field-label').text()).toBe(label)
      expect(field.findAll('select option').map((o) => o.text())).toEqual(all)
    })

    it('filters by name, whatever the accents and the case', async () => {
      const w = await page()
      await w.get('input[type="search"]').setValue('  ELO ')
      expect(names(w)).toEqual(['Élodie'])
      await w.get('input[type="search"]').setValue('xyz')
      expect(empty(w)).toBe('No character matches.')
    })

    it('filters by name, a ligature being the same as its two letters', async () => {
      vi.mocked(api.characters).mockResolvedValue([character('Œillade'), character('Boeuf'), character('Zed')])
      const w = await page()
      const found: Record<string, string[]> = {}
      for (const text of ['oeil', 'œil', 'OEIL', 'bœuf', 'zed']) {
        await w.get('input[type="search"]').setValue(text)
        found[text] = names(w)
      }
      expect(found).toEqual({ oeil: ['Œillade'], œil: ['Œillade'], OEIL: ['Œillade'], bœuf: ['Boeuf'], zed: ['Zed'] })
    })

    it('filters by name, an apostrophe or a hyphen being the same as a space', async () => {
      vi.mocked(api.characters).mockResolvedValue([character('L’Œil'), character('Mule-Une'), character('Zed')])
      const w = await page()
      const found: Record<string, string[]> = {}
      for (const text of ['l oeil', "l'oeil", 'l’œil', 'mule une', 'mule-une']) {
        await w.get('input[type="search"]').setValue(text)
        found[text] = names(w)
      }
      expect(found).toEqual({
        'l oeil': ['L’Œil'],
        "l'oeil": ['L’Œil'],
        'l’œil': ['L’Œil'],
        'mule une': ['Mule-Une'],
        'mule-une': ['Mule-Une'],
      })
    })

    it('filters by class: every class of the saves, counted in the folder shown', async () => {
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

    it('in an archive folder, does not invite to drag characters while a filter is set', async () => {
      const w = await page()
      await select(w, 'old')
      await w.get('input[type="search"]').setValue('xyz')
      expect(empty(w)).toBe('No character matches.')
      await w.get('input[type="search"]').setValue('')
      await filterClass(w, 1)
      expect(empty(w)).toBe('No character matches.')
    })

    it('changing the folder empties the selection and closes the sheet', async () => {
      const w = await page()
      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      await card(w, 'Azula').trigger('click')
      await select(w, 'old')
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
      expect(w.find('.drawer').exists()).toBe(false)
    })
  })

  describe('selection', () => {
    it('Shift-click ticks the range from the last clicked checkbox, in both directions', async () => {
      characters(['A', 'B', 'C', 'D', 'E'].map((n) => character(n)))
      const w = await page()
      const box = (n: string) => card(w, n).get('input[type="checkbox"]')
      await box('B').trigger('click')
      await box('D').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['B', 'C', 'D'])
      await box('A').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['A', 'B', 'C', 'D'])
      // Shift-click on the last clicked checkbox: a plain toggle
      await box('A').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['B', 'C', 'D'])
      expect(w.get('.selection-bar').classes()).toContain('show')
    })

    it('the checkboxes appear when their card is hovered, and all of them once the selection is not empty', async () => {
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

    it('Ctrl-click on a card ticks or unticks it without opening its sheet; a plain click opens the sheet', async () => {
      const w = await page()
      await card(w, 'Brutus').trigger('click', { ctrlKey: true })
      expect(checked(w)).toEqual(['Brutus'])
      expect(w.find('.drawer').exists()).toBe(false)
      await card(w, 'Brutus').trigger('click', { ctrlKey: true })
      expect(checked(w)).toEqual([])
      expect(w.find('.drawer').exists()).toBe(false)
      await card(w, 'Azula').trigger('click')
      expect(checked(w)).toEqual([])
      expect(w.get('.drawer').classes()).toContain('window')
    })

    it('Shift-click on the body of the card extends the range like on the checkbox, without opening the sheet', async () => {
      characters(['A', 'B', 'C', 'D'].map((n) => character(n)))
      const w = await page()
      await card(w, 'A').trigger('click', { ctrlKey: true })
      await card(w, 'C').trigger('click', { shiftKey: true })
      expect(checked(w)).toEqual(['A', 'B', 'C'])
      expect(w.find('.drawer').exists()).toBe(false)
    })

    it('the selection bar moves the ticked characters, then empties the selection', async () => {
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

  describe('drag and drop', () => {
    function dataTransfer() {
      const data: Record<string, string> = {}
      return { data, effectAllowed: 'none', setData: (k: string, v: string) => (data[k] = v) }
    }

    it('drags the grabbed character, or the whole selection when it is part of it', async () => {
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

  describe('played characters and mules', () => {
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

    it('the active folder separates the played characters from the mules; Mule badge', async () => {
      const w = await page()
      expect(sectionTitles(w)).toEqual(['Played characters (2)', 'Mules (1)'])
      expect(names(w)).toEqual(['Azula', 'Brutus', 'MuleOne'])
      expect(tags(w, 'MuleOne')).toEqual(['Mule'])
      expect(sidebar(w).props('kindCounts')).toEqual({ played: 2, mules: 1 })
      expect(sidebar(w).props('selected')).toBe('')
    })

    it('without a mule, only the section of the played characters is shown', async () => {
      characters([character('Azula')])
      const w = await page()
      expect(sectionTitles(w)).toEqual(['Played characters (1)'])
    })

    it('an archive folder stays a single list', async () => {
      const w = await page()
      await select(w, 'old')
      expect(sectionTitles(w)).toEqual([])
      expect(names(w)).toEqual(['MuleOld', 'Olga'])
    })

    it('without a mule pattern, a single list and no counts for the menu', async () => {
      store.status = { language: 'en', muleRegex: '' } as Status
      const w = await page()
      expect(sectionTitles(w)).toEqual([])
      expect(sidebar(w).props('kindCounts')).toBeNull()
    })

    it('the "Played characters" and "Mules" views filter the active folder, without a section title', async () => {
      const w = await page()
      await select(w, 'old')
      await select(w, PLAYED_VIEW)
      expect(w.get('.main > h2.window-title').text()).toBe('Played characters')
      expect(sidebar(w).props('selected')).toBe(PLAYED_VIEW)
      expect(sectionTitles(w)).toEqual([])
      expect(names(w)).toEqual(['Azula', 'Brutus'])

      await select(w, MULES_VIEW)
      expect(w.get('.main > h2.window-title').text()).toBe('Mules')
      expect(sidebar(w).props('selected')).toBe(MULES_VIEW)
      expect(names(w)).toEqual(['MuleOne'])

      await select(w, '')
      expect(w.get('.main > h2.window-title').text()).toBe('Saves')
      expect(sectionTitles(w)).toEqual(['Played characters (2)', 'Mules (1)'])
    })

    it('a view without a character shows "No character matches."', async () => {
      characters([character('Azula')])
      const w = await page()
      await select(w, MULES_VIEW)
      expect(empty(w)).toBe('No character matches.')
    })

    it('changing the view empties the selection', async () => {
      const w = await page()
      await card(w, 'Azula').get('input[type="checkbox"]').trigger('click')
      await select(w, PLAYED_VIEW)
      expect(w.getComponent(MoveMenu).props('refs')).toEqual([])
    })
  })

  describe('free space on the mules', () => {
    /** hidden cells: inventory full, stash full except a hole of `holes` 2×2 spots at the bottom */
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
        weaponSetInHand: 1,
        stats: characterStats(),
        mercenaryStats: null,
        mercenary: null,
        experience: null,
        quests: [],
        skills: { trees: [], itemSkills: [], bonuses: [[], []] },
        auras: [],
      }))
    })
    const size = async (w: P, value: string) => {
      w.getComponent(SizeSelect).vm.$emit('update:modelValue', value)
      await flushPromises()
    }

    it('shows the mules where the size still fits, the freest first, with their number of spots', async () => {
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

    it('beside an open sheet, writes the number of spots alone after the class and the level, next to the shape', async () => {
      const w = await page()
      await size(w, '2x2')
      await card(w, 'MuleB').trigger('click')
      expect(names(w)).toEqual(['MuleB', 'MuleD', 'MuleA'])
      const badge = card(w, 'MuleB').get('.badge.space')
      expect(text(badge.text())).toBe('3')
      expect(badge.attributes('title')).toBe('3 more 2×2 items fit (inventory and personal stash)')
      expect(badge.findAll('.shape .cell')).toHaveLength(4)
      expect(text(badge.element.previousElementSibling!.textContent!)).toBe('Sorceress · lvl 80')
    })

    it.each([
      ['en', 'Free space'],
      ['fr', 'Place libre'],
    ] as const)('writes a label above the list of the sizes, tied to it, before the sort list (%s)', async (language, text) => {
      store.status = { ...store.status!, language }
      const w = await page()
      const fields = w.findAll('.toolbar .form-field')
      expect(fields).toHaveLength(2)
      const label = fields[0].get('label.field-label')
      expect(label.text()).toBe(text)
      const list = fields[0].getComponent(SizeSelect)
      expect(list.props('id')).toBe(label.attributes('for'))
      expect(list.props('labelId')).toBe(label.attributes('id'))

      await select(w, PLAYED_VIEW)
      expect(w.findAll('.toolbar .form-field')).toHaveLength(1)
    })

    it('shows "Loading…" while the sheets are read', async () => {
      detail.mockReturnValue(new Promise(() => {}))
      const w = await page()
      await size(w, '2x2')
      expect(empty(w)).toBe('Loading…')
    })

    describe('crossed readings', () => {
      type Sheet = Awaited<ReturnType<typeof api.character>>
      /** folder "old" with a mule too; the requests wait for `answer` or `fail` */
      async function twoFolders() {
        const folders = [...FOLDERS, { ...FOLDERS[0], name: 'old', label: 'old', active: false }]
        vi.mocked(api.folders).mockResolvedValue(folders)
        characters([character('MuleA'), character('MuleB', { id: 'old/MuleB', folder: 'old', archived: true })])
        const read = detail.getMockImplementation()!
        const pending: { name: string; resolve: (sheet: Sheet) => void; reject: (e: Error) => void }[] = []
        detail.mockImplementation(
          (_folder, name) => new Promise((resolve, reject) => pending.push({ name, resolve, reject })),
        )
        const w = await page()
        const take = (name: string, last: boolean) => {
          const of = pending.filter((p) => p.name === name)
          const request = of[last ? of.length - 1 : 0]
          pending.splice(pending.indexOf(request), 1)
          return request
        }
        /** answers the oldest request of this mule, or the last one, with `holes` free 2×2 spots */
        async function answer(name: string, { last = false, holes = HOLES[name] } = {}) {
          take(name, last).resolve({ ...(await read('', name)), hiddenCells: fullBut(holes) })
          await flushPromises()
        }
        /** the last request of this mule fails */
        async function fail(name: string) {
          take(name, true).reject(new Error('unreadable'))
          await flushPromises()
        }
        return { w, answer, fail }
      }

      it('says "Loading…" until the mules of the folder shown are read, those of another coming first', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '2x2')
        await select(w, 'old')
        await answer('MuleA')
        expect(empty(w)).toBe('Loading…')
        await answer('MuleB')
        expect(names(w)).toEqual(['MuleB'])
      })

      it('shows the mules already counted of a folder while those of another folder are read', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '2x4')
        await answer('MuleA')
        await select(w, 'old')
        await select(w, '')
        expect(empty(w)).toBe('No mule has room for a 2×4 item.')
      })

      it('says "Loading…", not that no mule has room, while the same folder is read again', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '1x1')
        await size(w, '2x4')
        await answer('MuleA')
        expect(empty(w)).toBe('Loading…')
        await answer('MuleA')
        expect(empty(w)).toBe('No mule has room for a 2×4 item.')
      })

      it('keeps the number of spots read after a scan when a reading started before it answers last', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '2x2')
        store.revision++
        await flushPromises()
        await answer('MuleA', { last: true, holes: 3 })
        expect(text(card(w, 'MuleA').get('.badge.space').text())).toBe('3 free spots')
        await answer('MuleA', { holes: 1 })
        expect(text(card(w, 'MuleA').get('.badge.space').text())).toBe('3 free spots')
      })

      it('says "Loading…" when the last reading fails while an older one of the same folder runs', async () => {
        const { w, answer, fail } = await twoFolders()
        await size(w, '1x1')
        await size(w, '2x4')
        await fail('MuleA')
        expect(empty(w)).toBe('Loading…')
        await answer('MuleA')
        expect(empty(w)).toBe('No mule has room for a 2×4 item.')
      })

      it('says that no mule has room at the last answer, without waiting for an older reading', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '1x1')
        await size(w, '2x4')
        await answer('MuleA', { last: true })
        expect(empty(w)).toBe('No mule has room for a 2×4 item.')
      })

      it('shows the mules with room alone as soon as an older reading of the same folder gives them', async () => {
        const { w, answer } = await twoFolders()
        await size(w, '1x1')
        await size(w, '2x2')
        await answer('MuleA')
        expect(names(w)).toEqual(['MuleA'])
        expect(w.find('.grid-wrap .empty').exists()).toBe(false)
      })
    })

    it('says that no mule has room', async () => {
      const w = await page()
      await size(w, '2x4')
      expect(empty(w)).toBe('No mule has room for a 2×4 item.')
    })

    it('says that no character matches when the filter by name hides the mules that have room', async () => {
      const w = await page()
      await size(w, '2x2')
      await w.get('.toolbar input[type="search"]').setValue('MuleC')
      expect(empty(w)).toBe('No character matches.')
      await size(w, '2x4')
      expect(empty(w)).toBe('No mule has room for a 2×4 item.')
    })

    it('keeps the sheets read until the next scan', async () => {
      const w = await page()
      await size(w, '2x2')
      await size(w, '1x1')
      expect(detail).toHaveBeenCalledTimes(4)
      expect(text(card(w, 'MuleA').get('.badge.space').text())).toBe('4 free spots')
      store.revision++
      await flushPromises()
      expect(detail).toHaveBeenCalledTimes(8)
    })

    it('keeps the mules and their counts shown while a new scan has their sheets read again', async () => {
      const w = await page()
      await size(w, '1x1')
      const shown = names(w)
      expect(shown).not.toEqual([])
      const row = card(w, 'MuleA').element
      detail.mockReturnValue(new Promise(() => {}))
      store.revision++
      await flushPromises()
      expect(detail).toHaveBeenCalledTimes(8)
      expect(w.find('.grid-wrap .empty').exists()).toBe(false)
      expect(names(w)).toEqual(shown)
      expect(text(card(w, 'MuleA').get('.badge.space').text())).toBe('4 free spots')
      expect(card(w, 'MuleA').element).toBe(row)
    })

    /** a scan finds one more mule, whose sheet is not answered yet */
    async function newMule() {
      characters([character('MuleA'), character('MuleB'), character('MuleE')])
      detail.mockReturnValue(new Promise(() => {}))
      store.revision++
      await flushPromises()
      expect(detail).toHaveBeenLastCalledWith('', 'MuleE')
    }

    it('leaves the list as it is while a mule that a scan has just found waits for its count', async () => {
      const w = await page()
      await size(w, '2x2')
      const row = card(w, 'MuleA').element
      await newMule()
      expect(w.find('.grid-wrap .empty').exists()).toBe(false)
      expect(names(w)).toEqual(['MuleB', 'MuleA'])
      expect(card(w, 'MuleA').element).toBe(row)
    })

    it('keeps the text of a size that fits nowhere while a new mule waits for its count', async () => {
      const w = await page()
      await size(w, '2x4')
      await newMule()
      expect(empty(w)).toBe('No mule has room for a 2×4 item.')
    })

    it('only reads the mules of the filtered class', async () => {
      const w = await page()
      await filterClass(w, 4)
      await size(w, '2x2')
      expect(detail.mock.calls).toEqual([['', 'MuleD']])
      expect(names(w)).toEqual(['MuleD'])
    })

    it('shows the reading error of a sheet', async () => {
      detail.mockRejectedValue(new Error('fiche illisible'))
      const w = await page()
      await size(w, '2x2')
      expect(store.toasts.map((t) => t.text)).toEqual(['fiche illisible'])
      expect(empty(w)).toBe('No mule has room for a 2×2 item.')
    })

    it('stops in the view of the played characters, and is not offered without a mule', async () => {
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

  describe('shared stashes', () => {
    it('shows "Loading…" then "No shared stash found."', async () => {
      vi.spyOn(api, 'folders').mockReturnValue(new Promise(() => {}))
      let w = await page()
      await select(w, STASH_VIEW)
      expect(w.get('.main > h2.window-title').text()).toBe('Shared stash')
      expect(empty(w)).toBe('Loading…')
      w.unmount()

      vi.spyOn(api, 'folders').mockResolvedValue(FOLDERS)
      w = await page()
      await select(w, STASH_VIEW)
      expect(empty(w)).toBe('No shared stash found.')
    })

    it('mode shown without any save: says so and names the mode', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'expansion', hardcore: true }, gameModes: [] }
      const w = await page()
      await select(w, STASH_VIEW)
      expect(empty(w)).toBe('No save in Expansion, Hardcore.')
    })

    const stashSheet = (w: P) => w.get('.main.window').getComponent(StashDetail)

    it('opens the sheet at once from the location, in place of the list, over the whole width', async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      const w = await page()
      expect(w.findComponent(StashDetail).exists()).toBe(false)
      expect(sidebar(w).props('stashCount')).toBe(1)
      await select(w, STASH_VIEW)
      expect(stashSheet(w).props()).toEqual({ stash: stashInfo(), focus: null })
      expect(w.findAll('.layout > .window').map((window) => window.classes()[0])).toEqual(['sidebar', 'main'])
      expect(w.get('.layout').classes()).not.toContain('has-drawer')
      // the name of the stash is the title of the window, which is no side window
      expect(w.find('.main > h2').exists()).toBe(false)
      expect(w.get('.main').classes()).not.toContain('side')
      expect(w.find('article.card').exists()).toBe(false)
    })

    it('follows the stash after a scan, until its file is gone', async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      const w = await page()
      await select(w, STASH_VIEW)
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo({ itemCount: 11 })])
      store.revision++
      await flushPromises()
      expect(stashSheet(w).props('stash')).toMatchObject({ itemCount: 11 })

      vi.spyOn(api, 'stashes').mockResolvedValue([])
      store.revision++
      await flushPromises()
      expect(w.findComponent(StashDetail).exists()).toBe(false)
      expect(empty(w)).toBe('No shared stash found.')
      expect(sidebar(w).props('selected')).toBe(STASH_VIEW)
    })

    it('leaves its place to the characters when another location is chosen', async () => {
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      const w = await page()
      await select(w, STASH_VIEW)
      await select(w, '')
      expect(w.findComponent(StashDetail).exists()).toBe(false)
      expect(names(w)).toContain('Azula')
    })
  })

  describe('navigation from another screen', () => {
    beforeEach(() => {
      vi.spyOn(api, 'folders').mockResolvedValue([...FOLDERS, ARCHIVE])
      vi.spyOn(api, 'stashes').mockResolvedValue([stashInfo()])
      characters([character('Azula'), character('Olga', { folder: 'old', archived: true })])
    })

    it('opens the sheet of a character in its folder, filters cleared, on the requested item', async () => {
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
      expect(w.getComponent(SheetStub).props()).toMatchObject({
        character: { name: 'Olga' },
        focus: { itemId: 'i1', seq: expect.any(Number) },
      })
      expect(Element.prototype.scrollIntoView).toHaveBeenCalledWith({ block: 'nearest' })
      expect(vi.mocked(Element.prototype.scrollIntoView).mock.contexts[0]).toBe(card(w, 'Olga').element)
    })

    it('opens the sheet of a shared stash, without an item to select', async () => {
      const w = await page()
      store.navigate = { kind: 'stash', id: '/SharedStashSoftCoreV2.d2i' }
      await flushPromises()
      expect(sidebar(w).props('selected')).toBe(STASH_VIEW)
      expect(w.getComponent(StashDetail).props()).toEqual({ stash: stashInfo(), focus: null })
    })

    it('shows the requested item of the shared stash, forgotten when another location is chosen', async () => {
      const w = await page()
      await select(w, STASH_VIEW)
      store.navigate = { kind: 'stash', id: '/SharedStashSoftCoreV2.d2i', itemId: 'i1' }
      await flushPromises()
      expect(w.getComponent(StashDetail).props('focus')).toEqual({ itemId: 'i1', seq: expect.any(Number) })
      await select(w, '')
      await select(w, STASH_VIEW)
      expect(w.getComponent(StashDetail).props('focus')).toBeNull()
    })

    it('waits until the lists are loaded', async () => {
      let resolve!: (v: FolderInfo[]) => void
      vi.spyOn(api, 'folders').mockReturnValue(new Promise((r) => (resolve = r)))
      store.navigate = { kind: 'character', id: '/Azula' }
      const w = await page()
      expect(store.navigate).not.toBeNull()
      resolve(FOLDERS)
      await flushPromises()
      expect(store.navigate).toBeNull()
      expect(w.getComponent(SheetStub).props('character')).toMatchObject({ name: 'Azula' })
    })

    it('ignores a sheet that cannot be found', async () => {
      const w = await page()
      store.navigate = { kind: 'character', id: '/Inconnu' }
      await flushPromises()
      store.navigate = { kind: 'stash', id: '/inconnu.d2i' }
      await flushPromises()
      expect(store.navigate).toBeNull()
      expect(w.find('.drawer').exists()).toBe(false)
      expect(w.findComponent(StashDetail).exists()).toBe(false)
      expect(sidebar(w).props('selected')).toBe('')
    })

    it('a second navigation to the same item selects it again', async () => {
      const w = await page()
      store.navigate = { kind: 'character', id: '/Azula', itemId: 'i1' }
      await flushPromises()
      const first = w.getComponent(SheetStub).props('focus')!.seq
      store.navigate = { kind: 'character', id: '/Azula', itemId: 'i1' }
      await flushPromises()
      expect(w.getComponent(SheetStub).props('focus')).toEqual({ itemId: 'i1', seq: first + 1 })
    })
  })
})

describe('state badges of the character cards', () => {
  const tags = (w: W) => w.get('article.card').findAll('.tags .badge')

  beforeEach(() => {
    vi.mocked(api.characters).mockResolvedValue([character('Azula', { hardcore: true, ladder: true, gameVersion: 3 })])
  })

  it('in English, the "Hardcore" banner and "Ladder"; Reign of the Warlock, named in the header, has no badge', async () => {
    const w = await view()
    expect(w.get('article.card .hc-banner').attributes('aria-label')).toBe('Hardcore')
    expect(tags(w).map((b) => b.text())).toEqual(['Ladder'])
  })

  it('in French, the terms of the game « Extrême » and « Tournoi »', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await view()
    expect(w.get('article.card .hc-banner').attributes('aria-label')).toBe('Extrême')
    expect(tags(w).map((b) => b.text())).toEqual(['Tournoi'])
  })
})

describe('sheet of a character loaded on demand', () => {
  beforeEach(resetSheet)

  it('loads its file when a sheet opens, then shows the item asked', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    const item = { ...full('i1', 'inventory'), ownerId: '/Azula', ownerType: 'character', ownerName: 'Azula' }
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [item] } as never)
    const file = views.characterSheet
    let end!: () => void
    const held = new Promise<void>((resolve) => (end = resolve))
    const load = vi.spyOn(views, 'characterSheet').mockImplementation(() => held.then(file))
    const w = mount(CharactersView, { global: { stubs: ['ItemTooltip'] } })
    await flushPromises()
    expect(load).not.toHaveBeenCalled()
    store.navigate = { kind: 'character', id: '/Azula', itemId: 'i1' }
    await flushPromises()
    expect(load).toHaveBeenCalledOnce()
    expect(w.get('.drawer').text()).toBe('')
    end()
    await flushPromises()
    expect(w.get('.drawer .sheet-name').text()).toBe('Azula')
    expect(w.get('.drawer .subtabs [aria-selected="true"]').text()).toBe('Items')
    expect(w.findAll('.drawer .item.sel')).toHaveLength(1)
  })
})

describe('animation of the sheet of a character', () => {
  /** the tab, beside another one, with the real transition instead of the stub of the test tool */
  async function page() {
    const shown = ref(true)
    const w = mount(() => h(KeepAlive, null, [shown.value ? h(CharactersView) : h('p')]), {
      global: { stubs: { transition: false } },
      attachTo: document.body,
    })
    await flushPromises()
    return { w, shown }
  }
  type P = Awaited<ReturnType<typeof page>>['w']
  const sliding = (w: P) => w.get('.drawer').classes('slide-enter-active')
  const open = (w: P) => w.get('article.card').trigger('click')

  beforeEach(() => {
    resetSheet()
    vi.mocked(api.folders).mockResolvedValue([...FOLDERS, ARCHIVE])
    vi.mocked(api.characters).mockResolvedValue([
      character('Azula'),
      character('Brutus'),
      character('Cyra', { folder: 'old', archived: true }),
    ])
  })

  it.each<[string, (w: P) => unknown]>([
    ['its cross', (w) => w.get('.drawer .close').trigger('click')],
    ['Escape', () => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))],
    ['a change of folder', (w) => w.getComponent(FolderSidebar).vm.$emit('select', 'old')],
  ])('closed by %s, the sheet leaves in the same render as the cards come back', async (_, close) => {
    const { w } = await page()
    await open(w)
    await flushPromises()
    expect(w.find('.drawer').exists()).toBe(true)
    void close(w)
    // a single render: a longer wait would let a closing animation end
    await nextTick()
    expect([w.find('.grid').exists(), w.find('.drawer').exists()]).toEqual([true, false])
  })

  it('slides in when it opens, not for another character nor when the tab is shown again', async () => {
    const { w, shown } = await page()
    await open(w)
    expect(sliding(w)).toBe(true)
    await vi.waitFor(() => expect(sliding(w)).toBe(false))

    await w.findAll('.character-row')[1].trigger('click')
    expect(sliding(w)).toBe(false)

    shown.value = false
    await nextTick()
    shown.value = true
    await nextTick()
    expect(sliding(w)).toBe(false)
  })
})

describe('Escape beside the open sheet of a character', () => {
  const press = async (target: Element, key = 'Escape') => {
    target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
    await flushPromises()
  }
  /** the tab, beside another one, with the sheet of Brutus open */
  async function opened() {
    const shown = ref(true)
    const w = mount(() => h(KeepAlive, null, [shown.value ? h(CharactersView) : h('p')]), {
      global: { stubs: ['ItemTooltip'] },
      attachTo: document.body,
    })
    await flushPromises()
    await w.findAll('article.card')[1].trigger('click')
    await flushPromises()
    return { w, shown }
  }
  type O = Awaited<ReturnType<typeof opened>>['w']
  const sheetOpen = (w: O | W) => w.findComponent(CharacterDetail).exists()

  beforeEach(resetSheet)

  it('closes the sheet and shows the cards of the list again; no other key does', async () => {
    const w = await view()
    await w.findAll('article.card')[1].trigger('click')
    await press(document.body, 'Enter')
    expect(sheetOpen(w)).toBe(true)
    await press(document.body)
    expect(sheetOpen(w)).toBe(false)
    expect(w.findAll('article.card .name').map((n) => n.text())).toEqual(['Azula', 'Brutus', 'Cyra'])
  })
  it('leaves the sheet open while another tab is shown', async () => {
    const { w, shown } = await opened()
    shown.value = false
    await flushPromises()
    await press(document.body)
    shown.value = true
    await flushPromises()
    expect(sheetOpen(w)).toBe(true)
    await press(document.body)
    expect(sheetOpen(w)).toBe(false)
  })

  it('leaves the sheet open while a window is open, even when the window has lost the focus', async () => {
    const { w } = await opened()
    void confirmDialog('Sure?', '')
    const dialogs = mount(DialogHost, { attachTo: document.body })
    await flushPromises()
    await press(document.body)
    expect([sheetOpen(w), dialog.current?.title]).toEqual([true, 'Sure?'])

    await press(dialogs.get('.dialog').element)
    expect([sheetOpen(w), dialog.current]).toEqual([true, null])
    await press(document.body)
    expect(sheetOpen(w)).toBe(false)
  })

  it('closes the list of the sizes first', async () => {
    vi.mocked(api.characters).mockResolvedValue([character('Azula'), character('Mule1')])
    store.status = { ...store.status!, muleRegex: '^Mule' }
    const { w } = await opened()
    await w.get('.size-select .trigger').trigger('click')
    await flushPromises()
    await press(w.get('[role="listbox"]').element)
    expect([sheetOpen(w), w.find('[role="listbox"]').exists()]).toEqual([true, false])
    await press(w.get('.size-select .trigger').element)
    expect(sheetOpen(w)).toBe(false)
  })

  it('closes the list of the sizes first, even when the list has lost the focus', async () => {
    vi.mocked(api.characters).mockResolvedValue([character('Azula'), character('Mule1')])
    store.status = { ...store.status!, muleRegex: '^Mule' }
    const { w } = await opened()
    for (const from of [() => document.body, () => w.get('.size-select .trigger').element]) {
      await w.get('.size-select .trigger').trigger('click')
      await flushPromises()
      await press(from())
      expect([sheetOpen(w), w.find('[role="listbox"]').exists()]).toEqual([true, false])
    }
    await press(document.body)
    expect(sheetOpen(w)).toBe(false)
  })

  describe('with items', () => {
    const item = { ...full('Shako', 'inventory'), x: 0, y: 0, ownerId: '/Brutus', ownerType: 'character' } as ItemRecord
    beforeEach(() => {
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [item] } as never)
    })
    const cards = (w: O) => w.findAll('.item-cards .card-column').length

    it('closes the floating card first, wherever the focus is', async () => {
      const { w } = await opened()
      for (const from of [() => document.activeElement!, () => document.body]) {
        await w.get('.tile[title="Shako"]').trigger('click')
        await flushPromises()
        expect(cards(w)).toBe(1)
        await press(from())
        expect([sheetOpen(w), cards(w)]).toEqual([true, 0])
      }
      await press(document.activeElement!)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes the docked card of the Items tab first, then the sheet', async () => {
      const { w } = await opened()
      await openTab(w, 'Items')
      await w.get('.drawer .list .item').trigger('click')
      const state = () => [sheetOpen(w), w.findAll('.drawer .card-column').length, w.findAll('.item.sel').length]
      expect(state()).toEqual([true, 1, 1])
      await press(document.body)
      expect(state()).toEqual([true, 0, 0])
      await press(document.activeElement!)
      expect(sheetOpen(w)).toBe(false)
    })

    it.each([
      ['Overview', '.tile[title="Shako"]'],
      ['Items', '.list .item'],
    ])('empties the filter of the %s tab first, then closes the card, then the sheet', async (tab, shako) => {
      const { w } = await opened()
      await openTab(w, tab)
      await w.get(`.drawer ${shako}`).trigger('click')
      await flushPromises()
      const field = w.get<HTMLInputElement>('.drawer input[type="search"]')
      await field.setValue('shako')
      const state = () => [sheetOpen(w), w.findAll('.drawer .card-column').length, field.element.value]
      expect(state()).toEqual([true, 1, 'shako'])
      await press(field.element)
      expect(state()).toEqual([true, 1, ''])
      await press(field.element)
      expect(state()).toEqual([true, 0, ''])
      await press(field.element)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes the pinned detail of a value, then the sheet', async () => {
      const source = { kind: 'item' as const, name: 'Shako', pieces: null, itemId: 'Shako', value: 15 }
      const stats = { ...characterStats(), equippedSources: [breakdown({ strength: [source] }), breakdown()] }
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [item], stats } as never)
      const { w } = await opened()
      await openTab(w, 'Character')
      w.get<HTMLElement>('.stats-main button.value').element.focus()
      await flushPromises()
      const state = () => [sheetOpen(w), cards(w), w.find('.sources').exists()]
      expect(state()).toEqual([true, 0, true])
      await press(document.activeElement!)
      expect(state()).toEqual([true, 0, false])
      await press(document.activeElement!)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes the sheet at once from a tab that shows no card, whatever the cards of the other tabs', async () => {
      const { w } = await opened()
      await w.get('.tile[title="Shako"]').trigger('click')
      await openTab(w, 'Skills')
      await press(document.body)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes neither the card nor the sheet while a window is open that has lost the focus', async () => {
      const { w } = await opened()
      await w.get('.tile[title="Shako"]').trigger('click')
      await flushPromises()
      void confirmDialog('Sure?', '')
      const dialogs = mount(DialogHost, { attachTo: document.body })
      await flushPromises()
      const state = () => [sheetOpen(w), cards(w), dialog.current?.title]
      await press(document.body)
      expect(state()).toEqual([true, 1, 'Sure?'])
      await press(dialogs.get('.dialog').element)
      expect(state()).toEqual([true, 1, undefined])
      await press(document.body)
      expect(state()).toEqual([true, 0, undefined])
      await press(document.body)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes the menu of the favourite lists first', async () => {
      const { w } = await opened()
      await openTab(w, 'Items')
      await w.get('.favourite-buttons .star').trigger('click')
      await flushPromises()
      await press(document.activeElement!)
      expect([sheetOpen(w), w.find('[role="menu"]').exists()]).toEqual([true, false])
      await press(document.activeElement!)
      expect(sheetOpen(w)).toBe(false)
    })

    it('closes the menu of the favourite lists alone when it has lost the focus, then the card, then the sheet', async () => {
      const { w } = await opened()
      await w.get('.tile[title="Shako"]').trigger('click')
      await flushPromises()
      togglePick(item)
      await flushPromises()
      await w.get('.add-to-list').trigger('click')
      await flushPromises()
      const state = () => [sheetOpen(w), cards(w), w.find('[role="menu"]').exists()]
      expect(state()).toEqual([true, 1, true])
      await press(document.body)
      expect(state()).toEqual([true, 1, false])
      await press(document.body)
      expect(state()).toEqual([true, 0, false])
      await press(document.body)
      expect(sheetOpen(w)).toBe(false)
      clearPicks()
    })

    it('closes the menu alone from a filter that holds a text, which stays, then empties the filter', async () => {
      const { w } = await opened()
      await openTab(w, 'Items')
      const field = w.get<HTMLInputElement>('.drawer input[type="search"]')
      await field.setValue('shako')
      await w.get('.favourite-buttons .star').trigger('click')
      await flushPromises()
      const pressed = async () => {
        const key = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })
        field.element.dispatchEvent(key)
        await flushPromises()
        // the browser would empty the field too if its own action was not prevented
        return [w.find('[role="menu"]').exists(), field.element.value, key.defaultPrevented]
      }
      expect(await pressed()).toEqual([false, 'shako', true])
      expect(await pressed()).toEqual([false, '', true])
      expect(sheetOpen(w)).toBe(true)
    })

    it('closes the menu, then the card, then the sheet, from a button of a toast', async () => {
      const { w } = await opened()
      await w.get('.tile[title="Shako"]').trigger('click')
      await flushPromises()
      togglePick(item)
      await flushPromises()
      await w.get('.add-to-list').trigger('click')
      await flushPromises()
      const toast = document.body.appendChild(document.createElement('div'))
      toast.className = 'toast floats'
      const button = toast.appendChild(document.createElement('button'))
      const state = () => [sheetOpen(w), cards(w), w.find('[role="menu"]').exists()]
      expect(state()).toEqual([true, 1, true])
      await press(button)
      expect(state()).toEqual([true, 1, false])
      await press(button)
      expect(state()).toEqual([true, 0, false])
      await press(button)
      expect(sheetOpen(w)).toBe(false)
      toast.remove()
      clearPicks()
    })

    it('leaves the menu open under a window that has lost the focus', async () => {
      const { w } = await opened()
      await w.get('.tile[title="Shako"]').trigger('click')
      await flushPromises()
      togglePick(item)
      await flushPromises()
      await w.get('.add-to-list').trigger('click')
      await flushPromises()
      void confirmDialog('Sure?', '')
      const dialogs = mount(DialogHost, { attachTo: document.body })
      await flushPromises()
      const state = () => [sheetOpen(w), cards(w), w.find('[role="menu"]').exists(), dialog.current?.title]
      await press(document.body)
      expect(state()).toEqual([true, 1, true, 'Sure?'])
      await press(dialogs.get('.dialog').element)
      expect(state()).toEqual([true, 1, true, undefined])
      await press(document.body)
      expect(state()).toEqual([true, 1, false, undefined])
      clearPicks()
    })

    it('closes the menu of a star first, even when the menu has lost the focus', async () => {
      const { w } = await opened()
      await openTab(w, 'Items')
      await w.get('.favourite-buttons .star').trigger('click')
      await flushPromises()
      await press(document.body)
      expect([sheetOpen(w), w.find('[role="menu"]').exists()]).toEqual([true, false])
    })
  })

  it('leaves the sheet open from a search field that holds a text, not from an empty one nor from a checkbox', async () => {
    const { w } = await opened()
    const field = w.get('.drawer input[type="search"]')
    await field.setValue('ring')
    await press(field.element)
    expect(sheetOpen(w)).toBe(true)
    await field.setValue('')
    await press(field.element)
    expect(sheetOpen(w)).toBe(false)

    await w.findAll('article.card')[1].trigger('click')
    await flushPromises()
    await press(w.get('.character-row input[type="checkbox"]').element)
    expect(sheetOpen(w)).toBe(false)
  })

  it('closes every card over the sheet of the shared stash, on each tab, never the sheet itself', async () => {
    vi.mocked(api.stashes).mockResolvedValue([stashInfo()])
    const at = (id: string, x: number) => ({ ...full(id, 'stash-tab-1'), x, y: 0, ownerType: 'stash' }) as ItemRecord
    const items = [at('Shako', 0), at('Ring', 3)]
    vi.spyOn(api, 'stash').mockResolvedValue({ items, hiddenItems: [], hiddenCells: [] } as never)
    const { w } = await opened()
    w.getComponent(FolderSidebar).vm.$emit('select', STASH_VIEW)
    await flushPromises()
    const state = () => [w.findComponent(StashDetail).exists(), w.findAll('.card-column').length]
    const both = async () => {
      await w.get('.tile[title="Shako"]').trigger('click')
      await flushPromises()
      await w.get('.card-column button.pin').trigger('click')
      await w.get('.tile[title="Ring"]').trigger('click')
      await flushPromises()
      expect(state()).toEqual([true, 2])
    }
    await both()
    for (const left of [0, 0]) {
      await press(document.body)
      expect(state()).toEqual([true, left])
    }
    expect(w.find('.tile.sel').exists()).toBe(false)

    await both()
    await w.findAll('[role="tab"]')[1].trigger('click')
    expect(state()).toEqual([true, 1])
    await press(document.body)
    expect(state()).toEqual([true, 0])
    expect(w.find('.item.sel').exists()).toBe(false)

    // the text of the filter goes first
    await w.get('.list .item').trigger('click')
    const field = w.get<HTMLInputElement>('.body input[type="search"]')
    await field.setValue('shako')
    await press(field.element)
    expect([...state(), field.element.value]).toEqual([true, 1, ''])
    await press(field.element)
    expect(state()).toEqual([true, 0])
  })
})
