import os, sys, random
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402
os.chdir(os.path.dirname(os.path.abspath(__file__)))

CSS = '\n'.join(open(f).read() for f in ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 'sheet.css', '../../common/screen.css'])
CSS = (CSS.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert CSS.count('url(fonts/') == 3
CSS = CSS.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
E = open('body-e.html').read()
TOP = E[:E.index('<section class="sheet win">')].replace('<div class="card on">', '<div class="card">')
END = '\n  </div>\n</div>\n'


def frame(name):
    i = TOP.index(f'>{name}</span>')
    j = TOP.rindex('<div class="card">', 0, i)
    return TOP[:j] + '<div class="card on">' + TOP[j + len('<div class="card">'):]


def stash_frame():
    t = TOP.replace('<li class="on">', '<li>')
    i = t.index('<span class="label">Shared stash</span>')
    j = t.rindex('<li class="sub">', 0, i)
    t = t[:j] + '<li class="sub on">' + t[j + len('<li class="sub">'):]
    a, b = t.index('<main class="list win">'), t.index('</main>') + len('</main>')
    lst = '''<main class="list win">
      <h2 class="win-title">Shared stash</h2>
      <div class="win-body">
        <div class="card stash on">
          <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="8" width="18" height="12"/><path d="M3 13h18M10 13v3h4v-3M6 8l2-4h8l2 4"/></svg>
          <span class="name" style="color:var(--gold-pale)">Shared stash SC</span>
          <span class="lvl">187 items</span>
        </div>
      </div>
    </main>'''
    return t[:a] + lst + t[b:]


TABS = ['Overview', 'Character', 'Mercenary', 'Skills', 'Quests and Waypoints', 'Items']
EIKAR = dict(name='Eikar', color='#ff4d4d', img='warlock', line='Warlock level 95', gold=('123,191', '2,500,000'), file='Eikar.d2s')
ILDA = dict(name='Ilda', color='#6fa8ff', img='sorceress', line='Sorceress level 91', gold=('72,822', '1,998,446'), file='Ilda.d2s')


ZANYA = dict(name='Zanya', color='#d9b04e', img='amazon', line='Amazon level 88', gold=('48,210', '912,004'), file='Zanya.d2s')
FOLDER = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7h6l2 2h10v10H3z"/></svg>'
# an archived character: the badge names its folder, the main button puts it back in play
ARCHIVED_BADGE = f'<span class="badge archived">{FOLDER}Archived in Retired</span>'
BACK = '<button class="primary back">Back to active characters</button>'
BACKUP_BADGE = f'<span class="badge archived">{FOLDER}Backup of Saturday, December 19, 2026</span><span class="badge archived">Read only</span>'
RESTORE = '<button class="primary back">Restore</button>'


def archived_frame(shown='Zanya'):
    # the folder "Retired" is open in the left menu, the list shows its characters
    t = TOP.replace('<li class="on">', '<li>').replace('<span>9 active</span><span>0 archived</span>', '<span>9 active</span><span>3 archived</span>')
    i = t.index('</ul>', t.index('<ul class="folders">'))
    t = t[:i] + f'''<li class="on">{FOLDER}<span class="label">Retired</span><span class="n">3</span></li>
          <li>{FOLDER}<span class="label">Season 12</span><span class="n">0</span></li>
        ''' + t[i:]
    a, b = t.index('<main class="list win">'), t.index('</main>') + len('</main>')

    def card(name, color, img, lvl, on=False):
        return f'''<div class="card{" on" if on else ""}"><img class="portrait" style="--class:{color}" src="img/{img}.webp" alt="">
          <span class="name" style="color:{color}">{name}</span><span class="lvl">lvl {lvl}</span><input type="checkbox" aria-label="Select"></div>'''
    lst = f'''<main class="list win">
      <h2 class="win-title">Retired</h2>
      <div class="win-body">
        <div class="filters">
          <input type="text" placeholder="Filter by name…">
          <select><option>All classes</option></select>
          <label class="field"><span>Free space</span><select><option>any</option></select></label>
          <label class="field"><span>Sort</span><select><option>Name</option></select></label>
        </div>
        <div class="bulk"><button class="small">☑ Select all</button><button class="small">☐ Unselect all</button></div>
        <h3 class="group">Played characters <span class="count">(2)</span></h3>
        {card('Baltazar', '#f3e7c4', 'paladin', 92)}
        {card('Zanya', '#d9b04e', 'amazon', 88, shown == 'Zanya')}
        <h3 class="group">Mules <span class="count">(1)</span></h3>
        {card('Mule-Helmets', '#9bd17a', 'necromancer', 1, shown == 'Mule-Helmets')}
      </div>
    </main>'''
    return t[:a] + lst + t[b:]


def sheet(c, tab, body, foot='', badges='', back=''):
    tabs = ''.join(f'<button role="tab"{" class=on" if t == tab else ""}>{t}</button>' for t in TABS)
    return f'''<section class="sheet win">
      <div class="win-body">
        <button class="ghost close" title="Close">✕</button>
        <div class="head">
          <img class="portrait big" style="--class:{c['color']}" src="img/{c['img']}.webp" alt="">
          <div class="id">
            <div class="cname" style="color:{c['color']}">{c['name']}</div>
            <div class="subline"><span>{c['line']}</span><span>Reign of the Warlock</span></div>
            <div class="badges">
              {badges}<span class="gold-line"><img src="img/gold.png" alt="Gold">Character: <b>{c['gold'][0]}</b></span>
              <span class="gold-line"><img src="img/gold.png" alt="Gold">Personal stash: <b>{c['gold'][1]}</b></span>
            </div>
          </div>
          {back}
        </div>
        <div class="file" title="Files: {c['file']}">modified 12/19/2026, 08:06 PM</div>
        <nav class="subtabs" role="tablist">{tabs}</nav>
{body}
      </div>{foot}
    </section>'''


def it(img, x, y, w, h, q='normal', cls='', star=False):
    s = '<span class="star">★</span>' if star else ''
    return f'<div class="item q-{q} {cls}" style="--x:{x};--y:{y};--w:{w};--h:{h}"><img src="img/{img}.png" alt="">{s}</div>'


def grid(title, n, cols, rows, items, extra=''):
    return f'''<div class="gridbox"><h3 class="grid-title">{title} <span class="count">({n})</span></h3>
<div class="grid" style="--cols:{cols};--rows:{rows}">{''.join(items)}</div>{extra}</div>'''


SLOTS = dict(rhand=(0, 1, 2, 4), head=(3, 0, 2, 2), neck=(5, 1, 1, 1), torso=(3, 2, 2, 3), lhand=(6, 1, 2, 4), gloves=(0, 5, 2, 2),
             rring=(2, 5, 1, 1), belt=(3, 5, 2, 1), lring=(5, 5, 1, 1), boots=(6, 5, 2, 2))
MSLOTS = dict(rhand=(0, 0, 2, 4), head=(2, 0, 2, 2), torso=(2, 2, 2, 3), lhand=(4, 0, 2, 4))


def doll(slots, cols, rows, worn):
    out = []
    for k, (x, y, w, h) in slots.items():
        t = ''
        if k in worn:
            img, tw, th, q, cls, star = worn[k]
            s = '<span class="star">★</span>' if star else ''
            t = f'<div class="tile q-{q} {cls}" style="--tw:{tw};--th:{th}"><img src="img/{img}.png" alt="">{s}</div>'
        out.append(f'<div class="slot" style="--x:{x};--y:{y};--w:{w};--h:{h}">{t}</div>')
    return f'<div class="doll" style="--cols:{cols};--rows:{rows}">{"".join(out)}</div>'


EIKAR_WORN = dict(rhand=('warstaff', 1, 4, 'unique', 'unusable', False), head=('cap', 2, 2, 'unique', '', True), neck=('amu1', 1, 1, 'unique', '', False),
                  lhand=('tome', 2, 2, 'normal', '', False), gloves=('chaingloves', 2, 2, 'rare', '', False), rring=('ring1', 1, 1, 'rare', '', False),
                  belt=('sash', 2, 1, 'unique', '', True), lring=('ring2', 1, 1, 'rare', '', False), boots=('heavyboots', 2, 2, 'rare', 'unusable', False))
WSET = '<div class="c-field"><span>Weapon set</span><div class="c-seg" role="group"><button class="small on">I</button><button class="small">II</button></div></div>'


def equipment(worn, sel=None, card=''):
    w = dict(worn)
    if sel:
        a = list(w[sel]); a[4] += ' selected'; w[sel] = tuple(a)
    return f'<div class="gridbox"><h3 class="grid-title">Equipment <span class="count">(9)</span></h3>{doll(SLOTS, 8, 7, w)}{card}</div>'


# ---------------------------------------------------------------- Overview
def overview(archived=False, backup=False):
    m = ''
    inv = [it('tome-blue', 0, 0, 1, 2), it('tome-red', 1, 0, 1, 2), it('horadric_cube', 0, 2, 2, 2),
           it('smallcharm01', 2, 0, 1, 1, 'magic', m), it('smallcharm02', 3, 0, 1, 1, 'magic', m), it('smallcharm01', 4, 0, 1, 1, 'magic', m),
           it('smallcharm03', 5, 0, 1, 1, 'magic', m), it('smallcharm02', 6, 0, 1, 1, 'magic', m),
           it('flamerift', 3, 1, 1, 3, 'unique', m), it('coldrupture', 4, 1, 1, 3, 'unique', m, True), it('hellfiretorch', 5, 1, 1, 2, 'unique', m),
           it('smallcharm01', 6, 1, 1, 1, 'magic', m), it('smallcharm03', 6, 2, 1, 1, 'magic', m), it('smallcharm02', 6, 3, 1, 1, 'magic', m)]
    st = [it('jewel01', 4, 0, 1, 1, 'rare'), it('oldbook', 8, 0, 2, 2, 'normal'), it('amu2', 5, 3, 1, 1, 'unique'),
          it('smallcharm01', 7, 3, 1, 1, 'magic', m), it('smallcharm02', 7, 4, 1, 1, 'magic', m), it('smallcharm03', 7, 5, 1, 1, 'magic', m),
          it('jewel02', 7, 6, 1, 1, 'magic'), it('tome', 8, 8, 2, 2, 'normal')]
    merc = f'<div class="gridbox"><h3 class="grid-title">Mercenary <span class="count">(0)</span></h3>{doll(MSLOTS, 6, 5, {})}</div>'
    body = f'''<div class="bar">
  <label class="field"><span>Filter items…</span><input type="text" placeholder="Name, base or property"></label>
  {WSET}
</div>
<p class="help keyline"><span class="legend-t">Legend</span><span><span class="sw first"></span>Requirements not met</span><span><span class="fav-k">★</span> Favourite</span><span class="tail">Click an item to see its properties.</span></p>
<div class="cols">
  <div class="col">{equipment(EIKAR_WORN)}{merc}</div>
  <div class="col">{grid('Inventory', 12, 10, 4, inv)}{grid('Horadric Cube', 0, 3, 4, [])}</div>
  <div class="col">{grid('Personal stash', 8, 10, 10, st)}</div>
</div>'''
    if backup:  # the sheet alone, as a dated backup holds it: read only, with the button that restores it
        return '<div class="backup-sheet">' + sheet(EIKAR, 'Overview', body, badges=BACKUP_BADGE, back=RESTORE) + '</div>'
    if archived:
        return archived_frame() + sheet(ZANYA, 'Overview', body, badges=ARCHIVED_BADGE, back=BACK) + END
    return frame('Eikar') + sheet(EIKAR, 'Overview', body) + END


# ---------------------------------------------------------------- Character
def stats_main(rows, open_key=None, src=''):
    out = ['<table class="st"><thead><tr><th></th><th>Base</th><th>With items</th></tr></thead><tbody>']
    for label, base, eq in rows:
        if base is None:
            out.append(f'<tr><th>{label}</th><td colspan="2"{" class=points" if eq != "0" else ""}>{eq}</td></tr>')
            continue
        up = ' raised' if base != eq else ''
        o = label == open_key
        out.append(f'<tr{" class=open" if o else ""}><th>{label}</th><td class="base">{base}</td><td class="detailed{up}">{eq}{src if o else ""}</td></tr>')
    return ''.join(out) + '</tbody></table>'


def res_table(rows):
    out = ['<table class="res"><thead><tr><th></th><th>Normal</th><th>Nightmare</th><th>Hell</th></tr></thead><tbody>']
    for label, cells in rows:
        tds = ''.join(f'<td><span class="detailed {c}">{v}</span> <span class="base">({b})</span></td>' for v, b, c in cells)
        out.append(f'<tr><th>{label}<span class="max">max 75%</span></th>{tds}</tr>')
    return ''.join(out) + '</tbody></table>'


def character():
    src = '''<div class="sources"><table>
<tr><th>Base</th><td>1,662</td></tr>
<tr><th><span class="lnk">Harlequin Crest</span></th><td>+148</td></tr>
<tr><th><span class="lnk">Mara's Kaleidoscope</span></th><td>+15</td></tr>
<tr><th><span class="lnk">Measured Wrath</span></th><td>+54</td></tr>
<tr class="charm"><th><span class="lnk">Ruby Small Charm of Vita</span></th><td>+18</td></tr>
<tr class="total"><th>Total</th><td>1,897</td></tr></table></div>'''
    main = stats_main([('Strength', '47', '54'), ('Dexterity', '20', '27'), ('Vitality', '478', '503'), ('Energy', '20', '27'),
                       ('Stat points remaining', None, '0'), ('Skill points remaining', None, '0'),
                       ('Stamina', '633', '658'), ('Life', '1,662', '1,897'), ('Mana', '161', '325')], 'Life', src)
    r, c = 'raised', 'capped'
    res = res_table([('Fire resistance', [('62', '10', r), ('32', '-20', r), ('-18', '-70', r)]),
                     ('Cold resistance', [('75', '10', c), ('75', '-20', c), ('46', '-70', r)]),
                     ('Lightning resistance', [('75', '10', c), ('75', '-20', c), ('32', '-70', r)]),
                     ('Poison resistance', [('75', '10', c), ('60', '-20', r), ('10', '-70', r)])])
    other = '<table class="st"><thead><tr><th></th><th>With items</th></tr></thead><tbody>' + ''.join(
        f'<tr><th>{l}</th><td class="detailed raised">{v}</td></tr>' for l, v in
        [('Faster cast rate', '85%'), ('Magic find', '111%'), ('Gold find', '156%'), ('Damage reduced (%)', '10%')]) + '</tbody></table>'
    body = f'''<div class="bar" style="justify-content:space-between">
  <div class="xp" style="margin:0;flex:1"><div>Level 95</div><div class="track"><i style="width:1%"></i></div><div class="t">Experience: 2,494,362,172 (0%)</div></div>
  {WSET}
</div>
<p class="help">Click an underlined value to see where it comes from. Blue: raised by items. Gold: at its maximum.</p>
<div class="cols">
  <div class="col">{equipment(EIKAR_WORN)}</div>
  <div class="col" style="width:278px"><div class="box"><h4 class="box-title">Statistics</h4>{main}</div></div>
  <div class="col" style="width:326px"><div class="box"><h4 class="box-title">Resistances <span class="count">with items (base)</span></h4>{res}</div>
    <div class="box"><h4 class="box-title">Other</h4>{other}</div></div>
</div>'''
    return frame('Eikar') + sheet(EIKAR, 'Character', body) + END


# ---------------------------------------------------------------- Mercenary (content invented: no screenshot of this tab)
def mercenary():
    worn = dict(rhand=('pike', 2, 4, 'unique', '', False), head=('greathelm', 2, 2, 'unique', '', False), torso=('fullplate', 2, 3, 'unique', '', False))
    main = stats_main([('Strength', '201', '216'), ('Dexterity', '160', '160'), ('Life', '2,214', '2,410')])
    combat = '''<table class="st" style="margin-top:6px;border-top:1px solid #221e19"><tbody>
<tr><th>Defense</th><td class="base">1,494</td><td class="detailed raised">3,870</td></tr>
<tr><th>Damage</th><td colspan="2" class="detailed" style="color:#7fb8ff">1,210–3,048</td></tr></tbody></table>'''
    r, c = 'raised', 'capped'
    res = res_table([('Fire resistance', [('75', '188', c), ('75', '148', c), ('75', '88', c)]),
                     ('Cold resistance', [('75', '188', c), ('75', '148', c), ('75', '88', c)]),
                     ('Lightning resistance', [('75', '188', c), ('75', '148', c), ('75', '88', c)]),
                     ('Poison resistance', [('75', '188', c), ('75', '148', c), ('75', '88', c)])])
    other = '<table class="st"><thead><tr><th></th><th>With items</th></tr></thead><tbody>' + ''.join(
        f'<tr><th>{l}</th><td class="detailed raised">{v}</td></tr>' for l, v in
        [('Increased attack speed', '40%'), ('Faster hit recovery', '20%'), ('Damage reduced (%)', '24%')]) + '</tbody></table>'
    card = '''<div class="box" style="height:100%">
  <div><span class="merc-name">Zanarhi</span></div>
  <div class="muted">Desert Mercenary · Act 2 · Hell</div>
  <div class="merc-hire"><img class="sk" src="img/skills/holyfreeze.png" alt=""><span>Holy Freeze</span><span class="detailed raised">lvl 20</span></div>
  <div class="xp" style="margin:0"><div>Level 94</div><div class="track"><i style="width:50%"></i></div><div class="t">Experience: 1,250,000 (50%)</div></div>
</div>'''
    auras = '''<div class="box"><h4 class="box-title">Auras</h4>
  <div class="aura"><img class="sk" src="img/skills/meditation.png" alt=""><span>Meditation</span><span class="raised">lvl 17</span><span class="from">Insight</span></div>
  <div class="aura"><img class="sk" src="img/skills/defiance.png" alt=""><span>Defiance</span><span class="raised">lvl 12</span><span class="from">Templar's Might</span></div>
</div>'''
    eq = f'<div class="gridbox"><h3 class="grid-title">Equipment <span class="count">(3)</span></h3>{doll(MSLOTS, 6, 5, worn)}</div>'
    body = f'''<div class="cols" style="margin-bottom:12px;align-items:stretch">
  <div style="flex:1;min-width:300px">{card}</div>
  <div style="width:300px">{auras}</div>
</div>
<p class="help">Click an underlined value to see where it comes from.</p>
<div class="cols">
  <div class="col">{eq}</div>
  <div class="col" style="width:270px"><div class="box"><h4 class="box-title">Statistics</h4>{main}{combat}</div></div>
  <div class="col" style="width:326px"><div class="box"><h4 class="box-title">Resistances <span class="count">with items (base)</span></h4>{res}</div></div>
  <div class="col" style="width:270px"><div class="box"><h4 class="box-title">Other</h4>{other}</div></div>
</div>'''
    return frame('Ilda') + sheet(ILDA, 'Mercenary', body) + END


# ---------------------------------------------------------------- Skills
FIRE = [('firebolt', 'Fire Bolt', 1, 2, 0, 0, []), ('warmth', 'Warmth', 1, 3, 1, 10, []), ('inferno', 'Inferno', 2, 1, 0, 0, []),
        ('blaze', 'Blaze', 3, 1, 0, 0, ['inferno']), ('fireball', 'Fire Ball', 3, 2, 0, 0, ['firebolt']), ('firewall', 'Fire Wall', 4, 1, 0, 0, ['blaze']),
        ('enchant', 'Enchant', 4, 3, 0, 0, ['warmth', 'fireball']), ('meteor', 'Meteor', 5, 2, 0, 0, ['fireball', 'firewall']),
        ('firemastery', 'Fire Mastery', 6, 2, 0, 11, []), ('hydra', 'Hydra', 6, 3, 0, 0, ['enchant'])]
LIGHT = [('chargedbolt', 'Charged Bolt', 1, 2, 20, 28, []), ('staticfield', 'Static Field', 2, 1, 1, 9, []), ('telekinesis', 'Telekinesis', 2, 3, 1, 9, []),
         ('nova', 'Nova', 3, 1, 16, 24, ['staticfield']), ('lightning', 'Lightning', 3, 2, 20, 28, ['chargedbolt']),
         ('chainlightning', 'Chain Lightning', 4, 2, 20, 28, ['lightning']), ('teleport', 'Teleport', 4, 3, 1, 9, ['telekinesis']),
         ('thunderstorm', 'Thunder Storm', 5, 1, 1, 9, ['nova', 'chainlightning']), ('energyshield', 'Energy Shield', 5, 3, 0, 0, ['chainlightning', 'teleport']),
         ('lightningmastery', 'Lightning Mastery', 6, 2, 20, 29, [])]
COLD = [('icebolt', 'Ice Bolt', 1, 2, 0, 0, []), ('frozenarmor', 'Frozen Armor', 1, 3, 1, 9, []), ('frostnova', 'Frost Nova', 2, 1, 0, 0, ['icebolt']),
        ('iceblast', 'Ice Blast', 2, 2, 0, 0, ['icebolt']), ('shiverarmor', 'Shiver Armor', 3, 3, 0, 0, ['frozenarmor', 'iceblast']),
        ('glacialspike', 'Glacial Spike', 4, 2, 0, 0, ['iceblast']), ('blizzard', 'Blizzard', 5, 1, 0, 0, ['frostnova', 'glacialspike']),
        ('chillingarmor', 'Chilling Armor', 5, 3, 0, 0, ['shiverarmor']), ('frozenorb', 'Frozen Orb', 6, 1, 0, 0, ['blizzard']),
        ('coldmastery', 'Cold Mastery', 6, 2, 0, 0, [])]


def tree(title, skills, sel=None):
    pos = {k: (c, r) for k, _, r, c, _, _, _ in skills}
    cx = lambda c: (c - 0.5) * 62
    cy = lambda r: (r - 1) * 78 + 22
    lines, cells = [], []
    for k, name, r, c, base, lvl, req in skills:
        for p in req:
            pc, pr = pos[p]
            x1, y1, x2, y2 = cx(pc), cy(pr), cx(c), cy(r)
            ratio = 21 / max(abs(x1 - x2), abs(y1 - y2))
            lines.append(f'<line class="{"" if base else "off"}" x1="{x1}" y1="{y1}" x2="{x2 + (x1 - x2) * ratio:.1f}" y2="{y2 + (y1 - y2) * ratio:.1f}"/>')
        cls = 'off' if not lvl else ('items' if not base else '')
        if k == sel:
            cls += ' selected'
        lv = f'<span class="lv{" raised" if lvl > base else ""}">{lvl}</span>' if lvl else ''
        cells.append(f'<div class="skill {cls}" style="--r:{r};--c:{c}"><img src="img/skills/{k}.png" alt="">{lv}<span class="nm">{name}</span></div>')
    return f'<section class="tree"><h4>{title}</h4><div class="tgrid"><svg width="186" height="468">{"".join(lines)}</svg>{"".join(cells)}</div></section>'


def skills():
    side = '''<aside class="side one"><div class="box">
  <button class="small">← Summary</button>
  <div class="who"><img src="img/skills/nova.png" alt=""><span><b>Nova</b><span class="muted">Lightning Spells</span></span></div>
  <table class="kv">
    <tr><th>Type</th><td style="color:#ffe14d">Lightning</td></tr>
    <tr><th>Required level</th><td>12</td></tr>
    <tr><th>Prerequisites</th><td>Static Field</td></tr>
    <tr><th>Points invested</th><td>16</td></tr>
    <tr class="on"><th>Level, weapon set I</th><td>24</td></tr>
    <tr><th>Level, weapon set II</th><td>18</td></tr>
  </table>
  <div class="sub-title">Level composition, weapon set I</div>
  <div class="sources static"><table>
    <tr><th>Base</th><td>16</td></tr>
    <tr><th><span class="lnk">Tal Rasha's Adjudication</span></th><td>+2</td></tr>
    <tr class="q-set"><th><span class="lnk">Tal Rasha's Lidless Eye (set bonus)</span></th><td>+1</td></tr>
    <tr><th><span class="lnk">Spirit</span></th><td>+2</td></tr>
    <tr class="q-gold"><th>Tal Rasha's Wrappings (5 pieces)</th><td>+3</td></tr>
    <tr class="total"><th>Total</th><td>24</td></tr></table></div>
</div></aside>'''
    body = f'''<div class="bar">{WSET}
  <p class="help" style="margin:0 0 6px">Click a skill to see the detail of its level. Blue: raised by items. Dashed: from items only.</p></div>
<div class="pane">
  <div class="pane-main"><div class="trees">{tree('Fire Spells', FIRE)}{tree('Lightning Spells', LIGHT, 'nova')}{tree('Cold Spells', COLD)}</div></div>
  {side}
</div>'''
    return frame('Ilda') + sheet(ILDA, 'Skills', body) + END


# ---------------------------------------------------------------- Quests and Waypoints
QUESTS = [('Act I', ['Den of Evil', "Sisters' Burial Grounds", 'Tools of the Trade', 'The Search for Cain', 'The Forgotten Tower', 'Sisters to the Slaughter']),
          ('Act II', ["Radament's Lair", 'The Horadric Staff', 'Tainted Sun', 'Arcane Sanctuary', 'The Summoner', 'The Seven Tombs']),
          ('Act III', ["Lam Esen's Tome", "Khalim's Will", 'Blade of the Old Religion', 'The Golden Bird', 'The Blackened Temple', 'The Guardian']),
          ('Act IV', ['The Fallen Angel', "Terror's End", "Hell's Forge"]),
          ('Act V', ['Siege on Harrogath', 'Rescue on Mount Arreat', 'Prison of Ice', 'Betrayal of Harrogath', 'Rite of Passage', 'Eve of Destruction'])]
WAYPOINTS = [('Act I', ['Rogue Encampment', 'Cold Plains', 'Stony Field', 'Dark Wood', 'Black Marsh', 'Outer Cloister', 'Jail Level 1', 'Inner Cloister', 'Catacombs Level 2']),
             ('Act II', ['Lut Gholein', 'Sewers Level 2', 'Dry Hills', 'Halls of the Dead Level 2', 'Far Oasis', 'Lost City', 'Palace Cellar Level 1', 'Arcane Sanctuary', 'Canyon of the Magi']),
             ('Act III', ['Kurast Docks', 'Spider Forest', 'Great Marsh', 'Flayer Jungle', 'Lower Kurast', 'Kurast Bazaar', 'Upper Kurast', 'Travincal', 'Durance of Hate Level 2']),
             ('Act IV', ['The Pandemonium Fortress', 'City of the Damned', 'River of Flame']),
             ('Act V', ['Harrogath', 'Frigid Highlands', 'Arreat Plateau', 'Crystalline Passage', 'Glacial Trail', 'Halls of Pain', 'Frozen Tundra', "The Ancients' Way", 'Worldstone Keep Level 2'])]
D = '<span class="done">✔</span>'
SPECIAL = {"Sisters' Burial Grounds": [D, '<span class="started">◐</span>', D],
           'Tools of the Trade': [D + '<span class="rw">★</span>', D + '<span class="rw">★</span>', D]}
MISSING = {('Great Marsh', 2), ('Flayer Jungle', 2), ('Halls of the Dead Level 2', 1), ('Frozen Tundra', 2), ('Glacial Trail', 2)}


def quests(view):
    acts = []
    if view == 'q':
        for a, (act, names) in enumerate(QUESTS, 1):
            rows = ''.join(f'<tr{" class=sel" if False else ""}><th><img src="img/quests/a{a}q{i}.png" alt="">{n}</th>'
                           + ''.join(f'<td>{m}</td>' for m in SPECIAL.get(n, [D, D, D])) + '</tr>' for i, n in enumerate(names, 1))
            acts.append(f'<div class="act"><table class="q"><thead><tr><th>{act}</th><th>Normal</th><th>Nightmare</th><th>Hell</th></tr></thead><tbody>{rows}</tbody></table></div>')
    else:
        for act, names in WAYPOINTS:
            rows = ''.join(f'<tr><th>{n}</th>' + ''.join(
                f'<td>{"<span class=todo>○</span>" if (n, d) in MISSING else D}</td>' for d in range(3)) + '</tr>' for n in names)
            acts.append(f'<div class="act wp"><table class="q"><thead><tr><th>{act}</th><th>Normal</th><th>Nightmare</th><th>Hell</th></tr></thead><tbody>{rows}</tbody></table></div>')
    side = '''<aside class="side">
<div class="box"><h4 class="box-title">Rewards to collect</h4>
  <div class="diff">Normal</div><div class="sumline"><span class="rw" style="margin:0">★</span><span>Tools of the Trade</span><small>Charsi’s imbue available</small></div>
  <div class="diff">Nightmare</div><div class="sumline"><span class="rw" style="margin:0">★</span><span>Tools of the Trade</span><small>Charsi’s imbue available</small></div>
</div>
<div class="box"><h4 class="box-title">Unfinished quests</h4>
  <div class="diff">Nightmare</div><div class="sumline"><span>◐</span><span>Sisters' Burial Grounds</span></div>
</div>
<div class="box"><h4 class="box-title">Waypoints</h4>
  <table class="kv"><tr><th>Normal</th><td>39 / 39</td></tr><tr><th>Nightmare</th><td>38 / 39</td></tr><tr><th>Hell</th><td>35 / 39</td></tr></table>
</div>
<div class="box"><h4 class="box-title">Legend</h4><div class="legend">
  <span><span class="done">✔</span> Completed (waypoint: activated)</span><span>◐ Started</span><span>○ Not started (waypoint: not activated)</span><span><span class="rw" style="margin:0">★</span> Reward to collect</span></div>
</div></aside>'''
    body = f'''<div class="bar"><div class="c-field"><span>Show</span><div class="c-seg" role="group"><button class="small{" on" if view == "q" else ""}">Quests<b>80 / 81</b></button><button class="small{" on" if view == "w" else ""}">Waypoints<b>112 / 117</b></button></div></div>
  <p class="help" style="margin:0 0 6px">{"Click a quest to see what it gives. " if view == "q" else ""}What is done is dimmed. What is left stands out.</p></div>
<div class="pane">
  <div class="pane-main"><div class="acts">{''.join(acts)}</div></div>
  {side}
</div>'''
    return frame('Eikar') + sheet(EIKAR, 'Quests and Waypoints', body) + END


# ---------------------------------------------------------------- Items
def row(img, name, sub, q, where='', on=False, extra=''):
    return f'''<div class="row{" on" if on else ""}{" hover" if "hover" in extra else ""}"><input type="checkbox" aria-label="Select for moving"><img src="img/{img}.png" alt="">
<span class="nm q-{q}">{name}<small>{sub}</small></span><span class="where">{where}</span>{extra}</div>'''


def items():
    card = '''<div class="cardcol docked">
<aside class="fcard" role="dialog" aria-label="Harlequin Crest">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">Eikar</span></div>
    <div><span class="k">Location:</span> Equipped — Head <span class="k">· Inventory size:</span> 2 × 2 cells</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="img/cap.png" alt=""></div>
    <div class="tname q-unique">Harlequin Crest</div>
    <div class="base q-unique">Shako</div>
    <div class="meta">Unique · Helms · Elite · iLvl 87</div>
    <div class="line">Defense: 141</div>
    <div class="line">Durability: 12 of 12</div>
    <div class="line">Required Strength: 50</div>
    <div class="line">Required Level: 62</div>
    <div class="props-t">
      <div>+2 to All Skills</div>
      <div>+2 to all Attributes</div>
      <div>+142 to Life (Based on Character Level)</div>
      <div>+142 to Mana (Based on Character Level)</div>
      <div>Physical Damage Received Reduced by 10%</div>
      <div>50% Better Chance of Getting Magic Items</div>
    </div>
  </div>
</aside>
<section class="cblock favs">
  <h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span><span class="favchips"><span class="favchip">Magic find</span></span></h3>
</section>
<section class="cblock grow short">
  <h3 class="cblock-h"><span class="cblock-t"><span class="m-icon"><img src="img/cap.png" alt=""></span><span class="q-unique">Harlequin Crest</span></span><span class="cblock-n">4 copies</span></h3>
  <div class="cscroll">
  <ul class="copies">
    <li class="self"><span class="owner">Eikar</span><span class="cplace">Equipped — Head</span></li>
    <li class=""><span class="owner">Shared stash SC</span><span class="cplace">Tab 1</span></li>
    <li class=""><span class="owner">Shared stash SC</span><span class="cplace">Tab 5</span></li>
    <li class=""><span class="owner">Valhara</span><span class="cplace">Equipped — Head</span></li>
  </ul>
  </div>
</section>
</div>'''
    rows = ['<h3 class="grp">Equipment <span class="count">(9)</span></h3>',
            row('warstaff', "Ondal's Wisdom", 'Elder Staff', 'unique', 'Right hand'),
            row('cap', 'Harlequin Crest ★', 'Shako', 'unique', 'Head', True),
            row('amu1', "Mara's Kaleidoscope", 'Amulet', 'unique', 'Amulet', extra='<!-- hover -->'),
            row('tome', 'Measured Wrath', 'Grimoire', 'unique', 'Left hand'),
            row('chaingloves', 'Magefist', 'Light Gauntlets', 'unique', 'Gloves'),
            row('ring1', 'The Stone of Jordan', 'Ring', 'unique', 'Right ring'),
            row('sash', "Arachnid Mesh ★", 'Spiderweb Sash', 'unique', 'Belt'),
            row('ring2', 'Bul-Kathos\' Wedding Band', 'Ring', 'unique', 'Left ring'),
            row('heavyboots', 'War Traveler', 'Battle Boots', 'unique', 'Boots'),
            '<h3 class="grp">Inventory <span class="count">(12)</span></h3>',
            row('flamerift', 'Flame Rift', 'Grand Charm', 'unique', 'column 4, row 2'),
            row('coldrupture', 'Cold Rupture ★', 'Grand Charm', 'unique', 'column 5, row 2'),
            row('hellfiretorch', 'Hellfire Torch', 'Large Charm', 'unique', 'column 6, row 2'),
            row('smallcharm01', 'Ruby Small Charm of Vita', 'Small Charm', 'magic', 'column 3, row 1'),
            row('smallcharm02', 'Shimmering Small Charm of Good Luck', 'Small Charm', 'magic', 'column 4, row 1'),
            row('horadric_cube', 'Horadric Cube', 'Miscellaneous', 'normal', 'column 1, row 3')]
    body = f'''<div class="items-pane"><div class="items-main">
<div class="bar"><label class="field"><span>Filter items…</span><input type="text" value=""></label>
  <p class="help" style="margin:0 0 6px">Tick items to move them. Click a row to see the item and where it sits.</p></div>
<div class="rows">{''.join(rows)}</div></div>{card}</div>'''
    foot = '''
      <div class="win-foot"><span class="note">29 items</span><span class="sp"></span><button class="primary">Archive to…</button></div>'''
    return frame('Eikar') + sheet(EIKAR, 'Items', body, foot) + END


# ---------------------------------------------------------------- Shared stash
def stash():
    random.seed(7)
    smalls = ['jewel01', 'jewel02', 'jewel03', 'ring1', 'ring2', 'ring3', 'amu1', 'amu2', 'smallcharm01', 'smallcharm02', 'smallcharm03', 'r22', 'r30']
    qs = ['magic', 'rare', 'unique', 'rare', 'magic']
    def fill(cells, match=()):
        return [it(random.choice(smalls), x, y, 1, 1, random.choice(qs), 'match' if (x, y) in match else '') for x, y in cells]
    t1 = [it('greathelm', 0, 0, 2, 2, 'unique'), it('kiteshield', 2, 0, 2, 3, 'unique'), it('cap', 4, 0, 2, 2, 'unique', 'match', True), it('bonehelm', 6, 0, 2, 2, 'unique'),
          it('fullhelm', 8, 0, 2, 2, 'set'), it('scepter', 6, 2, 1, 3, 'magic'), it('wand', 7, 2, 1, 2, 'unique'), it('spear', 8, 2, 2, 4, 'unique')]
    t1 += fill([(x, y) for y in (6, 7, 8, 9) for x in range(0, 8) if (x + y) % 5 != 0] + [(8, 6), (9, 6), (9, 8), (9, 9)])
    t2 = [it('pike', 0, 0, 2, 3, 'unique'), it('fullplate', 2, 0, 2, 3, 'unique'), it('giantsword', 4, 0, 2, 4, 'unique'), it('flamerift', 8, 2, 1, 3, 'unique'),
          it('coldrupture', 9, 2, 1, 3, 'unique'), it('bonehelm', 0, 3, 2, 2, 'unique'), it('lightplate', 2, 3, 2, 3, 'unique'), it('longsword', 9, 6, 1, 4, 'normal')]
    t2 += fill([(x, 6) for x in range(0, 5)] + [(0, 7)] + [(x, 8) for x in range(0, 4)] + [(0, 9), (1, 9), (2, 9)])
    t3 = [it('towershield', 0, 2, 2, 3, 'unique'), it('crystalsword', 0, 6, 2, 4, 'set'), it('warhammer', 2, 6, 2, 4, 'unique'),
          it('morningstar', 4, 7, 2, 3, 'unique'), it('scimitar', 6, 7, 2, 3, 'unique'), it('grandscepter', 9, 7, 1, 3, 'rare')]
    t5 = [it('cap', 0, 4, 2, 2, 'unique', 'match'), it('gothicshield', 2, 4, 2, 3, 'unique'), it('blade', 2, 7, 1, 3, 'set'), it('hellfiretorch', 4, 7, 1, 3, 'unique', '', True)]
    t5 += fill([(x, y) for y in range(0, 10) for x in range(6, 10) if not (y < 3 and x == 6)])
    grids = ''.join(grid(f'Tab {i}', n, 10, 10, t) for i, n, t in [(1, 38, t1), (2, 24, t2), (3, 6, t3), (4, 0, []), (5, 38, t5)])
    tabs = ''.join(f'<button role="tab"{" class=on" if on else ""}>{t} <span class="n">{n}</span></button>' for t, n, on in
                   [('Overview', 106, True), ('Items', 106, False), ('Runes', 29, False), ('Gems', 35, False), ('Materials', 17, False)])
    body = f'''<section class="sheet win">
      <div class="win-body">
        <button class="ghost close" title="Close">✕</button>
        <div class="head"><div class="id">
          <div class="cname" style="color:var(--gold-pale)">Shared stash SC</div>
          <div class="subline"><span>8 tabs</span><span>187 items</span></div>
          <div class="badges"><span class="gold-line"><img src="img/gold.png" alt="Gold">Stash: <b>9,671,529</b></span></div>
        </div></div>
        <div class="file" title="ModernSharedStashSoftCoreV2.d2i">modified 12/19/2026, 08:06 PM</div>
        <nav class="subtabs" role="tablist">{tabs}</nav>
        <div class="bar"><label class="field"><span>Filter items…</span><input type="text" value="harlequin"></label>
          <p class="help" style="margin:0 0 6px">2 items found: Tab 1, Tab 5. The others are dimmed.</p></div>
        <div class="stash-grids dimmed">{grids}</div>
      </div>
    </section>'''
    return stash_frame() + body + END


def archived_mule():
    """An archived mule: the sheet of a mule (three sub-tabs, the free room) with the mark and the button of an archived character."""
    m = open('../../characters-tab-mockup/src/body-e-nocard.html').read()
    m = m[m.index('<section class="sheet win">'):]
    for a, b in [('src="img/sorceress.webp"', 'src="img/necromancer.webp"'), ('#6fa8ff', '#9bd17a'), ('Mule-OneHand', 'Mule-Helmets'),
                 ('Sorceress level 1', 'Necromancer level 1')]:
        assert a in m, a
        m = m.replace(a, b)
    a = '<span class="badge mule">Mule</span>'
    assert m.count(a) == 1
    m = m.replace(a, a + '\n              ' + ARCHIVED_BADGE)
    a = '        </div>\n        <div class="file"'
    assert m.count(a) == 1
    return archived_frame('Mule-Helmets') + m.replace(a, f'          {BACK}\n' + a)


PAGES = {'overview': overview, 'character': character, 'mercenary': mercenary, 'skills': skills, 'quests': lambda: quests('q'),
         'waypoints': lambda: quests('w'), 'items': items, 'stash': stash, 'archived': lambda: overview(True), 'restore-sheet': lambda: overview(backup=True), 'archived-mule': archived_mule}
TITLES = {'overview': 'Overview', 'character': 'Character', 'mercenary': 'Mercenary', 'skills': 'Skills', 'quests': 'Quests and Waypoints, quests',
          'waypoints': 'Quests and Waypoints, waypoints', 'items': 'Items', 'stash': 'Shared stash', 'archived': 'Overview of an archived character', 'restore-sheet': 'Overview of a character of a dated backup, shown inside the Backups mockup',
          'archived-mule': 'Overview of an archived mule'}
for k, f in PAGES.items():
    html = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-127 mockup, character sheet: {TITLES[k]}</title>\n<style>\n{CSS}\n</style></head>\n'
            f'<body class="dir-b dir-d dir-d2 dir-e">\n{f()}</body></html>\n')
    open(f'../{k}.html', 'w').write(html)
    print('built', k)
