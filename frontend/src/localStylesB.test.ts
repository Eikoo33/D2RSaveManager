import { describe, expect, it } from 'vitest'
import css from './style.css?raw'

// every component, read as text
const components = import.meta.glob<string>('./**/*.vue', { eager: true, query: '?raw', import: 'default' })

interface LocalStyle {
  file: string
  /** literal colours the file keeps, with their reason */
  colours?: Record<string, string>
  /** values of border-radius the file keeps besides the shared ones, with their reason */
  radii?: Record<string, string>
}

const WARNING = 'warning yellow, no variable'
const FOUND = 'green of what was added or went well, no variable'
const AUTOMATIC = 'blue of an automatic or modified entry, no variable'
const TURQUOISE = 'turquoise of the new version banner, kept by its mockup'
const BANNER = 'background and text of a full-width message, no variable'
const TOAST = 'background, frame and text of a success or of a failure, no variable'
const HEADER = 'stone plate of the header and text of its tabs, values of the mockup'
const DRAWING = 'drawing of the hardcore banner'

const PART_B: LocalStyle[] = [
  {
    file: 'App',
    colours: {
      '#211d1a': HEADER,
      '#161412': HEADER,
      '#0c0b0a': HEADER,
      '#c9b48c': HEADER,
      '#f0d48a': HEADER,
      '#3a1714': BANNER,
      '#ffb3ab': BANNER,
      '#33280f': BANNER,
      '#ffd98a': BANNER,
      '#22301f': TOAST,
      '#3f6b37': TOAST,
      '#7a2e28': TOAST,
      '#ffd5d0': TOAST,
    },
  },
  { file: 'components/BackupView' },
  {
    file: 'components/HardcoreBanner',
    colours: { '#d42a1c': DRAWING, '#7d140c': DRAWING, '#f4ecdc': DRAWING, '#3b0d08': DRAWING },
  },
  { file: 'components/ItemBadges', colours: { '#9fc4d6': 'spectral blue of the ethereal state, no variable' } },
  { file: 'components/ItemFavouriteLists' },
  { file: 'components/ItemFavourites' },
  { file: 'components/ItemSearchPicker' },
  { file: 'components/ItemTooltip' },
  { file: 'components/ItemTypeIcon' },
  { file: 'components/LogPanel', colours: { '#ffcc66': WARNING } },
  { file: 'components/MercenaryAuras' },
  { file: 'components/MercenaryCard' },
  { file: 'components/MoveMenu' },
  { file: 'components/MoveView', colours: { '#ffcc66': WARNING } },
  { file: 'components/OwnerPanel' },
  { file: 'components/QuestDetails', colours: { '#ffcc66': WARNING } },
  { file: 'components/QuestsPanel', colours: { '#ffcc66': WARNING } },
  { file: 'components/RunewordPanel' },
  {
    file: 'components/ScansView',
    colours: {
      '#9fd49a': FOUND,
      '#9fc7e8': AUTOMATIC,
      '#2f4a61': AUTOMATIC,
      '#ffcc66': WARNING,
      '#6b5320': WARNING,
    },
  },
  { file: 'components/SetPanel' },
  {
    file: 'components/SettingsDialog',
    colours: { 'rgba(0, 0, 0, 0.6)': 'black veil over the page behind the window, no variable' },
  },
  {
    file: 'components/SizeSelect',
    radii: { '6px': 'row lit inside the rounded open list, value of the mockup' },
  },
  { file: 'components/SkillDetails' },
  { file: 'components/SkillTreesPanel' },
  { file: 'components/SkillsSummary' },
  { file: 'components/StatSources' },
  { file: 'components/StatsPanel' },
  { file: 'components/TransferView' },
  { file: 'components/UniquePanel' },
  { file: 'components/UpdateBanner', colours: { '#0f3236': TURQUOISE, '#8fe3dc': TURQUOISE, '#b5f0ea': TURQUOISE } },
]

const SHARED_RADII = ['0', '50%', 'var(--radius)', 'var(--radius-float)']

/** different matches of a pattern, sorted: its first group, or the whole match without a group */
const matches = (source: string, pattern: RegExp) =>
  [...new Set([...source.matchAll(pattern)].map(([all, group]) => group ?? all))].sort()

const colours = (source: string) => matches(source, /#[0-9a-f]{3,8}\b|(?:rgb|hsl)a?\([^)]*\)/gi)
const radii = (source: string) =>
  matches(source, /border(?:-[a-z]+)*-radius:\s*([^;]+);/g).filter((value) => !SHARED_RADII.includes(value))
const fonts = (source: string) => matches(source, /font-family:\s*([^;]+);/g)

describe.each(PART_B)('local style of $file', ({ file, colours: keptColours = {}, radii: keptRadii = {} }) => {
  const source = components[`./${file}.vue`]

  // an exact list: a kept colour that disappears leaves the list too
  it('takes its colours from the variables, except the listed ones', () => {
    expect(colours(source)).toEqual(Object.keys(keptColours).sort())
  })

  it('has square corners, or the shared radius of what floats', () => {
    expect(radii(source)).toEqual(Object.keys(keptRadii).sort())
  })

  it('uses no other font than the two of the application', () => {
    expect(fonts(source).filter((font) => !['var(--body)', 'var(--display)'].includes(font))).toEqual([])
    expect(source).not.toMatch(/Georgia/)
  })
})

describe('fixes of the local styles', () => {
  it('keeps the header of the log on the background of its window', () => {
    const body = components['./components/LogPanel.vue'].split('\nth {')[1].split('}')[0]
    expect(body).toContain('background: var(--panel);')
  })

  it('derives the border of a tinted badge from its text, whatever the form of the colour', () => {
    const source = components['./components/ItemBadges.vue']
    const body = source.split('\n.tinted,\n.badge-ethereal,\n.badge-skilltab {')[1].split('}')[0]
    expect(body).toContain('border-color: color-mix(in srgb, currentColor 40%, transparent);')
  })
})

describe('elements that float', () => {
  it.each([
    ['App', '.toast'],
    ['components/ItemFavouriteLists', '.item-favourite-lists'],
    ['components/ItemTooltip', '.tooltip'],
    ['components/SizeSelect', '.options'],
    ['components/StatSources', '.sources'],
  ])('rounds the corners of %s (%s)', (file, selector) => {
    const body = components[`./${file}.vue`].split(`\n${selector} {`)[1].split('}')[0]
    expect(body).toContain('border-radius: var(--radius-float);')
  })

  it('squares the composition of a skill placed in its column, which does not float', () => {
    const body = components['./components/SkillDetails.vue'].split('\n.composition :deep(.sources) {')[1].split('}')[0]
    expect(body).toContain('border-radius: var(--radius);')
  })
})

describe('shared style sheet', () => {
  it('has square corners, or the shared radius of what floats', () => {
    expect(css).toMatch(/--radius: 0;\n\s*--radius-float: 12px;/)
    expect(radii(css)).toEqual([])
    expect(css.split('\n.tile-grid > li {')[1].split('}')[0]).toContain('border-radius: var(--radius-float);')
  })

  it('keeps no colour of the old palette', () => {
    expect(css).not.toMatch(/#(d4ad62|0e0c0a|16130f|1e1914|272019|30271e|e5c88f|5e4a2b)\b|rgba?\(212,\s*173,\s*98/i)
  })

  it('writes the names of the items in the font of the text', () => {
    expect(css.split('\n.item-name {')[1].split('}')[0]).toContain('font-family: var(--body);')
    // the only Georgia left: the fallback of the titles
    expect(css.match(/.*Georgia.*/g)).toEqual(["  --display: 'Cinzel', Georgia, serif;"])
  })
})
