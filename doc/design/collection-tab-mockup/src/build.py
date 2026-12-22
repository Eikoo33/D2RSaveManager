"""Builds the pages of the TASK-107 mockup (Collection tab) from the style layers of mockup E."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402
from cards import DRAG  # noqa: E402  the card of an entry can be moved

os.chdir(os.path.dirname(os.path.abspath(__file__)))

CHEV = '<svg class="c-chev{f}" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg>'
ICON_ALL = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v14H4zM4 10h16M9 5v14"/></svg>'
ICON_DATED = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="5" width="16" height="15"/><path d="M4 10h16M8 3v4M16 3v4"/></svg>'
ICON_TROPHY = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4h10v5a5 5 0 0 1-10 0zM7 6H4c0 3 1 5 3.5 5M17 6h3c0 3-1 5-3.5 5M12 14v4M8 20h8"/></svg>'


def header():
    return '''<div class="app">
  <header class="top">
    <div class="brand">
      <img class="logo" src="img/favicon.svg" alt="">
      <h1>D2R Save Manager</h1>
    </div>
    <nav class="tabs" role="tablist">
      <button role="tab">Characters</button>
      <button role="tab">Items</button>
      <button role="tab" class="on">Collection</button>
      <button role="tab">Transfer</button>
      <button role="tab">Backups</button>
      <button role="tab">Scans</button>
    </nav>
    <div class="spacer"></div>
    <div class="mode">
      <div class="mode-shown"><span>Reign of the Warlock</span><span>Softcore</span></div>
      <div class="mode-pick">
        <select><option>Reign of the Warlock</option></select>
        <select><option>Softcore</option></select>
        <button class="small" disabled>Switch</button>
      </div>
      <div class="stats"><span>9 active</span><span>1 archived</span><span>495 items</span></div>
    </div>
    <div class="icons">
      <button class="ghost" title="Rescan">⟳</button>
      <button class="ghost" title="User guide">?</button>
      <button class="ghost" title="Settings">⚙</button>
      <button class="ghost" title="About">ⓘ</button>
    </div>
  </header>
'''


def bar(pct, cls=''):
    done = ' complete' if pct == 100 else ''
    return f'<div class="c-bar{done} {cls}"><i style="width:{pct}%"></i></div>'


def sidebar(shown, found, pct, cats, on_cat):
    """shown: 'global' or 'dated'; cats: (label, found, total, percent text, percent)."""
    def choice(key, icon, text, small=''):
        on = ' class="on"' if key == shown else ''
        sm = f'<small>{small}</small>' if small else ''
        return f'<li{on}>{icon}<span>{text}{sm}</span></li>'

    rows = ''.join(
        f'<li class="{"complete " if p == 100 else ""}{"on" if label == on_cat else ""}">'
        f'<span class="c-cat">{label}</span><span class="c-n">{f} / {t}</span><span class="c-pct">{ptxt}</span>{bar(p)}</li>'
        for label, f, t, ptxt, p in cats)
    if shown == 'global':
        actions = ('<button class="small">Restore a backup…</button>'
                   '<button class="small danger" disabled>Delete the dated collection</button>')
        hint = 'To delete the dated collection, show it first.'
    else:
        actions = ('<button class="small" disabled>Restore a backup…</button>'
                   '<button class="small danger">Delete the dated collection</button>')
        hint = 'A backup is restored from the global collection.'
    return f'''    <aside class="sidebar win">
      <h2 class="win-title">Collections</h2>
      <div class="win-body">
        <div class="c-label">Collection shown</div>
        <ul class="c-choices">
          {choice('global', ICON_ALL, 'Global collection')}
          {choice('dated', ICON_DATED, 'Dated collection, since 12/21/2026, 02:13 PM')}
          {choice('trophy', ICON_TROPHY, 'Trophy: 09/01/2026, 08:00 PM to 11/28/2026, 11:12 PM (88 d 4 h)')}
        </ul>
        <div class="c-actions">{actions}</div>
        <p class="c-help">{hint}</p>
        <div class="c-sep"></div>
        <p class="c-found">{found} / 676 found ({pct}%)</p>
        {bar(pct)}
        <ul class="c-cats">{rows}</ul>
        <p class="c-help">Click a category to go to it on the wall.</p>
      </div>
    </aside>
'''


def tile(name, img, state='owned', shown=False, card='', tone='q-unique'):
    cls = f'c-tile {state}' + (' shown' if shown else '')
    pics = ''.join(f'<img src="img/{i}.png" alt="">' for i in ([img] if isinstance(img, str) else img))
    return (f'<div class="c-tilebox"><div class="{cls}"><span class="c-pic">{pics}</span>'
            f'<span class="c-name {tone}">{name}</span></div>{card}</div>')


def head(level, label, count, folded=False, complete=False):
    c = ' complete' if complete else ''
    return (f'<div class="c-h c-h{level}">{CHEV.format(f=" folded" if folded else "")}'
            f'<span>{label}</span><span class="c-num{c}">{count}</span></div>')


def tools(on, counts):
    names = ['All', 'Missing', 'Found', 'No longer owned']
    seg = ''.join(f'<button class="small{" on" if n == on else ""}">{n}<b>{c}</b></button>' for n, c in zip(names, counts))
    return f'''      <div class="c-toolbar">
        <div class="c-tools">
          <div class="c-field"><span>Show</span><div class="c-seg" role="group">{seg}</div></div>
          <label class="c-field"><span>Find by name</span><input type="text" placeholder="Name of an entry…"></label>
          <div class="c-fold"><button class="small">Expand all</button><button class="small">Collapse all</button></div>
        </div>
        <div class="c-legend" role="note" aria-label="Legend">
          <span class="c-legend-t">Legend</span>
          <span><i class="k-owned"></i>Found</span>
          <span><i class="k-gone"></i>Found, no longer owned: no copy left in the saves</span>
          <span><i class="k-missing"></i>Missing</span>
          <span><i class="k-new"></i>New find</span>
        </div>
      </div>
'''


CARD = '''<div class="c-card" role="dialog" aria-label="Harlequin Crest">
              <button class="ghost c-x" title="Close">✕</button>
              <div class="c-card-head"><img src="img/cap.png" alt=""><div class="c-title q-unique">Harlequin Crest</div></div>
              <dl class="c-facts">
                <dt>Found on</dt><dd>02/18/2026, 01:05 PM</dd>
                <dt>Origin</dt><dd>Chronicle</dd>
                <dt>Dropped by</dt><dd>Casket</dd>
              </dl>
              <div class="c-copies-title">4 copy(ies) in the saves</div>
              <ul class="c-copies">
                <li><a>Eikar</a> <span class="c-where">· Equipped — Head</span> <span class="c-class">(Warlock)</span></li>
                <li><a>Shared stash SC</a> <span class="c-where">· Tab 1</span></li>
                <li><a>Shared stash SC</a> <span class="c-where">· Tab 5</span></li>
                <li><a>Valhara</a> <span class="c-where">· Equipped — Head</span> <span class="c-class">(Amazon)</span></li>
              </ul>
              <p class="c-help">Click a line to open the sheet of its owner on the item.</p>
            </div>'''


def wall_global(card=CARD):
    normal = [('Biggin\'s Bonnet', 'warbonet', 'missing'), ('Tarnhelm', 'skullcap', 'notOwned'),
              ('Coif of Glory', 'coifofglory', 'notOwned'), ('Duskdeep', 'duskdeep', 'owned'),
              ('Wormskull', 'wormskull', 'owned'), ('Howltusk', 'greathelm', 'owned'),
              ('Undead Crown', 'crown', 'notOwned'), ('The Face of Horror', 'mask', 'notOwned')]
    exceptional = [('Peasant Crown', 'cap', 'notOwned'), ('Rockstopper', 'rockstopper', 'notOwned'),
                   ('Stealskull', 'helm', 'notOwned'), ('Darksight Helm', 'darksighthelm', 'notOwned'),
                   ('Valkyrie Wing', 'greathelm', 'notOwned'), ('Crown of Thieves', 'crownofthieves', 'notOwned'),
                   ('Blackhorn\'s Face', 'mask', 'owned'), ('Vampire Gaze', 'vampiregaze', 'owned'),
                   ('Hellwarden\'s Will', 'hellwarden', 'notOwned')]
    elite = [('Veil of Steel', 'greathelm', 'missing'), ('Steel Shade', 'steelshade', 'owned'),
             ('Nightwing\'s Veil', 'greathelm', 'notOwned'), ('Crown of Ages', 'crown', 'notOwned'),
             ('Andariel\'s Visage', 'mask', 'notOwned'), ('Giant Skull', 'giantskull', 'notOwned')]
    tiles = lambda entries: ''.join(tile(*e) for e in entries)  # noqa: E731
    return f'''    <main class="c-wall win">
      <h2 class="win-title">Global collection</h2>
{tools('All', ['676', '118', '558', '243'])}      <div class="win-body" id="wall">
        <div class="c-g0">{CHEV.format(f="")}<span>Uniques</span><span class="c-num">371 / 409 (90%)</span></div>
        <div class="c-sub">
          {head(1, 'Weapons', '199 / 212 (93%)', folded=True)}
          {head(1, 'Armor', '131 / 144 (90%)')}
          <div class="c-sub">
            {head(2, 'Helms', '22 / 24 (91%)')}
            <div class="c-sub">
              {head(3, 'Normal', '7 / 8 (87%)')}
              <div class="c-tiles">{tiles(normal)}</div>
              {head(3, 'Exceptional', '9 / 9 (100%)', complete=True)}
              <div class="c-tiles">{tiles(exceptional)}</div>
              {head(3, 'Elite', '6 / 7 (85%)')}
              <div class="c-tiles" id="elite">{tile('Harlequin Crest', 'cap', 'owned', shown=True, card=card)}{tiles(elite)}</div>
            </div>
            {head(2, 'Body armor', '33 / 37 (89%)')}
            <div class="c-sub">
              {head(3, 'Normal', '13 / 15 (86%)')}
            </div>
          </div>
        </div>
      </div>
    </main>
'''


def wall_dated():
    return f'''    <main class="c-wall win">
      <h2 class="win-title">Dated collection, since 12/21/2026, 02:13 PM</h2>
{tools('Found', ['676', '644', '32', '0'])}      <div class="win-body" id="wall">
        <div class="c-g0">{CHEV.format(f="")}<span>Uniques</span><span class="c-num">13 / 409 (3%)</span></div>
        <div class="c-sub">
          {head(1, 'Weapons', '2 / 212 (&lt; 1%)')}
          <div class="c-sub">
            {head(2, 'Maces', '1 / 26 (3%)')}
            <div class="c-sub">
              {head(3, 'Elite', '1 / 10 (10%)')}
              <div class="c-tiles">{tile('Demon Limb', 'spikedclub')}</div>
            </div>
            {head(2, 'Crossbows', '1 / 10 (10%)')}
            <div class="c-sub">
              {head(3, 'Exceptional', '1 / 4 (25%)')}
              <div class="c-tiles">{tile('Buriza-Do Kyanon', 'lightcrossbow')}</div>
            </div>
          </div>
          {head(1, 'Armor', '7 / 144 (4%)')}
          <div class="c-sub">
            {head(2, 'Helms', '2 / 24 (8%)')}
            <div class="c-sub">
              {head(3, 'Elite', '2 / 7 (28%)')}
              <div class="c-tiles">{tile('Harlequin Crest', 'cap')}{tile("Andariel's Visage", 'mask')}</div>
            </div>
            {head(2, 'Body armor', '1 / 37 (2%)')}
            <div class="c-sub">
              {head(3, 'Exceptional', '1 / 15 (6%)')}
              <div class="c-tiles">{tile('Shaftstop', 'chainmail')}</div>
            </div>
          </div>
        </div>
      </div>
    </main>
'''


def chart(points, total, first, last, caption):
    """points: (x 0..300, found), the oldest first; a step line as in CollectionProgressChart."""
    y = lambda f: round(100 - f * 100 / total, 1)  # noqa: E731
    lx, lf = points[-1]
    if len(points) > 1:
        d = f'M{points[0][0]} {y(points[0][1])}'
        for x, f in points[1:]:
            d += f' H{x} V{y(f)}'
        area = d + f' V100 H{points[0][0]} Z'
        curve = (f'<path d="{area}" fill="#8f7340" opacity=".35"/>'
                 f'<path d="{d}" fill="none" stroke="#c9a45c" stroke-width="1.5" vector-effect="non-scaling-stroke"/>')
    else:
        curve = ''
    dates = f'<span>{first}</span>' + (f'<span>{last}</span>' if last else '')
    return f'''        <figure class="c-chart">
          <div class="c-plot">
            <div class="c-y"><span>{total}</span><span>0</span></div>
            <svg viewBox="0 0 300 100" role="img">
              <line x1="0" y1="0" x2="300" y2="0" stroke="#4a3d2c" stroke-dasharray="3 3" vector-effect="non-scaling-stroke"/>
              <line x1="0" y1="100" x2="300" y2="100" stroke="#4a3d2c" stroke-dasharray="3 3" vector-effect="non-scaling-stroke"/>
              {curve}
              <circle cx="{lx}" cy="{y(lf)}" r="3.5" fill="#e3c98a"/>
            </svg>
            <div class="c-side"><span style="top:{y(lf)}%">{lf}</span></div>
          </div>
          <div class="c-x-labels">{dates}</div>
          <figcaption>{caption}</figcaption>
        </figure>
'''


def stats(chart_html, finds, top=''):
    rows = ''.join(
        f'<li><a class="c-fname {tone}">{name}</a><span class="c-fmeta"><time>{date}</time>'
        f'<span class="c-origin">{origin}</span>{f"<span class=c-src>{src}</span>" if src else ""}</span></li>'
        for name, tone, date, origin, src in finds)
    return f'''    <section class="c-stats win">
      <h2 class="win-title">Statistics</h2>
      <div class="win-body">
{top}        <h3 class="grid-title">Progress</h3>
{chart_html}
        <h3 class="grid-title">Last finds</h3>
        <ol class="c-finds">{rows}</ol>
        <p class="c-help" style="margin-top:8px">Click a find to show it on the wall.</p>
      </div>
    </section>
'''


GLOBAL_POINTS = [(0, 6), (4, 120), (8, 250), (13, 340), (18, 400), (26, 440), (36, 470), (50, 492), (70, 505),
                 (110, 512), (135, 520), (200, 524), (270, 531), (298, 540), (300, 558)]

PAGES = {
    'collection': sidebar('global', 558, 82, [('Uniques', 371, 409, '90%', 90), ('Set items', 128, 135, '94%', 94),
                                             ('Runes', 33, 33, '100%', 100), ('Runewords', 26, 99, '26%', 26)], 'Uniques')
    + wall_global()
    + stats(chart(GLOBAL_POINTS, 676, '02/12/2026', '12/21/2026', 'From 02/12/2026 to 12/21/2026: 558 / 676 found'),
            [('Sur Rune', 'q-rune', '12/21/2026, 02:13 PM', 'Scan', ''),
             ('Homunculus', 'q-unique', '11/18/2026, 11:35 PM', 'Chronicle', 'Duriel'),
             ('Mania', 'q-unique', '11/18/2026, 09:00 PM', 'Chronicle', ''),
             ('Eternity', 'q-unique', '11/18/2026, 05:48 PM', 'Chronicle', ''),
             ('Pride', 'q-unique', '11/18/2026, 02:52 PM', 'Chronicle', '')]),
    'collection-dated': sidebar('dated', 32, 4, [('Uniques', 13, 409, '3%', 3), ('Set items', 1, 135, '&lt; 1%', 1),
                                                ('Runes', 13, 33, '39%', 39), ('Runewords', 5, 99, '5%', 5)], 'Uniques')
    + wall_dated()
    + stats(chart([(150, 32)], 676, '12/21/2026', '', 'On 12/21/2026: 32 / 676 found'),
            [(n, 'q-rune', '12/21/2026, 02:13 PM', 'Scan', '') for n in ('El Rune', 'Eld Rune', 'Amn Rune', 'Sol Rune', 'Shael Rune')]),
}
GLOBAL_CATS = [('Uniques', 371, 409, '90%', 90), ('Set items', 128, 135, '94%', 94),
               ('Runes', 33, 33, '100%', 100), ('Runewords', 26, 99, '26%', 26)]
GLOBAL_FINDS = [('Sur Rune', 'q-rune', '12/21/2026, 02:13 PM', 'Scan', ''),
                ('Homunculus', 'q-unique', '11/18/2026, 11:35 PM', 'Chronicle', 'Duriel'),
                ('Mania', 'q-unique', '11/18/2026, 09:00 PM', 'Chronicle', ''),
                ('Eternity', 'q-unique', '11/18/2026, 05:48 PM', 'Chronicle', ''),
                ('Pride', 'q-unique', '11/18/2026, 02:52 PM', 'Chronicle', '')]
# proposal B of the detail: the card docked at the top of the Statistics window, no tile hidden
PAGES['collection-docked'] = (
    sidebar('global', 558, 82, GLOBAL_CATS, 'Uniques') + wall_global(card='')
    + stats(chart(GLOBAL_POINTS, 676, '02/12/2026', '12/21/2026', 'From 02/12/2026 to 12/21/2026: 558 / 676 found'),
            GLOBAL_FINDS, top=CARD.replace('class="c-card"', 'class="c-card docked"') + '\n'))
TITLES = {'collection-docked': 'Collection tab, the detail docked in the Statistics window',
          'collection': 'Collection tab, global collection, an entry shown',
          'collection-dated': 'Collection tab, dated collection shown'}
# close-up: the same page, moved so that the selected tile and its card fill a small window (taken at scale 2)
CLOSEUP = '<style>body{{overflow:hidden}} .app{{position:absolute;left:{x}px;top:{y}px;width:1440px;height:900px}}</style>'

css = '\n'.join(open(f).read() for f in ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 'collection.css', '../../common/screen.css'])
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
SCRIPT = '''<script>
// static mockup: only brings the entry shown into view on a narrow window
const e = document.getElementById('elite'), w = document.getElementById('wall');
if (e && w && e.offsetTop + 225 > w.clientHeight) w.scrollTop = e.offsetTop + 225 - w.clientHeight;
</script>'''


def page(name, body, extra=''):
    html = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-107 mockup: {TITLES[name]}</title>\n'
            f'<style>\n{css}\n</style>{extra}</head>\n<body class="dir-b dir-d dir-d2 dir-e tab-collection">\n'
            f'{header()}  <div class="content">\n{body}  </div>\n</div>\n{SCRIPT}\n<script>\n{DRAG}</script>\n</body></html>\n')
    return html


for name, body in PAGES.items():
    open(f'../{name}.html', 'w').write(page(name, body))
    print('built', name)
x, y = (sys.argv[1:3] + ['-262', '-380'])[:2]
open('../collection-closeup.html', 'w').write(page('collection', PAGES['collection'], CLOSEUP.format(x=x, y=y)))
print('built collection-closeup')
