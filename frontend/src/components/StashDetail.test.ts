import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type StashInfo, type Status } from '../api'
import { store } from '../store'
import StashDetail from './StashDetail.vue'

const STASH: StashInfo = {
  id: '/SharedStashSoftCoreV2.d2i',
  name: 'Softcore',
  folder: '',
  archived: false,
  file: 'SharedStashSoftCoreV2.d2i',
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

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
  vi.spyOn(api, 'stash').mockResolvedValue([])
})

async function detail() {
  const w = mount(StashDetail, { props: { stash: STASH } })
  await flushPromises()
  return w
}

const badges = (w: Awaited<ReturnType<typeof detail>>) =>
  w.findAll('header .badges .badge').map((b) => b.text().replace(/\s/g, ' '))

describe("pastille d'or du coffre partagé", () => {
  it("montre l'or total du coffre", async () => {
    expect(badges(await detail())).toContain('Gold in stash: 2,500,000')
  })

  it('en français', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    expect(badges(await detail())).toContain('Or dans le coffre : 2 500 000')
  })
})
