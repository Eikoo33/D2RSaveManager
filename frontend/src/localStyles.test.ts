/** @module-tag integration */
import { describe, expect, it } from 'vitest'
import css from './style.css?raw'
import textures from './textures.css?raw'

/**
 * No component keeps a local value that contradicts the variables of style.css: its literal colours, its rounded
 * corners and its fonts are the ones of the lists below, each with its reason. The components are read from the folder,
 * so a new one is covered without being declared. The lists are exact: a literal that is no longer in its file is
 * removed from them.
 */

// App and every component, read as text, with the style sheets that some of them share
const files = import.meta.glob<string>(['./App.vue', './components/**/*.{vue,css}'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

/** name of each component (`App`, `ItemGrid`…) with its text */
const sources: Record<string, string> = Object.fromEntries(
  Object.entries(files).map(([path, text]) => [path.replace(/^.*\/|\.(vue|css)$/g, ''), text]),
)

/** text of a component without its comments; its script and its template are included (an SVG carries colours) */
const source = (component: string) =>
  sources[component].replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, '').replace(/^\s*\/\/.*$/gm, '')

/** body of a rule of the style of a component; its selector is at the start of a line */
const rule = (component: string, selector: string) => sources[component].split(`\n${selector} {`)[1].split('}')[0]

/** values found by the first group of `pattern`, each one once, sorted */
const found = (text: string, pattern: RegExp) =>
  [...new Set([...text.matchAll(pattern)].map(([, value]) => value.trim()))].sort()

const SHARED_RADII = ['0', 'var(--radius)', 'var(--radius-float)', '50%']
// the display font belongs to the shared rule of the titles (style.css), never to a component
const SHARED_FONTS = ['var(--body)']

const colours = (text: string) => found(text, /(#[0-9a-f]{3,8}\b|(?:rgb|hsl)a?\([^)]*\))/gi)
const localRadii = (text: string) =>
  found(text, /border(?:-\w+)*-radius:\s*([^;]+);/g).filter((radius) => !SHARED_RADII.includes(radius))
const localFonts = (text: string) =>
  found(text, /font-family:\s*([^;]+);/g).filter((font) => !SHARED_FONTS.includes(font))

/** literals allowed in a component, each with its reason */
type Allowed = Record<string, Record<string, string>>

// reasons shared by several literals
const SHADOW = 'black shadow'
const FREE_ROOM = 'badge of the free room of a card: text, frame and background'
const BANNER = 'background and text of a full-width message'
const HEADER = 'stone plate of the header and text of its tabs, values of the mockup'
const HARDCORE = 'drawing of the hardcore banner'
const TURQUOISE = 'turquoise of a new version (notice, state in the About window), kept by its mockup'
const WELL = 'recessed cells of the grids: background, lines and rim'
const TILE = 'background of an item tile, at rest and hovered'
const PORTRAIT = 'background of the portrait'
const NESTED = 'row of a floating menu: its corner follows the one of the menu, 4 px inside'

const COLOURS: Allowed = {
  AboutDialog: {
    '#0f3236': TURQUOISE,
    '#1d5b61': TURQUOISE,
    '#5fd6cc': TURQUOISE,
    '#8fe3dc': TURQUOISE,
    '#d4f7f3': TURQUOISE,
  },
  App: {
    '#211d1a': HEADER,
    '#161412': HEADER,
    '#0c0b0a': HEADER,
    '#c9b48c': HEADER,
    '#f0d48a': HEADER,
    '#3a1714': BANNER,
    '#ffb3ab': BANNER,
    '#33280f': BANNER,
    '#ffd98a': BANNER,
    '#5fd6cc': TURQUOISE,
  },
  BackupHistory: { '#6b2f2a': 'border of the red badge of a git error' },
  CharacterCard: { 'rgba(0, 0, 0, 0.35)': SHADOW, '#fff': 'number of the level, over the portrait' },
  CharacterDetail: {
    '#3a2d20': PORTRAIT,
    '#19140f': PORTRAIT,
    'rgba(0, 0, 0, 0.45)': SHADOW,
  },
  CharactersView: {
    '#a6e0a6': FREE_ROOM,
    '#2f7a3a': FREE_ROOM,
    'rgba(24, 92, 38, 0.35)': FREE_ROOM,
  },
  ComparedCards: { 'rgba(0, 0, 0, 0.8)': SHADOW },
  EquipmentDoll: {
    '#3f3933': WELL,
    'rgba(30, 25, 19, 0.85)': TILE,
    'rgba(60, 48, 34, 0.9)': TILE,
  },
  HardcoreBanner: { '#d42a1c': HARDCORE, '#7d140c': HARDCORE, '#f4ecdc': HARDCORE, '#3b0d08': HARDCORE },
  ItemBadges: { '#9fc4d6': 'spectral blue of the ethereal state' },
  ItemGrid: {
    '#12100e': WELL,
    '#2a251f': WELL,
    '#3f3933': WELL,
    'rgba(30, 25, 19, 0.85)': TILE,
    'rgba(60, 48, 34, 0.9)': TILE,
    'rgba(120, 100, 70, 0.18)': 'hatching of a cell taken by a hidden item',
  },
  ItemResultRow: { 'rgba(8, 7, 6, 0.35)': 'darker background of the copies under their group' },
  PickMark: { '#1a1408': 'dark tick on its gold plate' },
  UpdateBanner: {
    '#0f3236': TURQUOISE,
    '#1d5b61': TURQUOISE,
    '#3d8f96': TURQUOISE,
    '#8fe3dc': TURQUOISE,
    '#d4f7f3': TURQUOISE,
  },
}

const RADII: Allowed = {
  ComparedLine: { '4px': 'line lit in the text of a card, value of the mockup' },
  ExportMenu: { 'calc(var(--radius-float) - 4px)': NESTED },
  SizeSelect: { '6px': 'row lit inside the rounded open list, value of the mockup' },
}

const FONTS: Allowed = {
  BackupHistory: { 'var(--mono, monospace)': 'text of a commit message, in a fixed-width font' },
}

/** literals of a component that the list allows, sorted like the ones found */
const allowed = (list: Allowed, component: string) => Object.keys(list[component] ?? {}).sort()

describe.each(Object.keys(sources))('local styles of %s', (component) => {
  it('writes no other colour than the variables and its allowed literals', () => {
    expect(colours(source(component))).toEqual(allowed(COLOURS, component))
  })

  it('has square corners, or the shared radius of what floats', () => {
    expect(localRadii(source(component))).toEqual(allowed(RADII, component))
  })

  it('uses the shared fonts, never Georgia', () => {
    expect(localFonts(source(component))).toEqual(allowed(FONTS, component))
    expect(source(component)).not.toContain('Georgia')
  })
})

describe('files read by these tests', () => {
  it('are App, every component and every shared style sheet, whatever their folder, each under a name of its own', () => {
    const all = Object.keys(import.meta.glob(['./**/*.{vue,css}', '!./*.css']))
    expect(Object.keys(files).sort()).toEqual(all.sort())
    expect(Object.keys(sources)).toHaveLength(all.length)
  })

  it('all have a text: Vitest empties a style sheet that css.include does not name', () => {
    expect(Object.keys(files).filter((path) => !files[path].trim())).toEqual([])
  })
})

describe('lists of the allowed literals', () => {
  it('read the style sheets shared by components, not only the components', () => {
    expect(rule('itemRow', '.row')).toContain('display: grid;')
  })

  it('name only components that exist', () => {
    const listed = [COLOURS, RADII, FONTS].flatMap(Object.keys)
    expect(listed.filter((component) => !(component in sources))).toEqual([])
  })
})

describe('variables of the colours shared by the components', () => {
  it.each([
    ['--ok', '#9fd49a'],
    ['--ok-border', '#35603a'],
    ['--warn', '#ffcc66'],
    ['--warn-border', '#6b5320'],
    ['--automatic', '#9fc7e8'],
    ['--automatic-border', '#2f4a61'],
    ['--chosen-bg', '#2a2118'],
    ['--spot-line', '#3f9a4c'],
    ['--spot-bg', 'rgba(60, 170, 80, 0.06)'],
    ['--veil', 'rgba(0, 0, 0, 0.6)'],
    ['--well', '#080706'],
    ['--mark-bg', 'rgba(8, 7, 6, 0.8)'],
    ['--black', '#000'],
  ])('gives %s its value', (variable, value) => {
    expect(css).toContain(`\n  ${variable}: ${value};\n`)
  })

  it('leaves no literal in three components or more: such a colour has a variable', () => {
    const uses = Object.keys(sources).flatMap((component) => colours(source(component)))
    expect(uses.filter((colour) => uses.filter((other) => other === colour).length >= 3)).toEqual([])
  })
})

describe('fixes of the local styles', () => {
  it('keeps the header of the log on the background of its window', () => {
    expect(rule('LogList', 'th')).toContain('background: var(--panel);')
  })

  it('fills the height of its tab with the log, whose list is the only part that scrolls', () => {
    expect(rule('SettingsDialog', '.fills')).toContain('flex: 1 0 0;')
    expect(sources.SettingsDialog).toContain(`role="tabpanel" :class="{ fills: tab === 'log' }"`)
    expect(rule('LogPanel', '.log-panel')).toContain('flex: 1 1 0;')
    expect(rule('LogList', '.log-list')).toContain('flex: 1 1 0;')
    expect(rule('LogList', '.table-wrap')).toContain('flex: 1 1 0;')
    expect(rule('LogList', '.table-wrap')).toContain('overflow: auto;')
    expect(rule('LogList', '.table-wrap')).not.toContain('max-height')
  })

  it('gives the row of an error and of a warning a coloured edge', () => {
    expect(rule('LogList', '.error > td:first-child')).toContain('box-shadow: inset 3px 0 0 var(--game-red);')
    expect(rule('LogList', '.warn > td:first-child')).toContain('box-shadow: inset 3px 0 0 var(--warn);')
  })

  it('derives the border of a tinted badge from its text, whatever the form of the colour', () => {
    expect(rule('ItemBadges', '.tinted,\n.badge-ethereal,\n.badge-skilltab')).toContain(
      'border-color: color-mix(in srgb, currentColor 40%, transparent);',
    )
  })
})

describe('values and links that open something', () => {
  it('underlines a value that has sources, whose colour stays the one of the value', () => {
    expect(rule('SourcedValue', '.value')).toContain('text-decoration: underline dotted var(--muted);')
    expect(rule('SourcedValue', '.value:hover:not(:disabled),\n.value:focus-visible')).toMatch(
      /color: inherit;\s*text-decoration-color: var\(--gold\);/,
    )
  })

  it('underlines the item names of a composition, like the owner names', () => {
    expect(rule('StatSources', '.link')).toContain('text-decoration-color: var(--gold-deep);')
  })
})

describe('Skills tab and its summary, 250 px wide', () => {
  /** width of a rule in px: `property` of `selector` in a component */
  const px = (component: string, selector: string, property: string) =>
    Number(new RegExp(`(?:^|[\\s;])${property}: (\\d+)px`).exec(rule(component, selector))![1])

  it('keeps the summary beside the trees only where their columns have 76 px, otherwise puts it under them', () => {
    // three trees of three columns of 76 px, with their margins and their frame, the borders shared
    const trees = 3 * (3 * 76 + 2 * px('SkillTreesPanel', '.tree', '--side') + 2) - 2
    const summary = px('CharacterDetail', '.body', '--preview-width')
    const gap = px('CharacterDetail', '.body.beside-trees', '--column-gap')
    // the query counts the 10 px of the scroll bar
    const [, threshold, narrow] = /@container \(width < (\d+)px\) \{\n  \.body\.beside-trees \{([\s\S]*?)\n\}/.exec(
      source('CharacterDetail'),
    )!
    expect(Number(threshold)).toBe(trees + gap + summary + 10)
    expect(narrow).toContain('grid-template-columns: minmax(0, 1fr);')
    expect(narrow).toMatch(/\.beside-trees > \.preview-column \{\s*contain: none;/)
    expect(narrow).toMatch(/\.beside-trees \.preview \{\s*position: static;\s*max-height: none;/)
  })

  it('holds the three trees on one line down to a window of 1100 px, then wraps them', () => {
    // three columns of 60 px in each tree
    const trees = 3 * 182 - 2
    expect(source('SkillTreesPanel')).toContain(`@container skill-trees (width < ${trees}px)`)
    // columns of 181 px: each tree is 1 px wider, over the border of the next one
    expect(rule('SkillTreesPanel', '.trees')).toContain('padding-right: 1px;')
    expect(rule('SkillTreesPanel', '.tree')).toContain('margin-right: -1px;')
    // narrower, they wrap, all three of the same width
    expect(source('SkillTreesPanel')).toMatch(/\(width < 544px\) \{[^@]*grid-template-columns: repeat\(2, 181px\);/)
    expect(source('SkillTreesPanel')).toMatch(/\(width < 363px\) \{[^@]*?grid-template-columns: 181px;/)
    // width of the sheet at 1100 px, without its scroll bar
    expect(552).toBeGreaterThanOrEqual(trees)
  })

  it('draws a gold line between two trees side by side, from their gold strip, fading out at the very bottom', () => {
    const line = rule('SkillTreesPanel', '.tree + .tree::before')
    // over the border that the two trees share
    expect(line).toMatch(/position: absolute;\s*inset: 0 auto 0 -1px;\s*width: 2px;/)
    expect(line).toContain('background: linear-gradient(var(--gold) 85%, transparent);')
    expect(rule('SkillTreesPanel', '.tree')).toContain('position: relative;')
  })

  it('draws no line at the left of a tree that starts a row', () => {
    const css = source('SkillTreesPanel')
    // two trees on a row, then one; at the same specificity, the query wins by coming after the line
    const two = css.indexOf('(width < 544px)')
    const one = css.indexOf('(width < 363px)')
    expect(css.slice(two, one)).toMatch(/\.tree:nth-child\(3\)::before \{\s*content: none;/)
    expect(css.slice(one)).toMatch(/^[^@]*?\.tree \+ \.tree::before \{\s*content: none;/)
    expect(css.indexOf('.tree + .tree::before')).toBeLessThan(two)
  })

  it('puts the title of a tree on a band as wide as the tree, whatever its side padding, closed by a thin line', () => {
    const band = rule('SkillTreesPanel', '.tree .panel-title')
    // 2 px of the 12 px of padding of a block stay above it, for the gold strip
    expect(rule('SkillTreesPanel', '.tree')).toContain('padding-inline: var(--side);')
    expect(band).toContain('margin: -10px calc(-1 * var(--side)) 10px;')
    expect(source('SkillTreesPanel')).toMatch(/\(width < 580px\) \{\s*\.tree \{\s*--side: 0px;/)
    expect(band).toContain('border-bottom: 1px solid var(--gold-dim);')
    expect(band).toContain('color: var(--gold-pale);')
    // the frame of the skills of the items keeps the plain title of a block
    expect(rule('SkillTreesPanel', '.item-skills .panel-title')).toMatch(/^\s*text-align: center;\s*$/)
  })

  it('gives the bands of a row the height of the highest one, its title centred, so that the first icons align', () => {
    // each tree takes its two rows, title and skills, from the grid that the trees share
    expect(rule('SkillTreesPanel', '.trees')).toMatch(/display: grid;[^}]*grid-auto-rows: auto 1fr;/)
    expect(rule('SkillTreesPanel', '.tree')).toMatch(/display: grid;\s*grid-row: span 2;\s*grid-template-rows: subgrid;/)
    expect(rule('SkillTreesPanel', '.tree .panel-title')).toMatch(/display: grid;\s*align-content: center;/)
  })

  it('lightens the background of the middle tree a little, under the veil of its block', () => {
    expect(rule('SkillTreesPanel', '.tree:nth-child(2)')).toMatch(
      /^\s*background-color: color-mix\(in srgb, var\(--gold\) 4\.5%, transparent\);\s*$/,
    )
  })

  it('stops the trees at rows of about 110 px, under the band of their title', () => {
    expect(rule('SkillTreesPanel', '.trees')).toContain('max-height: 722px;')
  })

  it('spreads the trees over the free width and height of the tab, never narrower nor lower than their cells', () => {
    expect(rule('SkillTreesPanel', '.skill-trees')).toContain('flex: 1 0 auto;')
    expect(rule('SkillTreesPanel', '.trees-block')).toContain('flex: 1 0 auto;')
    expect(rule('SkillTreesPanel', '.trees')).toContain('flex: 1 0 auto;')
    expect(rule('SkillTreesPanel', '.trees')).toContain('grid-template-columns: repeat(3, minmax(181px, 1fr));')
    expect(rule('SkillTreesPanel', '.grid')).toContain(
      'grid-template: repeat(6, minmax(84px, 1fr)) / repeat(3, minmax(0, 1fr));',
    )
  })

  it('keeps the name of a skill in its column, apart from the next names', () => {
    expect(rule('SkillTreesPanel', '.name')).toContain('max-width: calc(100% - 8px);')
    // a word is never cut: the longest ones take their whole column
    expect(rule('SkillTreesPanel', '.name')).toContain('min-width: min-content;')
    expect(rule('SkillTreesPanel', '.name')).not.toContain('overflow-wrap')
    // columns under 62 px (window of 1100 px): "Concentration" and "Immobilisation", side by side, would touch
    expect(source('SkillTreesPanel')).toMatch(/\(width < 562px\) \{[^@]*\.tree \.name \{\s*letter-spacing: -0\.2px;/)
  })

  // no arrow passes behind a name: it starts under it (SkillTreesPanel.test.ts) and goes round the skills on its way
  it('draws no background under the name of a skill: the one of its block fades', () => {
    expect(rule('SkillTreesPanel', '.name')).not.toContain('background')
  })

  it('lays the level on the corner of its icon: it shows its composition and is clicked like the icon', () => {
    expect(rule('SkillLevel', '.level')).toMatch(/position: absolute;[^}]*cursor: pointer;/)
    expect(rule('SkillLevel', '.level')).not.toContain('pointer-events')
    // the frame of the icon answers to a pointer on the level too
    expect(rule('SkillTreesPanel', '.pick:hover .skill-icon,\n.skill:has(> .level:hover) .skill-icon')).toContain(
      'border-color: var(--gold-dim);',
    )
  })

  it('opens the composition of a level beside it, over the levels of the other skills', () => {
    // the bubble keeps the z-index and the pointer-events of StatSources, and takes its place from the measures
    expect(rule('SkillLevel', '.sources.bubble')).toMatch(/right: auto;\s*margin: 0;/)
    expect(rule('SkillLevel', '.sources.bubble')).not.toMatch(/z-index|pointer-events/)
    // a cell is not a stacking context, and no tree cuts what goes past it
    expect(rule('SkillTreesPanel', '.skill')).toContain('position: relative;')
    expect(rule('SkillTreesPanel', '.skill')).not.toContain('z-index')
    for (const selector of ['.skill-trees', '.trees-block', '.trees', '.tree', '.grid', '.cells'])
      expect(rule('SkillTreesPanel', selector)).not.toContain('overflow')
  })

  it('writes the source of a bonus under it, and lets the lines of a composition wrap', () => {
    expect(rule('SkillsSummary', '.bonuses th,\n.bonuses td')).toContain('display: block;')
    expect(rule('SkillDetails', '.composition :deep(table)')).toContain('white-space: normal;')
  })
})

describe('elements that float', () => {
  it('rounds the corners of the composition of a value', () => {
    expect(rule('StatSources', '.sources')).toContain('border-radius: var(--radius-float);')
  })

  it('opens the composition of a value over its row: it catches the mouse once pinned, under a hovered one', () => {
    expect(rule('SourcedValue', '.detailed')).toContain('position: relative;')
    expect(rule('StatSources', '.sources')).toMatch(/z-index: 20;[^}]*pointer-events: none;/)
    expect(rule('SourcedValue', '.pinned :deep(.sources)')).toContain('pointer-events: auto;')
    expect(rule('SourcedValue', '.detailed:not(.pinned) :deep(.sources)')).toContain('z-index: 21;')
  })

  /** body of a rule of style.css; its selector is at the start of a line */
  const shared = (selector: string) => css.split(`\n${selector} {`)[1].split('}')[0]

  it('gives the floating look once, for the blocks of a floating card and for every element of class floats', () => {
    expect(css).toContain('\n.floats,\n.card-column.floating > .card-block {')
    const look = shared('.card-column.floating > .card-block')
    expect(look).toContain('border: 1px solid var(--gold-dim);')
    expect(look).toContain('border-radius: var(--radius-float);')
    expect(look).toContain('box-shadow: var(--shadow-float);')
  })

  it.each([
    ['CollectionProgressChart', 'periods', '.periods'],
    ['ExportMenu', 'options', '.options'],
    ['FavouriteListMenu', 'menu', '.menu'],
    ['SizeSelect', 'options', '.options'],
  ])('gives the open menu of %s the shared floating look', (component, name, selector) => {
    expect(source(component)).toContain(`class="${name} floats"`)
    expect(rule(component, selector)).not.toMatch(/border|background|box-shadow/)
  })

  it('gives every message of the last action the shared floating look, whatever its kind', () => {
    expect(source('App')).toContain('class="toast floats"')
    // its hairline is the full gold of the mockup, over the page
    expect(rule('App', '.toast')).toContain('border-color: var(--gold);')
    expect(rule('App', '.toast')).not.toMatch(/background|box-shadow|radius|[^-]color:/)
    expect(source('App')).not.toMatch(/\.toast\.(ok|info|error)\b/)
  })

  it('rounds the entries of the buffer and of the favourites, and the tiles of "Move to…"', () => {
    expect(shared(':is(.tile-grid > li, .item-frame)')).toContain('border-radius: var(--radius-float);')
    expect(rule('FavouriteEntries', '.entry')).toContain('border-radius: var(--radius-float);')
  })

  it('marks the current choice of an open list in gold, with a tick', () => {
    expect(rule('SizeSelect', '.options li.selected')).toContain('color: var(--gold);')
    expect(rule('SizeSelect', '.options li.selected::after')).toContain("content: '✓';")
  })

  it('draws the grip of a card that can be moved once', () => {
    expect(shared('.grip')).toContain('cursor: move;')
    expect(shared('.grip')).toContain('touch-action: none;')
  })

  it('draws the dot of the band in the green of a success while the game runs, in the red of an error otherwise', () => {
    expect(rule('OverlayBand', '.dot.on')).toContain('background: var(--ok);')
    expect(rule('OverlayBand', '.dot.off')).toContain('background: var(--error);')
  })

  // the game shows through the head of the card: light dots with a dark rim show on snow as in a cave
  it('draws the dots of the grip of an overlay card in light gold with a dark rim', () => {
    const dots = rule('OverlaySurface', '.overlay-head.grip::before')
    expect(dots).toMatch(/radial-gradient\(circle, var\(--gold-pale\) [\d.]+px, var\(--black\)/)
  })

  it('draws the pin and the ✕ of an overlay card in light gold with a dark rim, a pinned pin staying gold', () => {
    const tools = '.overlay-head.grip :deep(.tools button'
    expect(rule('OverlaySurface', `${tools}:not(:hover, [aria-pressed='true']))`)).toContain('color: var(--gold-pale);')
    const sides = rule('OverlaySurface', `${tools})`).match(/drop-shadow\((-?[01](px)? ){2}0 var\(--black\)\)/g)
    expect(sides).toHaveLength(4)
  })

  it.each([
    ['MoveView', '.item-cards'],
    ['FavouritesView', '.item-cards'],
    ['SpareView', '.item-cards'],
    ['CharacterDetail', '.item-cards'],
    ['StashDetail', '.item-cards'],
  ])('draws the cards moved over the windows of %s above their frames', (view, selector) => {
    expect(css).toMatch(/\.window::before,[^}]*z-index: 2;/)
    expect(rule(view, selector)).toContain('z-index: 5;')
  })

  it('places the card of the Overview from the body of the sheet, at the width of the mockup', () => {
    expect(rule('CharacterDetail', '.body')).toContain('position: relative;')
    expect(rule('CharacterDetail', '.item-cards')).toMatch(/position: absolute;[^}]*top: 0;[^}]*left: 0;/)
    expect(rule('CharacterDetail', '.item-card')).toMatch(/position: absolute;[^}]*width: 300px;/)
    // the grids take the room of the right column
    expect(rule('CharacterDetail', '.body.whole')).toContain('grid-template-columns: minmax(0, 1fr);')
  })

  it('places the card of the grids of a shared stash like the one of a character', () => {
    for (const selector of ['.item-cards', '.item-card', '.item-card:focus'])
      expect(rule('StashDetail', selector)).toBe(rule('CharacterDetail', selector))
    expect(rule('StashDetail', '.body')).toContain('position: relative;')
  })

  it('squares the composition of a skill placed in its column, which does not float', () => {
    expect(rule('SkillDetails', '.composition :deep(.sources)')).toContain('border-radius: var(--radius);')
  })
})

describe('badge of an archive folder', () => {
  it('is never wider than its place: a long text is shortened, on one line', () => {
    // the sentence for a screen reader is out of the flow: it stays with its badge when a list scrolls
    expect(rule('FolderBadge', '.badge')).toMatch(/position: relative;\s*box-sizing: border-box;\s*max-width: 100%;/)
    expect(rule('FolderBadge', '.folder-name')).toMatch(/overflow: hidden;\s*text-overflow: ellipsis;/)
  })

  it('takes a part of the line of a copy at most: the owner stays readable before a long folder', () => {
    expect(rule('CopyList', '.owners .badge')).toMatch(/flex: none;\s*max-width: 50%;/)
    // less in a collection entry, whose line also has the class of the owner
    expect(rule('CollectionEntryDetail', '.copies .badge')).toContain('max-width: 40%;')
  })
})

describe('button that puts an archived character back in the game', () => {
  it('wraps its label at 40 % of the header, its icon (17 px) and their gap (8 px) not counted', () => {
    expect(rule('CharacterDetail', '.restore')).toContain('max-width: calc(40% + 25px);')
  })
})

describe('card of an item, a column of blocks', () => {
  /** body of a rule of style.css; its selector is at the start of a line */
  const shared = (selector: string) => css.split(`\n${selector} {`)[1].split('}')[0]

  it('keeps the square frame of the panels when it is docked in its page', () => {
    expect(shared('.card-block')).toContain('border: 1px solid var(--gold-deep);')
    expect(shared('.card-block')).not.toContain('radius')
  })

  it('rounds its blocks only when it floats', () => {
    const floating = shared('.card-column.floating > .card-block')
    expect(floating).toContain('border-radius: var(--radius-float);')
    expect(floating).toContain('box-shadow: var(--shadow-float);')
  })

  it.each([
    'CopiesPanel',
    'CopyList',
    'ItemCardColumn',
    'ItemFavouriteLists',
    'ItemTooltip',
    'ReferenceItemText',
    'SetPanel',
    'itemText',
  ])('leaves the frame of the blocks of %s to the shared rules', (component) => {
    expect(source(component)).not.toMatch(/border-radius|box-shadow/)
  })

  it('writes a value that varies in the gold of the rolls, among the blue of the other properties', () => {
    expect(rule('itemText', '.props')).toContain('color: var(--q-magic);')
    expect(rule('ReferenceItemText', '.variable')).toContain('color: var(--gold);')
  })

  it('writes the bonuses of the whole set in their pale gold, over the green of the own bonuses of the item', () => {
    expect(rule('itemText', '.set')).toContain('color: var(--q-set);')
    expect(rule('ReferenceItemText', '.set.q-set-bonus')).toContain('color: var(--q-set-bonus);')
  })

  it('shows four favourite lists at most, then scrolls, never cutting a line', () => {
    const px = (text: string, property: string) => Number(new RegExp(`\\b${property}: (\\d+)px;`).exec(text)?.[1])
    const lists = rule('ItemFavouriteLists', '.lists')
    const line = rule('ItemFavouriteLists', '.lists > li')
    expect(lists).toContain('overflow-y: auto;')
    expect(px(lists, 'max-height')).toBe(4 * px(line, 'height'))
    expect(line).toContain('white-space: nowrap;')
  })

  it('shortens a long name of a favourite list, never over its number of items', () => {
    expect(rule('ItemFavouriteLists', '.link')).toMatch(/min-width: 0;\s*overflow: hidden;\s*text-overflow: ellipsis;/)
    expect(rule('ItemFavouriteLists', '.size')).toMatch(/flex: none;\s*margin-left: auto;/)
  })

  it('draws the lines of the favourite lists behind the gold line of the copies', () => {
    const line = 'border-left: 2px solid var(--gold-deep);'
    expect(rule('CopyList', '.owners')).toContain(line)
    expect(rule('ItemFavouriteLists', '.lists')).toContain(line)
  })

  it('keeps its buttons in the corner of its band, docked or floating, over the shared plate', () => {
    const band = rule('CardPlace', '.where')
    expect(band).toContain('position: relative;')
    // the metal and its gold strip are in textures.css: a background or a border here would hide them
    expect(band).not.toMatch(/background|border/)
  })

  it('leaves the room of its buttons to the first line alone: the next ones take the whole width', () => {
    expect(rule('ItemCardColumn', '.where.closable')).toContain('--tools: 26px;')
    expect(rule('ItemCardColumn', '.where.pinnable')).toContain('--tools: 54px;')
    expect(rule('ItemCardColumn', '.where.foldable')).toContain('--tools: 82px;')
    const room = rule('CardPlace', '.lines::before')
    // the buttons end where the second line starts (padding of 9 px, line of 20 px): no text runs under them
    expect(rule('CardTools', '.tools')).toMatch(/top: 8px;[^}]*height: 21px;/)
    expect(room).toMatch(/float: right;\s*width: var\(--tools, 0\);\s*height: 20px;/)
    expect(source('ItemCardColumn') + source('CardPlace')).not.toContain('padding-right')
  })

  it('draws a smaller portrait in a narrow card, for its lines to keep their room', () => {
    expect(source('CardPlace')).toMatch(/\.where \{[^}]*container: item-band \/ inline-size;/)
    expect(rule('OwnerPortrait', '.owner-portrait')).toMatch(/width: 64px;\s*height: 84px;/)
    const narrow = source('OwnerPortrait').split('@container item-band (width <= 290px) {')[1]
    expect(narrow).toMatch(/\.owner-portrait \{\s*width: 52px;\s*height: 68px;/)
  })

  it('wraps a long name of item or of owner inside its band, and shortens the one of a folder', () => {
    expect(rule('CardPlace', '.lines')).toMatch(/min-width: 0;\s*overflow-wrap: anywhere;/)
    expect(source('CardPlace')).toMatch(/<FolderBadge class="folder" :folder="place\.folder" \/>/)
  })

  it('never cuts nor scrolls the description, unless the page limits its height (.card-beside, .in-view)', () => {
    expect(rule('ItemCardColumn', '.description')).toContain('flex: none;')
    const styles = ['ItemCardColumn', 'CardPlace', 'ItemTooltip', 'itemText'].map(source).join()
    expect(styles).not.toMatch(/overflow(-[xy])?:/)
  })

  it('keeps the images of a block in the same small square, for a runeword like for a unique', () => {
    expect(shared('.card-block .type-icon.small')).toContain('height: 26px !important;')
  })
})

describe('card of an item docked beside a list', () => {
  /** body of a rule of `text`; its selector is at the start of a line, indented or not */
  const body = (text: string, selector: string) =>
    text.replace(/\n +/g, '\n').split(`\n${selector} {`)[1]?.split('}')[0] ?? ''
  const narrow = '@container card-beside (width <= 1002px) {'

  it('gives the list the width that the card leaves, over the height of the window', () => {
    expect(body(css, '.card-beside')).toContain('container: card-beside / inline-size;')
    expect(body(css, '.card-beside')).toContain('min-height: 0;')
    expect(body(css, '.card-beside > :first-child')).toMatch(/flex: 1;\s*min-width: 0;/)
  })

  it('is 336 px wide, 306 px in a narrow window', () => {
    expect(body(css, '.card-beside > .card-column')).toMatch(/flex: none;\s*box-sizing: content-box;\s*width: 336px;/)
    expect(body(css.split(narrow)[1], '.card-beside > .card-column')).toContain('width: 306px;')
  })

  it('takes the height of the copies before the one of the description', () => {
    const block = body(css, '.card-beside > .card-column > .card-block')
    // a header alone is 39 px high: lower, the block would scroll for nothing
    expect(block).toMatch(/flex: 0 1000 auto;\s*min-height: 39px;\s*overflow-y: auto;/)
    expect(body(css, '.card-beside > .card-column > .description')).toMatch(/flex-shrink: 1;\s*min-height: 160px;/)
    // the copies scroll under their title
    expect(body(css, '.card-beside > .card-column > .card-block > ul')).toMatch(/min-height: 0;\s*overflow-y: auto;/)
    expect(body(css, '.card-beside > .card-column .card-band')).toContain('flex: none;')
  })

  it('keeps the favourite lists whole beside a list, without the height kept for two copies', () => {
    expect(body(css, '.card-beside > .card-column > .item-favourite-lists')).toMatch(/flex: none;\s*min-height: 0;/)
    const copies = '.card-beside > .card-column > .card-block:not(.item-favourite-lists):has(> .card-band + *)'
    expect(body(css, copies)).toContain('min-height: 94px;')
  })

  it('hides the status marks of the rows in a narrow window, only while a card is open', () => {
    expect(body(sources.itemRow.split(narrow)[1], '.card-beside:has(> .card-column) .col-props')).toContain(
      'display: none;',
    )
    expect(sources.itemRow).not.toContain('@media')
  })

  it('keeps the buttons of a row in a last column of fixed width, never cut since a menu hangs from it', () => {
    // two buttons of 32 px and their gap
    expect(rule('itemRow', '.row-buttons')).toContain('flex: 0 0 68px;')
    expect(rule('itemRow', '.row-buttons')).toContain('justify-content: flex-end;')
    expect(rule('itemRow', '.row-buttons')).not.toContain('overflow')
  })

  it('allows the words of the status marks, by the width of their column', () => {
    expect(rule('itemRow', '.col-props')).toContain('container: badge-words / inline-size;')
  })

  it('keeps there the lines that differ between copies, under the name, without the status marks', () => {
    const shared = sources.itemRow.split(narrow)[1]
    expect(body(shared, '.card-beside:has(> .card-column) .col-props:has(> .differences)')).toMatch(
      /display: flex;\s*grid-area: 2 \/ 2 \/ auto \/ -1;/,
    )
    expect(body(shared, '.card-beside:has(> .card-column) .item-badges')).toContain('display: none;')
  })

  it('leaves the width of the card to the shared rules in the Items tab', () => {
    expect(rule('ItemsView', '.layout')).toContain('grid-template-columns: 264px minmax(0, 1fr);')
    expect(sources.ItemsView).not.toContain('@media')
  })
})

describe('floating card kept inside a page that never scrolls as a whole', () => {
  /** body of a rule of style.css; its selector is at the start of a line */
  const card = (selector: string) => css.split(`\n.card-column.in-view > ${selector} {`)[1]?.split('}')[0] ?? ''

  it('takes the height of the rolls first, then of the description, then of the favourite lists', () => {
    expect(card('.card-block')).toMatch(/flex: 0 1000000 auto;\s*min-height: min\(93px, 0\.24 \* var\(--shared\)\);/)
    expect(card('.description')).toMatch(/flex-shrink: 1000;\s*min-height: 0;/)
    expect(card('.description:not(:has(> .folded))')).toContain('min-height: min(210px, 0.5 * var(--shared));')
    expect(card('.item-favourite-lists')).toMatch(/flex-shrink: 1;\s*min-height: min\(78px, 0\.2 \* var\(--shared\)\);/)
  })

  it('takes the height of the favourite lists before the one of the description under a short band', () => {
    expect(card('.description:has(> .short) ~ .card-block:not(.card-tabs)')).toMatch(
      /flex-shrink: 1000000;\s*min-height: min\(78px, 0\.24 \* var\(--shared\)\);/,
    )
    expect(rule('CardPlace', '.where:is(.folded, .short)')).toContain('min-height: 35px;')
  })

  it('shares out its height less the tabs and the gaps: the lowest card fits too', () => {
    const column = css.split('\n.card-column.in-view {')[1].split('}')[0]
    expect(column).toContain('--shared: calc(var(--card-limit, 100cqh) - 60px);')
  })

  it('keeps the tabs at the height of their line, out of the parts that give their height', () => {
    expect(card('.card-tabs')).toMatch(/flex: none;\s*min-height: 0;/)
  })

  it('scrolls each part under its band, which stays in view with the owner and the buttons', () => {
    expect(card('.card-block > :is(.tooltip, ul)')).toMatch(/min-height: 0;\s*overflow-y: auto;/)
    expect(card('.card-block > :is(.where, .card-band)')).toContain('flex: none;')
  })
})

describe('row of a result in the panel of the overlay', () => {
  // 90 px hold "×12 exemplaires": up to two digits, the owners stay aligned from row to row
  it('keeps its number of copies on one line, whatever its length: the name gives the room', () => {
    expect(rule('OverlayResult', '.copies')).toContain('white-space: nowrap;')
    expect(rule('OverlayResult', '.result')).toContain(
      'grid-template-columns: 30px minmax(0, 1fr) 210px minmax(90px, max-content);',
    )
    expect(rule('OverlayResult', '.line')).toMatch(/overflow: hidden;\s*text-overflow: ellipsis;/)
  })
})

describe('shared style sheet', () => {
  it('has square corners, or the shared radius of what floats', () => {
    expect(css).toMatch(/--radius: 0;\n\s*--radius-float: 12px;/)
    expect(localRadii(css)).toEqual([])
    const tile = css.split('\n:is(.tile-grid > li, .item-frame) {')[1].split('}')[0]
    expect(tile).toContain('border-radius: var(--radius-float);')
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

/**
 * A hovered element that changes its size can leave the mouse: it takes its size back, is hovered again, and so on. A
 * repeated size is refused too: it wins over the size that a more precise place gives to the element.
 */
describe('hover', () => {
  const SIZE = /^((min-|max-)?(width|height)|(margin|padding)(-.+)?|font(-size)?|line-height)$/
  /** a border has no width in its colour, its style nor its image */
  const BORDER = /^border(-(top|right|bottom|left|block|inline)(-(start|end))?)?(-width)?$/
  const isSize = (property: string) => SIZE.test(property) || BORDER.test(property)
  const sheets = { style: css, textures, ...sources }

  /** the rules of a sheet, or of the styles of a component, that are for the hover and set a size */
  const resized = (text: string) => {
    const styles = [...text.matchAll(/<style[^>]*>([^]*?)<\/style>/g)].map(([, style]) => style)
    const rules = (text.includes('<template>') ? styles.join('') : text).replace(/\/\*[^]*?\*\//g, '')
    return [...rules.matchAll(/([^{}]+){([^{}]*)}/g)]
      .filter(([, selector]) => selector.replace(/:not\([^()]*\)/g, '').includes(':hover'))
      .flatMap(([, selector, body]) => {
        const properties = body.split(';').map((declaration) => declaration.split(':')[0].trim())
        return properties.filter(isSize).map((property) => `${selector.trim().split(/\s*,\s*/).pop()}: ${property}`)
      })
  }

  it('sees a size in a rule shared with the hover, and nothing in the other ones', () => {
    expect(resized('.a,\n.a:hover { padding: 0; border: 0; color: red; } .b { width: 1px; }')).toEqual([
      '.a:hover: padding',
      '.a:hover: border',
    ])
    expect(resized('.a:hover { border-color: red; } .a:not(:hover) { width: 1px; }')).toEqual([])
  })

  it('never changes nor repeats the size of an element', () => {
    const found = Object.entries(sheets).map(([name, text]) => [name, resized(text)] as const)
    expect(Object.fromEntries(found.filter(([, sizes]) => sizes.length))).toEqual({})
  })

  // the first copy takes the clicks of its whole row only while nothing positions it
  it('leaves the first copy of a row of the overlay on its whole row', () => {
    expect(rule('OverlayListRow', '.copy:hover:not(:disabled)')).not.toContain('position')
  })
})
