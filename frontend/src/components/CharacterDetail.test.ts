import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type Status } from '../api'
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
