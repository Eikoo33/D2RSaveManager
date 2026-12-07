import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type FolderInfo, type Status } from '../api'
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
