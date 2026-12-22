"""Builds the static mockup of the Transfer tab (Backlog task TASK-108) on the style sheets of mockup E.

Outputs, next to src/: t108.html (a refused drop, one item picked), t108-card.html (the card of a hovered favourite,
the toast of the last move), t108-marks-a.html and t108-marks-b.html (two ways to mark the item shown and the items
picked in a grid). Copies the item images it uses from the front end into img/.
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402
import cards  # noqa: E402

os.chdir(HERE)
ASSETS = os.path.join(HERE, '..', '..', '..', '..', 'frontend', 'src', 'assets')
used = set()


def img(ref):
    """ref is '<folder>/<name>' under frontend/src/assets; copied once into ../img."""
    folder, name = ref.split('/')
    if ref not in used:
        shutil.copyfile(f'{ASSETS}/{folder}/{name}.png', f'../img/{name}.png')
        used.add(ref)
    return f'img/{name}.png'


# ---------- content, taken from doc/functional/images/user-guide/transfer.png where it shows ----------
# an item of a grid: x, y, w, h, image, quality, marks ('picked', 'star', 'shown')
def it(x, y, w, h, image, q='normal', *marks):
    return dict(x=x, y=y, w=w, h=h, image=image, q=q, marks=marks)


EIKAR_INV = [
    it(0, 0, 1, 3, 'charms/largecharm02', 'unique', 'star'),   # Gheed's Fortune
    it(1, 0, 1, 3, 'charms/flamerift', 'unique'),               # Flame Rift
    it(2, 0, 1, 2, 'charms/mediumcharm01', 'magic'),
    it(3, 0, 1, 2, 'charms/mediumcharm03', 'magic'),
    it(4, 0, 1, 1, 'charms/smallcharm01', 'magic', 'buffer'),
    it(5, 0, 1, 1, 'charms/smallcharm01', 'magic', 'buffer'),
    it(6, 0, 1, 1, 'charms/smallcharm02', 'magic'),
    it(7, 0, 1, 1, 'charms/smallcharm03', 'magic'),
    it(4, 1, 1, 1, 'charms/smallcharm02', 'magic'),
    it(5, 1, 1, 1, 'charms/smallcharm03', 'magic'),
    it(6, 1, 1, 1, 'charms/smallcharm01', 'magic'),
    it(7, 1, 1, 1, 'charms/smallcharm02', 'magic'),
]
EIKAR_STASH = [
    it(0, 0, 2, 3, 'bases/fullplate', 'unique'),
    it(2, 0, 2, 3, 'bases/gothicshield', 'rare'),
    it(4, 0, 2, 2, 'bases/crown', 'set'),
    it(6, 0, 2, 2, 'bases/heavyboots', 'unique'),
    it(8, 0, 2, 4, 'bases/warstaff', 'rare'),
    it(4, 2, 2, 2, 'bases/chaingloves', 'set'),
    it(6, 2, 1, 1, 'charms/smallcharm01', 'magic', 'buffer'),
    it(7, 2, 1, 1, 'jewelry/ring2', 'rare'),
    it(0, 3, 2, 3, 'bases/ancientarmor', 'unique'),
    it(2, 3, 1, 1, 'jewelry/amu2', 'unique'),
    it(3, 3, 1, 1, 'jewelry/jewel03', 'magic'),
    it(2, 4, 2, 1, 'bases/sash', 'unique'),
    it(4, 4, 2, 3, 'bases/waraxe', 'unique'),
    it(6, 4, 2, 2, 'bases/demonhead', 'unique'),
    it(0, 6, 1, 3, 'bases/wand', 'magic'),
    it(1, 6, 2, 3, 'bases/grimoire', 'rare'),
]
# equipment of Eikar on the 8 x 7 doll of the application (dollSlots.ts); the torso slot is empty as in transfer.png
DOLL = [
    ('rhand', 0, 1, 2, 4, it(0, 0, 2, 4, 'bases/gnarledstaff', 'unique')),
    ('head', 3, 0, 2, 2, it(0, 0, 2, 2, 'bases/cap', 'unique', 'star')),            # Harlequin Crest
    ('neck', 5, 1, 1, 1, it(0, 0, 1, 1, 'jewelry/amu1', 'unique')),
    ('torso', 3, 2, 2, 3, None),
    ('lhand', 6, 1, 2, 4, it(0, 0, 2, 3, 'bases/grimoire', 'rare')),
    ('gloves', 0, 5, 2, 2, it(0, 0, 2, 2, 'bases/lightgauntlets', 'unique', 'picked')),  # Magefist, picked
    ('rring', 2, 5, 1, 1, it(0, 0, 1, 1, 'jewelry/ring1', 'unique')),
    ('belt', 3, 5, 2, 1, it(0, 0, 2, 1, 'bases/sash', 'unique', 'star')),           # Arachnid Mesh
    ('lring', 5, 5, 1, 1, it(0, 0, 1, 1, 'jewelry/ring3', 'unique')),
    ('boots', 6, 5, 2, 2, it(0, 0, 2, 2, 'bases/heavyboots', 'rare')),
]
MERC = [('rhand', 0, 0, 2, 4), ('head', 2, 0, 2, 2), ('torso', 2, 2, 2, 3), ('lhand', 4, 0, 2, 4)]

MULE_INV = [
    it(0, 0, 2, 3, 'bases/warscepter', 'set'),
    it(2, 0, 2, 2, 'bases/crown', 'set'),
    it(4, 0, 2, 3, 'bases/battleaxe', 'unique'),
    it(6, 0, 1, 3, 'bases/club', 'unique'),
    it(7, 0, 2, 3, 'bases/studdedleather', 'unique'),
    it(9, 0, 1, 3, 'charms/largecharm02', 'unique'),  # Gheed's Fortune already there
    it(2, 2, 2, 2, 'bases/leathergloves', 'set'),
    it(9, 3, 1, 1, 'jewelry/ring4', 'unique'),
]
MULE_STASH = [
    it(0, 0, 2, 3, 'bases/fullplate', 'set'),
    it(2, 0, 2, 3, 'bases/chainmail', 'set'),
    it(4, 0, 2, 3, 'bases/axe', 'unique'),
    it(6, 0, 2, 4, 'bases/greataxe', 'unique'),
    it(8, 0, 2, 2, 'bases/gauntlets', 'set'),
    it(8, 2, 2, 2, 'bases/plateboots', 'set', 'star'),   # Aldur's Advance
    it(0, 3, 2, 2, 'bases/heavygloves', 'unique'),
    it(2, 3, 2, 2, 'bases/fullhelm', 'unique'),
    it(4, 3, 2, 3, 'bases/breastplate', 'unique'),
    it(8, 4, 2, 2, 'bases/helm', 'set'),
    it(6, 4, 2, 2, 'bases/bonehelm', 'unique'),
    it(0, 5, 2, 2, 'bases/chainboots', 'unique'),
    it(2, 5, 2, 1, 'bases/belt', 'set'),
    it(2, 6, 2, 1, 'bases/heavybelt', 'unique'),
    it(6, 6, 1, 3, 'bases/scepter', 'unique'),
    it(7, 6, 1, 3, 'bases/wand', 'unique'),
    it(8, 6, 2, 3, 'bases/kiteshield', 'unique'),
    it(0, 7, 1, 3, 'bases/yewwand', 'unique'),
    it(2, 7, 1, 1, 'jewelry/ring2', 'unique'),
    it(4, 6, 2, 2, 'bases/hornedhelm', 'set'),
    it(4, 8, 1, 1, 'jewelry/ring5', 'unique'),
    it(5, 8, 1, 1, 'jewelry/amu3', 'unique'),
]

SIZES = [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (2, 3), (2, 4)]


def taken(items, cols, rows):
    cells = [[False] * cols for _ in range(rows)]
    for i in items:
        for y in range(i['y'], i['y'] + i['h']):
            for x in range(i['x'], i['x'] + i['w']):
                assert not cells[y][x], ('overlap', i)
                cells[y][x] = True
    return cells


def fits(items, cols, rows, w, h):
    """Spots of one size, each size counted on its own: first free place, row by row."""
    cells = [r[:] for r in taken(items, cols, rows)]
    spots = []
    for y in range(rows - h + 1):
        for x in range(cols - w + 1):
            if all(not cells[y + dy][x + dx] for dy in range(h) for dx in range(w)):
                spots.append((x, y))
                for dy in range(h):
                    for dx in range(w):
                        cells[y + dy][x + dx] = True
    return spots


def free(items, cols, rows):
    return sum(not c for r in taken(items, cols, rows) for c in r)


MARKS = {'star': '<span class="mk star" title="In: For Ilda">★</span>',
         'buffer': '<span class="mk buf" title="In the buffer"></span>'}


def tile(i, extra=''):
    cls = ' '.join(['item', 'q-' + i['q']] + [m for m in i['marks'] if m in ('picked', 'shown', 'blocker')])
    marks = ''.join(MARKS[m] for m in i['marks'] if m in MARKS)
    if 'picked' in i['marks'] and 'notick' not in i['marks']:
        marks += '<span class="mk tick">✓</span>'
    return (f'<div class="{cls}" style="--x:{i["x"]};--y:{i["y"]};--w:{i["w"]};--h:{i["h"]}">'
            f'<img src="{img(i["image"])}" alt="">{marks}{extra}</div>')


def grid(title, items, cols, rows, spots=(), size=(2, 2), extra='', note=''):
    out = [f'<div class="gridbox"><h3 class="grid-title">{title} <span class="count">({len(items)})</span>{note}</h3>',
           f'<div class="grid" style="--cols:{cols};--rows:{rows}">']
    out += [tile(i) for i in items]
    out += [f'<div class="spot" style="--x:{x};--y:{y};--w:{size[0]};--h:{size[1]}"></div>' for x, y in spots]
    out.append(f'</div>{extra}</div>')
    return '\n'.join(out)


def doll(title, slots, cols, rows, count):
    out = [f'<div class="gridbox"><h3 class="grid-title">{title} <span class="count">({count})</span></h3>',
           f'<div class="doll" style="--cols:{cols};--rows:{rows}">']
    for s in slots:
        key, x, y, w, h = s[:5]
        item = s[5] if len(s) > 5 else None
        inner = ''
        if item:
            cls = ' '.join(['item', 'q-' + item['q']] + [m for m in item['marks'] if m == 'picked'])
            marks = ''.join(MARKS[m] for m in item['marks'] if m in MARKS)
            if 'picked' in item['marks']:
                marks += '<span class="mk tick">✓</span>'
            inner = f'<div class="{cls}"><img src="{img(item["image"])}" alt="">{marks}</div>'
        out.append(f'<div class="slot" style="--x:{x};--y:{y};--w:{w};--h:{h}">{inner}</div>')
    out.append('</div></div>')
    return '\n'.join(out)


def free_space(inv, stash, hover=None):
    fi, fs = free(inv, 10, 4), free(stash, 10, 10)
    parts = []
    for w, h in SIZES:
        n = len(fits(inv, 10, 4, w, h)) + len(fits(stash, 10, 10, w, h))
        cls = 'fit hover' if (w, h) == hover else ('fit none' if n == 0 else 'fit')
        parts.append(f'<span class="{cls}"><span class="shape" style="--w:{w};--h:{h}"></span>{w}×{h} <strong>{n}</strong></span>')
    return (f'<div class="free-space"><div class="line"><strong>{fi + fs} free cells out of 140</strong>'
            f'<span class="parts"><span>Inventory {fi} / 40</span><span>Personal stash {fs} / 100</span></span></div>'
            f'<div class="line fits"><span class="lead">Room left for:</span>{"".join(parts)}</div></div>')


def entry(image, name, q, owner, place, x=True, cls=''):
    close = '<button class="ghost x" title="Remove from the buffer">✕</button>' if x else ''
    return (f'<li class="entry {cls}"><span class="thumb"><img src="{img(image)}" alt=""></span>'
            f'<span class="what"><span class="ename q-{q}">{name}</span><span class="eowner">{owner}</span>'
            f'<span class="eplace">{place}</span></span>{close}</li>')


def header():
    return '''<header class="top">
    <div class="brand"><img class="logo" src="img/favicon.svg" alt=""><h1>D2R Save Manager</h1></div>
    <nav class="tabs" role="tablist">
      <button role="tab">Characters</button><button role="tab">Items</button><button role="tab">Collection</button>
      <button role="tab" class="on">Transfer</button><button role="tab">Backups</button><button role="tab">Scans</button>
    </nav>
    <div class="spacer"></div>
    <div class="mode">
      <div class="mode-shown"><span>Reign of the Warlock</span><span>Softcore</span></div>
      <div class="mode-pick"><select><option>Reign of the Warlock</option></select><select><option>Softcore</option></select>
        <button class="small" disabled>Switch</button></div>
      <div class="stats"><span>9 active</span><span>1 archived</span><span>495 items</span></div>
    </div>
    <div class="icons"><button class="ghost" title="Rescan">⟳</button><button class="ghost" title="User guide">?</button>
      <button class="ghost" title="Settings">⚙</button><button class="ghost" title="About">ⓘ</button></div>
  </header>'''


def card_html(pic):
    # the floating card of the shared base: the same three blocks as in the other tabs
    return cards.column("Andariel's Visage", 'unique', pic, 'Demonhead', 'Unique · Helms · Elite · iLvl 99', 'Ilda', 'Mercenary — Head', '2 × 2',
                        [('Defense: 155', False), ('Durability: 19 of 20', False), ('Required Strength: 102', False), ('Required Level: 83', False)],
                        ['15% Chance to cast level 15 Poison Nova when struck', '+2 to All Skills', '+20% Increased Attack Speed',
                         '9% Life stolen per hit', '+132% Enhanced Defense', '+26 to Strength', '+10% to Maximum Poison Resist',
                         'Fire Resist -30%', 'Poison Resist +70%', 'Level 3 Venom (6/20 Charges)'],
                        lists=['For Ilda'])


def pick(active, mule):
    """The choice of the owner of one side, as in the application: an active character, a mule or a shared stash."""
    def sel(label, chosen, names):
        opts = ''.join(f'<option{" selected" if n == chosen else ""}>{n}</option>' for n in names)
        return (f'<select class="{"on" if chosen else ""}" aria-label="{label}">'
                f'<option{"" if chosen else " selected"}>{label}…</option>{opts}</select>')
    return ('<div class="pick">'
            + sel('Active character', active, ['Eikar', 'Ilda', 'Lydia', 'Valhara'])
            + sel('Mule', mule, ['Mule-OneHand', 'MuleItemIII', 'MuleItemV', 'MuleItemVI', 'TotoI'])
            + '<button class="small">Shared stash SC</button></div>')



# pages of the marks: place in the grid -> marks. Left owner: the marks alone. Right owner: the same marks with the tick.
MARKS_LEFT_INV = {(6, 0): ('picked',)}                                         # Small Charm
MARKS_LEFT_STASH = {(4, 0): ('shown',), (6, 0): ('picked',), (2, 3): ('picked',),   # Crown; Heavy Boots, Amulet
                    (4, 2): ('shown', 'picked')}                                    # Chain Gloves
MARKS_RIGHT_INV = {(2, 0): ('picked',)}                                        # Crown
MARKS_RIGHT_STASH = {(2, 3): ('shown',), (0, 3): ('picked',), (2, 7): ('picked',),  # Full Helm; Heavy Gloves, Ring
                     (4, 3): ('shown', 'picked')}                                   # Breast Plate


def marked(items, cases, tick):
    """The items of a grid with the marks of the cases, and nothing else marked."""
    assert all(any((i['x'], i['y']) == k for i in items) for k in cases)
    more = () if tick else ('notick',)
    return [dict(i, marks=cases[(i['x'], i['y'])] + more if (i['x'], i['y']) in cases else ()) for i in items]


def caption(lead, shown, picked, both):
    return (f'<p class="marks-caption"><b>{lead}</b> <span><i>Shown:</i> {shown}.</span> <span><i>Picked:</i> {picked}.</span> '
            f'<span><i>Shown and picked:</i> {both}.</span></p>')


def body(variant):
    card = variant == 'card'
    calm = variant in ('card', 'marks')   # no refused drop, no spots
    show_marks = variant == 'marks'
    refusal = '' if calm else (
        '<p class="drop-result"><b>Gheed\'s Fortune:</b> Only one charm of this kind per inventory: '
        'this character already has “Gheed\'s Fortune”.<button class="ghost x" title="Close">✕</button></p>')
    hover = None if calm else (2, 2)
    mule_inv_spots = [] if calm else fits(MULE_INV, 10, 4, 2, 2)
    mule_stash_spots = [] if calm else fits(MULE_STASH, 10, 10, 2, 2)
    mule_inv = [dict(i, marks=() if calm else i['marks']) for i in MULE_INV]
    note = '' if calm else '<span class="grid-note">refused here</span>'
    toast = ('<div class="toast">Arachnid Mesh moved to MuleItemV<button class="small">Undo</button></div>' if card else '')
    fav_card = card_html(img('bases/demonhead')) if card else ''
    eikar_doll = [s if not (card and s[0] == 'belt') else s[:5] + (None,) for s in DOLL]
    mule_stash = MULE_STASH + ([it(2, 9, 2, 1, 'bases/sash', 'unique', 'star')] if card else [])
    n_equipped = sum(1 for s in eikar_doll if s[5])
    eikar_inv, eikar_stash, n_picked = EIKAR_INV, EIKAR_STASH, '1 item selected'
    left_caption = ''
    right_help = '<p class="fits-help">How many more items of each size still fit. Hover a size to see where.</p>'
    if show_marks:
        # nothing else is marked on these pages: the doll loses its picked item
        eikar_doll = [s[:5] + (dict(s[5], marks=()),) if s[5] else s for s in eikar_doll]
        eikar_inv = marked(EIKAR_INV, MARKS_LEFT_INV, False)
        eikar_stash = marked(EIKAR_STASH, MARKS_LEFT_STASH, False)
        mule_inv = marked(MULE_INV, MARKS_RIGHT_INV, True)
        mule_stash = marked(MULE_STASH, MARKS_RIGHT_STASH, True)
        picked = sum('picked' in i['marks'] for g in (eikar_inv, eikar_stash, mule_inv, mule_stash) for i in g)
        n_picked = f'{picked} items selected'
        # one line each: a second line would make the left owner scroll at 1440 x 900
        left_caption = caption('Marks alone.', 'Crown', 'Boots, Amulet, Small Charm', 'Chain Gloves')
        right_help = caption('With a tick.', 'Full Helm', 'Gloves, Ring, Crown', 'Breast Plate')
    return f'''<div class="app">
  {header()}
  <div class="strip">
    <nav class="subtabs" role="tablist"><button role="tab" class="on">Move</button><button role="tab">Favourites</button></nav>
    <p class="help">Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”.</p>
    <div class="selection">
      <span class="sel-count">{n_picked}</span>
      <button class="small">Unselect all</button><button class="small">Move to…</button><button class="small">Add to a list…</button>
    </div>
  </div>
  <div class="content">
    <section class="win owner">
      {pick('Eikar', None)}
      <h2 class="win-title owner-title">
        <img class="portrait" style="--class:#ff4d4d" src="img/warlock.webp" alt="">
        <span class="oname" style="color:#ff4d4d">Eikar</span>
        <span class="osub">Warlock level 95</span>
      </h2>
      <div class="win-body">
        {free_space(EIKAR_INV, EIKAR_STASH)}
        {left_caption}
        <div class="cols">
          <div class="col">
            {doll('Equipment', eikar_doll, 8, 7, n_equipped)}
            {doll('Mercenary', MERC, 6, 5, 0)}
          </div>
          <div class="col">
            {grid('Inventory', eikar_inv, 10, 4)}
            {grid('Personal stash', eikar_stash, 10, 10)}
          </div>
        </div>
      </div>
    </section>

    <section class="win buffer{'' if card else ' drop-zone'}">
      <h2 class="win-title">Buffer (3)</h2>
      <p class="buffer-note">Items set aside. They stay in their save until you drag them onto a grid.</p>
      <div class="win-body">
        <ul class="entries">
          {entry('charms/smallcharm01', 'Amber Small Charm', 'magic', 'Eikar', 'Inventory')}
          {entry('charms/smallcharm01', 'Amber Small Charm', 'magic', 'Eikar', 'Inventory')}
          {entry('charms/smallcharm01', 'Amber Small Charm', 'magic', 'Eikar', 'Personal stash')}
        </ul>
        <p class="drop-hint">Drag an item here to put it in the buffer.</p>
        <button class="small wide">Empty the buffer</button>
      </div>
    </section>

    <section class="win owner">
      {pick(None, 'MuleItemV')}
      <h2 class="win-title owner-title">
        <img class="portrait" style="--class:#e0915c" src="img/barbarian.webp" alt="">
        <span class="oname" style="color:#e0915c">MuleItemV</span>
        <span class="osub">Barbarian level 1</span><span class="badge mule">Mule</span>
      </h2>
      <div class="win-body">
        {refusal}
        {free_space(MULE_INV, mule_stash, hover)}
        {right_help}
        <div class="cols">
          <div class="col">
            {grid('Inventory', mule_inv, 10, 4, mule_inv_spots, note=note)}
            {grid('Personal stash', mule_stash, 10, 10, mule_stash_spots)}
          </div>
        </div>
      </div>
    </section>
    <section class="win favs">
      <h2 class="win-title"><span><span class="fold">▾</span> Favourites</span><div class="fav-bar"><select><option>For Ilda</option></select><button class="small">Put in the buffer</button></div></h2>
      <div class="win-body">
        <ul class="entries">
          {entry('bases/demonhead', "Andariel's Visage", 'unique', 'Ilda', 'Mercenary', False, 'hovered' if card else '')}
          {entry('bases/sash', 'Arachnid Mesh', 'unique', 'MuleItemV' if card else 'Eikar', 'Personal stash' if card else 'Equipment — Belt', False)}
          {entry('bases/plateboots', "Aldur's Advance", 'set', 'MuleItemV', 'Personal stash', False)}
          {entry('jewelry/ring2', 'Raven Frost', 'unique', 'Eikar', 'Personal stash', False)}
          {entry('bases/gothicshield', 'Stormshield', 'unique', 'MuleItemV', 'Personal stash', False)}
          {entry('charms/largecharm02', "Gheed's Fortune", 'unique', 'Eikar', 'Inventory', False)}
        </ul>
        {fav_card}
      </div>
    </section>
  </div>
  {toast}
</div>
'''


LAYERS = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 't108.css']
TITLES = {'t108': 'a refused drop, one item picked', 't108-card': 'card of a hovered favourite, last move',
          't108-marks-a': 'marks of a grid, variant A: two different gold marks',
          't108-marks-b': 'marks of a grid, variant B: the same gold mark'}
css = '\n'.join(open(f).read() for f in LAYERS)
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
for name, variant, more in (('t108', 'main', ''), ('t108-card', 'card', ''),
                            ('t108-marks-a', 'marks', ' marks-a'), ('t108-marks-b', 'marks', ' marks-b')):
    html = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-108 mockup of the Transfer tab, '
            f'{TITLES[name]}</title>\n<style>\n{css}\n</style></head>\n'
            f'<body class="dir-b dir-d dir-d2 dir-e t108{more}">\n{body(variant)}<script>\n{cards.DRAG}</script>\n</body></html>\n')
    open(f'../{name}.html', 'w').write(html)
    print('built', name)
