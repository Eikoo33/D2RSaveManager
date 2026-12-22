import { describe, expect, it } from 'vitest'
import html from '../index.html?raw'
import tooltip from './components/ItemTooltip.vue?raw'
import css from './style.css?raw'

// files of the fonts folder: only the keys matter, none is loaded
const fontFiles = Object.keys(import.meta.glob('./assets/fonts/*')).map((path) => path.split('/').pop()!)

// every component, read as text
const components = import.meta.glob<string>('./**/*.vue', { eager: true, query: '?raw', import: 'default' })

/** declarations of the first rule whose selector is exactly `selector` */
const rule = (source: string, selector: string) => {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return new RegExp(`(?:^|\\})\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(source.replace(/\/\*[\s\S]*?\*\//g, ''))?.[1]
}

/** value of a declaration (variable or property) of `:root` */
const root = (name: string) =>
  new RegExp(`(?:^|;)\\s*${name}:\\s*([^;]+);`).exec(rule(css, ':root')!)?.[1]

describe('palette of the graphic base', () => {
  it.each([
    ['--bg', '#0b0a09'],
    ['--panel', '#141210'],
    ['--panel-2', '#1d1a17'],
    ['--panel-3', '#26221d'],
    ['--text', '#e9dcc0'],
    ['--muted', '#bcb09a'],
    ['--faint', '#9a8f7d'],
    ['--gold', '#c9a45c'],
    ['--gold-pale', '#e3c98a'],
    ['--gold-dim', '#8a6d3b'],
    ['--gold-deep', '#6e5630'],
    ['--border', '#3a3127'],
    ['--border-strong', '#5a4a30'],
    ['--sapphire', '#3f6fc6'],
    ['--game-red', '#ff4d4d'],
  ])('gives %s the value %s', (name, value) => {
    expect(root(name)).toBe(value)
  })

  it('removes the rounded corners of the shared radius', () => {
    expect(root('--radius')).toBe('0')
  })

  it('writes the unmet requirements in the red of the game', () => {
    expect(rule(tooltip, '.line.unmet')).toContain('color: var(--game-red);')
  })
})

describe('fonts', () => {
  const faces = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map(([, body]) => ({
    family: /font-family:\s*'([^']+)'/.exec(body)?.[1],
    src: /src:\s*url\('([^']+)'\)/.exec(body)?.[1],
    weight: /font-weight:\s*([^;]+);/.exec(body)?.[1],
    display: /font-display:\s*([^;]+);/.exec(body)?.[1],
  }))

  it('declares Cinzel and Source Sans 3 from the files of the application', () => {
    expect(faces).toEqual([
      { family: 'Cinzel', src: './assets/fonts/cinzel-var.ttf', weight: '400 900', display: 'swap' },
      { family: 'Source Sans 3', src: './assets/fonts/sourcesans3-var.ttf', weight: '200 900', display: 'swap' },
    ])
  })

  it('keeps the licence next to each font, and no other font', () => {
    expect(fontFiles.sort()).toEqual([
      'cinzel-OFL.txt',
      'cinzel-var.ttf',
      'sourcesans3-OFL.txt',
      'sourcesans3-var.ttf',
    ])
  })

  it('loads no font and no style sheet from the network', () => {
    for (const source of [css, html, ...Object.values(components)]) {
      expect(source).not.toMatch(/marcellus|fonts\.googleapis|fonts\.gstatic/i)
      expect(source).not.toMatch(/url\(\s*['"]?(https?:)?\/\//i)
      expect(source).not.toMatch(/@import/i)
    }
  })

  it('writes text and numbers in Source Sans 3, with aligned digits', () => {
    expect(root('--body')).toMatch(/^'Source Sans 3', /)
    expect(root('font-family')).toBe('var(--body)')
    expect(root('font-variant-numeric')).toBe('lining-nums tabular-nums')
  })

  it('writes titles in semi-bold Cinzel, their counts in Source Sans 3', () => {
    expect(root('--display')).toMatch(/^'Cinzel', /)
    const titles = rule(css, 'h1,\nh2,\nh3,\n.panel-title')
    expect(titles).toContain('font-family: var(--display);')
    expect(titles).toContain('font-weight: 600;')
    expect(rule(css, ':is(h1, h2, h3, .title, .panel-title, .group-title, .subgroup-title) .faint')).toContain('font-family: var(--body);')
  })

  it('draws the chevron of a foldable title in the body font: Cinzel has no "▾"', () => {
    expect(rule(css, ':is(.group-title, .layout-title) .chevron')).toContain('font-family: var(--body);')
  })

  it.each([
    ['CharacterDetail', '.group-title'],
    ['CollectionWall', '.depth-0 > .group-head'],
    ['CopiesPanel', '.title'],
    ['FolderSidebar', '.section-title'],
    ['ItemsView', '.block-title'],
    ['QuestDetails', 'h5'],
    ['QuestDetails', '.quest-title h4'],
    ['QuestsPanel', '.act th'],
    ['SetPanel', '.title'],
    ['SkillDetails', 'h5'],
    ['SkillDetails', '.skill-title h4'],
    ['StashDetail', '.group-title'],
    ['StashDetail', '.layout-tab-title'],
    ['StashDetail', '.layout-title'],
    ['StashDetail', '.subgroup-title'],
  ])('writes the title of %s (%s) in semi-bold Cinzel', (component, selector) => {
    const style = components[`./components/${component}.vue`].split('<style scoped>')[1]
    expect(rule(style, selector)).toContain('font-family: var(--display);')
    expect(rule(style, selector)).toContain('font-weight: 600;')
  })

  // these h3 follow the global rule of the titles: a local font would override it
  it.each([
    ['BackupSettings', '.list-title'],
    ['CollectionEntryDetail', 'h3'],
    ['ScansView', '.list-title'],
  ])('leaves the global title font to %s (%s)', (component, selector) => {
    const style = components[`./components/${component}.vue`].split('<style scoped>')[1]
    expect(rule(style, selector)).not.toContain('font-family')
  })
})

describe('tabs of the header and sub-tabs', () => {
  const open = "button[role='tab'][aria-selected='true']"
  const styleOf = (path: string) => components[path].split('<style scoped>')[1]
  const tabBars = Object.keys(components).filter((path) => components[path].includes('role="tablist"')).sort()
  const subTabBars = tabBars.filter((path) => path !== './App.vue')

  it('knows every tab bar of the application', () => {
    expect(tabBars).toEqual([
      './App.vue',
      './components/BackupView.vue',
      './components/CharacterDetail.vue',
      './components/SettingsDialog.vue',
      './components/TransferView.vue',
    ])
  })

  it('sets one blue gem in gold in the middle of the gold line of the open tab', () => {
    expect(rule(css, `${open}::before`)).toContain('background: var(--gold);')
    const gem = rule(css, `${open}::after`)
    expect(gem).toContain('left: 50%;')
    expect(gem).toContain('radial-gradient(')
    expect(css.split(`${open}::after`)).toHaveLength(2)
  })

  it('writes a tab as plain text in semi-bold Cinzel, without a slab', () => {
    const tab = rule(css, "button[role='tab']")
    expect(tab).toContain('font-family: var(--display);')
    expect(tab).toContain('font-weight: 600;')
    expect(tab).toContain('background: none;')
    expect(tab).toContain('border: 0;')
    expect(rule(css, "button[role='tab']:hover:not(:disabled)")).toContain('background: none;')
  })

  it.each(tabBars)('marks the open tab of %s by the attribute the gem relies on', (path) => {
    expect(components[path]).toMatch(/role="tab"[^>]*:aria-selected="/)
  })

  it.each(subTabBars)('gives %s the shared sub-tab bar, without a local style of its tabs', (path) => {
    expect(components[path]).toMatch(/class="subtabs[ "][^>]*role="tablist"/)
    expect(styleOf(path)).not.toMatch(/tabs button|role='tab'/)
  })

  it('leaves the gem and the gold line of the header to the shared rules', () => {
    expect(styleOf('./App.vue')).not.toMatch(/radial-gradient|content:/)
  })

  it('draws the double gold line under the header', () => {
    const header = rule(styleOf('./App.vue'), '.top')
    expect(header).toContain('border-bottom: 1px solid var(--gold);')
    expect(header).toMatch(/box-shadow:\s*inset 0 -2px 0 #0c0b0a,\s*inset 0 -3px 0 var\(--gold-deep\);/)
  })
})
