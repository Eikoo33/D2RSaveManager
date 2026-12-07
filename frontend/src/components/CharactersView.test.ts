import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type FolderInfo, type StashInfo, type Status } from '../api'
import { store } from '../store'
import CharactersView from './CharactersView.vue'
import FolderSidebar, { STASH_VIEW } from './FolderSidebar.vue'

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
    expansion: true,
    gameVersion: 2,
    gameVersionLabel: 'LoD',
    saveVersion: 99,
    lastModified: 0,
    gold: 0,
    stashGold: 0,
    itemCount: 3,
    files: [],
    error: null,
    hasMercenary: false,
    ...over,
  } as CharacterInfo
}

const FOLDERS: FolderInfo[] = [{ name: '', label: 'Saves', active: true, characterCount: 3 }]

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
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
      folder: '',
      archived: false,
      file: 'SharedStashSoftCoreV2.d2i',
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
