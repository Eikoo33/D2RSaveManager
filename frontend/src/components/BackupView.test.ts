import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type BackupOverview, type GitRepo, type Status } from '../api'
import { store } from '../store'
import BackupView from './BackupView.vue'

function overview(gitRepo: Partial<GitRepo>): BackupOverview {
  return {
    enabled: true,
    dir: '/backups',
    onStartup: true,
    gameIntervalMinutes: 30,
    dailyTime: '22:00',
    git: false,
    gitMessage: '',
    gitSshKey: '',
    running: false,
    gameRunning: false,
    nextDailyAt: 0,
    nextGameAt: 0,
    lastRun: null,
    gitRepo: { gitFound: true, repo: null, branch: null, upstream: null, error: null, ...gitRepo },
  }
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  localStorage.clear()
  store.status = { language: 'en' } as Status
  vi.spyOn(api, 'backupRuns').mockResolvedValue({ items: [], total: 0, page: 0, size: 20 })
})

afterEach(() => {
  vi.useRealTimers()
})

async function gitLine(gitRepo: Partial<GitRepo>) {
  vi.spyOn(api, 'backup').mockResolvedValue(overview(gitRepo))
  const w = mount(BackupView)
  await flushPromises()
  const line = w.get('.git-repo')
  return { text: line.text(), classes: line.classes() }
}

describe('ligne du dépôt git', () => {
  it('git introuvable : message en rouge (erreur)', async () => {
    const { text, classes } = await gitLine({ gitFound: false })
    expect(text).toBe('git command not found on the machine running the application.')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('erreur de détection du dépôt : message en rouge', async () => {
    const { text, classes } = await gitLine({ error: 'fatal: dubious ownership' })
    expect(text).toBe('fatal: dubious ownership')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('dossier hors dépôt, sans erreur : information en gris', async () => {
    const { text, classes } = await gitLine({})
    expect(text).toBe('The saves folder is not in a git repository.')
    expect(classes).toContain('faint')
    expect(classes).not.toContain('error-text')
  })

  it('dépôt utilisable : en vert', async () => {
    const { classes } = await gitLine({ repo: '/saves', branch: 'main', upstream: 'origin/main' })
    expect(classes).toContain('ok')
    expect(classes).not.toContain('error-text')
  })
})

describe('message de commit', () => {
  it('« Default message » est un bouton encadré (pas « ghost ») qui remet le message par défaut', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), git: true, gitMessage: 'mon message' })
    const w = mount(BackupView)
    await flushPromises()
    const button = w.get('.msg-line button')
    expect(button.text()).toBe('Default message')
    expect(button.classes()).toEqual(['small'])
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.element.value).toBe('mon message')
    await button.trigger('click')
    expect(input.element.value).toBe(input.attributes('placeholder'))
  })
})

describe('clé SSH du push', () => {
  async function mountWith(o: Partial<BackupOverview>) {
    vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), ...o })
    const w = mount(BackupView)
    await flushPromises()
    return w
  }

  it('affiche la valeur reçue, avec son libellé, son exemple et son aide', async () => {
    const w = await mountWith({ git: true, gitSshKey: 'C:\\keys\\id_ed25519' })
    const field = w.get('.ssh-key')
    expect(field.get('.label').text()).toBe('SSH key (push)')
    const input = field.get<HTMLInputElement>('input')
    expect(input.element.value).toBe('C:\\keys\\id_ed25519')
    expect(input.attributes('placeholder')).toBe('C:\\Users\\<you>\\.ssh\\id_ed25519')
    expect(input.attributes('spellcheck')).toBe('false')
    expect(input.element.disabled).toBe(false)
    expect(field.get('small').text()).toContain('without a passphrase')
  })

  it('est désactivé quand git est décoché', async () => {
    const w = await mountWith({ git: false, gitSshKey: '' })
    expect(w.get<HTMLInputElement>('.ssh-key input').element.disabled).toBe(true)
  })

  it('Enregistrer envoie la clé modifiée', async () => {
    const w = await mountWith({ git: true, gitSshKey: '' })
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, gitSshKey: '/k/id' })
    await w.get('.ssh-key input').setValue('  /k/id  ')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ git: true, gitSshKey: '/k/id' }))
    expect(w.get<HTMLInputElement>('.ssh-key input').element.value).toBe('/k/id')
  })
})
