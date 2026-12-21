"""Builds the static mockup of the Favourites sub-tab of the Transfer tab (Backlog task TASK-126) on the style sheets
of mockup E.

Outputs, next to src/: t126.html (the list "Magic find" open, the card of a hovered item, the result of "Put in the
buffer") and t126-star.html (opened by the star of an item row: lists of that item, a rename in progress, a removal
that can be undone). Copies the item images it uses from the front end into img/.
"""
import os
import shutil
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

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


BIN = '<svg viewBox="0 0 16 16"><path d="M2.5 4h11M6 4V2.5h4V4M4 4l.8 9.5h6.4L12 4M6.8 6.5v4.5M9.2 6.5v4.5"/></svg>'
BUF = ('<svg viewBox="0 0 24 24"><path d="M4 13v6h16v-6"/><path d="M4 13h4.5l1.5 2.5h4l1.5-2.5H20"/><path d="M12 3v9"/>'
       '<path d="M8.5 8.5 12 12l3.5-3.5"/></svg>')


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


CARD = '''<div class="tooltip float" role="dialog" aria-label="Harlequin Crest">
  <div class="picture"><img src="{pic}" alt=""></div>
  <div class="tname q-unique">Harlequin Crest</div>
  <div class="base q-unique">Shako</div>
  <div class="meta">Unique · Helms · Elite · iLvl 73</div>
  <div class="line">Defense: 102</div>
  <div class="line">Durability: 8 of 12</div>
  <div class="line">Required Strength: 50</div>
  <div class="line">Required Level: 62</div>
  <div class="props">
    <div>+2 to All Skills</div>
    <div>+2 to all Attributes</div>
    <div>+142 to Life (Based on Character Level)</div>
    <div>+142 to Mana (Based on Character Level)</div>
    <div>Physical Damage Received Reduced by 10%</div>
    <div>74% Better Chance of Getting Magic Items</div>
    <div>Socketed (1)</div>
  </div>
  <div class="socketed">SOCKETED</div>
  <div class="line">Perfect Topaz</div>
  <div class="favbox"><div class="favbox-title">★ Favourite lists</div><span class="favchips"><span class="favchip">Magic find</span><span class="favchip">Trade</span></span></div>
</div>'''


def place(owner, where, in_buffer=False):
    buf = '<span class="inbuf">In the buffer</span>' if in_buffer else ''
    return f'<span class="place"><a title="Open the character sheet">{owner}</a> · {where}{buf}</span>'


def entry(image, name, q, places, cls='', dup=False, card='', in_buffer=False):
    """A found item of the open list: places is a list of (owner, where)."""
    times = (f'<span class="times">×{len(places)}</span><span class="dupnote">Duplicated identifier: the first copy '
             f'goes to the buffer</span>') if dup else ''
    mark = '<span class="dup" title="Duplicated identifier: another item has the same game identifier (duplicated item).">⧉</span>' if dup else ''
    lines = ''.join(place(o, w, in_buffer and n == 0) for n, (o, w) in enumerate(places))
    on = ' on' if in_buffer else ''
    title = 'Remove from the buffer' if in_buffer else 'Put in the buffer'
    return (f'<li class="entry {cls}"><span class="thumb"><img src="{img(image)}" alt="">{mark}</span>'
            f'<span class="what"><span class="ename q-{q}">{name}{times}</span>{lines}</span>'
            f'<span class="acts"><button class="small icon{on}" title="{title}">{BUF}</button>'
            f'<button class="ghost x" title="Remove from the list">✕</button></span></li>')


def missing(image, name, last_seen):
    seen = f'<span class="state-nf">Not found</span> — last seen: {last_seen}' if last_seen else '<span class="state-nf">Not found</span>'
    return (f'<li class="entry missing"><span class="thumb"><img src="{img(image)}" alt=""></span>'
            f'<span class="what"><span class="ename">{name}</span><span class="place">{seen}</span>'
            f'<span class="place why">Traded, destroyed, or hidden by ⚙ Settings. ⟳ rereads the saves.</span></span>'
            f'<span class="acts"><button class="small">Remove from the list</button></span></li>')


def result(image, name, q, where, state='add'):
    """A row of the search: state is 'add', 'already' or 'cannot'."""
    end = {'add': '<button class="small" title="Add to a favourite list">+ Add</button>',
           'already': '<span class="already">✓ Already in the list</span>',
           'cannot': '<span class="already">Cannot be a favourite</span>'}[state]
    off = ' class="off"' if state == 'cannot' else ''
    return (f'<li{off}><span class="thumb"><img src="{img(image)}" alt=""></span>'
            f'<span class="what"><span class="ename q-{q}">{name}</span><span class="place">{where}</span></span>{end}</li>')


def list_row(name, n, missing_n=0, on=False):
    nf = f'<span class="nf">{missing_n} not found</span>' if missing_n else ''
    return (f'<li class="{"on" if on else ""}"><span class="lname">{name}</span>'
            f'<span class="ltools"><button class="ghost tool" title="Rename">✎</button>'
            f'<button class="ghost tool" title="Delete the list">{BIN}</button></span>'
            f'<span class="lcount"><span>{n} items</span>{nf}</span></li>')


RENAMING = ('<li class="renaming"><input type="text" value="Trade and runes">'
            '<span class="keys">Enter renames, Escape cancels.</span>'
            '<span class="ltools"><button class="small" title="Rename">Rename</button>'
            '<button class="ghost x" title="Cancel">✕</button></span></li>')

HELP = 'A list follows its items wherever they move. Click an owner to open it on the item.'


def lists_window(star):
    rows = (list_row('Magic find', 4, 1, on=True) + RENAMING) if star else (
        list_row('For Ilda', 3) + list_row('Magic find', 5, 1, on=True) + list_row('Trade', 4))
    hint = ('<p class="hint-line">2 of 3 lists hold this item.</p>' if star else '')
    return f'''<section class="win lists-win">
      <h2 class="win-title">Favourite lists</h2>
      <div class="win-body">
        {hint}
        <ul class="lists">{rows}</ul>
      </div>
      <div class="win-foot">
        <form class="new-list">
          <label class="field"><span>New list</span><input type="text" placeholder="Name of the new list"></label>
          <button type="submit" class="small" disabled>Create</button>
        </form>
      </div>
    </section>'''


def open_window(star):
    card = '' if star else CARD.format(pic=img('bases/cap'))
    first = 'target' if star else 'hovered'
    gheed = '' if star else entry('charms/largecharm02', "Gheed's Fortune", 'unique', [('Eikar', 'Inventory')], in_buffer=True)
    rows = (entry('bases/cap', 'Harlequin Crest', 'unique', [('Eikar', 'Equipment — Head')], first, card=card,
                  in_buffer=not star)
            + (gheed if not star else entry('charms/largecharm02', "Gheed's Fortune", 'unique', [('Eikar', 'Inventory')]))
            + ('' if star else entry('bases/chaingloves', 'Chance Guards', 'unique', [('Ilda', 'Personal stash')], in_buffer=True))
            + entry('bases/lightplateboots', 'Goblin Toe', 'unique',
                    [('Lydia', 'Personal stash'), ('Lydia (Archive)', 'Personal stash')], dup=True, in_buffer=not star)
            + missing('bases/axe', 'The Meat Scraper', 'MuleItemVI · Inventory'))
    n = 4 if star else 5
    found = n - 1
    outcome = '' if star else '''<div class="result" role="status">
          <div class="txt">
            <div class="ok">Put in the buffer: Harlequin Crest, Gheed's Fortune, Chance Guards, Goblin Toe.</div>
            <div class="nf">Not found: The Meat Scraper.</div>
            <div class="info">First copy only (duplicated identifier): Goblin Toe.</div>
          </div>
          <button class="small">Open Move</button><button class="ghost x" title="Close">✕</button>
        </div>'''
    return f'''<section class="win open">
      <h2 class="win-title">Magic find</h2>
      <div class="win-body">
        <div class="summary"><strong>{n} items</strong><span>{found} found</span><span class="nf">1 not found</span>
          <span class="help">In the order they were added.</span></div>
        <ul class="entries">{rows}</ul>
      </div>
      {card}
      <div class="win-foot">
        {outcome}
        <div class="foot-row">
          <span class="grow">Puts the {found} items found in the buffer of the Move sub-tab. The list is unchanged.</span>
          <button class="primary">Put in the buffer</button>
        </div>
      </div>
    </section>'''


def add_window(star):
    if not star:
        inner = '''<label class="field"><span>Search</span><input type="text" placeholder="Search an item, a property…"></label>
        <p class="empty-add">Type a name or a property.</p>'''
    else:
        inner = f'''<label class="field"><span>Search</span><input type="text" value="harlequin"></label>
        <p class="count-line">4 results</p>
        <ul class="results">
          {result('bases/cap', 'Harlequin Crest', 'unique', 'Eikar · Equipment — Head', 'already')}
          {result('bases/cap', 'Harlequin Crest', 'unique', 'Shared stash SC · Tab 1')}
          {result('bases/cap', 'Harlequin Crest', 'unique', 'Shared stash SC · Tab 5')}
          {result('bases/cap', 'Harlequin Crest', 'unique', 'Valhara · Equipment — Head')}
        </ul>'''
    return f'''<section class="win add">
      <h2 class="win-title">Add items <span class="sub">to Magic find</span></h2>
      <div class="win-body">
        {inner}
      </div>
    </section>'''


def body(variant):
    star = variant == 'star'
    selection = '''<div class="selection">
      <span class="sel-count">Lists of <span class="q-unique">Harlequin Crest</span></span>
      <button class="small">Show every list</button>
    </div>''' if star else ''
    toast = ('<div class="toast">Chance Guards removed from Magic find<button class="small">Undo</button></div>'
             if star else '')
    return f'''<div class="app">
  {header()}
  <div class="strip">
    <nav class="subtabs" role="tablist"><button role="tab">Move</button><button role="tab" class="on">Favourites</button></nav>
    <p class="help">{HELP}</p>
    {selection}
  </div>
  <div class="content">
    {lists_window(star)}
    {open_window(star)}
    {add_window(star)}
  </div>
  {toast}
</div>
'''


LAYERS = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 't126.css', '../../common/screen.css']
TITLES = {'t126': 'a list open, the card of a hovered item', 't126-star': 'opened by the star of an item row'}
css = '\n'.join(open(f).read() for f in LAYERS)
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
for name, variant in (('t126', 'main'), ('t126-star', 'star')):
    html = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-126 mockup of the Favourites '
            f'sub-tab, {TITLES[name]}</title>\n<style>\n{css}\n</style></head>\n'
            f'<body class="dir-b dir-d dir-d2 dir-e t126">\n{body(variant)}</body></html>\n')
    open(f'../{name}.html', 'w').write(html)
    print('built', name)
