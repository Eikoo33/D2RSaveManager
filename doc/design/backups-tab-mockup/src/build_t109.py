"""Builds backups.html (TASK-109 mockup of the Backups tab) from the style layers of mockup E plus t109.css."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

LAYERS = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 't109.css', '../../common/screen.css']

# (date, trigger class, trigger label, folder, new folder, result html, duration, row class, failure cause)
RUNS = [
    ('12/20/2026, 11:15 PM', 'manual', 'Manual', '20261220-ROTW', False,
     '<span class="ok">2 file(s) copied · 9.6 KB</span> <span class="unch">· 10 up to date</span>', '96 ms', '', None),
    ('12/20/2026, 10:00 PM', 'daily', 'Daily', '20261220-ROTW', False, 'No change (12 files up to date)', '41 ms', 'idle plain', None),
    ('12/20/2026, 09:42 PM', 'game', 'Game closed', '20261220-ROTW', False,
     '<span class="ok">2 file(s) copied · 9.7 KB</span> <span class="unch">· 10 up to date</span>', '88 ms', '', None),
    ('12/20/2026, 09:12 PM', 'game', 'During the game', '20261220-ROTW', False,
     '<span class="ok">1 file(s) copied · 4.9 KB</span> <span class="unch">· 10 up to date</span> <span class="err">· 1 failure(s)</span>',
     '104 ms', 'error',
     'Eikar.d2s: The process cannot access the file because it is being used by another process. (os error 32)'),
    ('12/20/2026, 08:42 PM', 'game', 'During the game', '20261220-ROTW', False, 'No change (12 files up to date)', '39 ms', 'idle plain', None),
    ('12/20/2026, 08:12 PM', 'game', 'Game launched', '20261220-ROTW', False, 'No change (12 files up to date)', '44 ms', 'idle plain', None),
    ('12/20/2026, 08:05 PM', 'startup', 'Startup', '20261220-ROTW', True,
     '<span class="ok">12 file(s) copied · 58.4 KB</span> <span class="unch">· 0 up to date</span>', '212 ms', '', None),
    ('12/19/2026, 10:00 PM', 'daily', 'Daily', '20261219-ROTW', False, 'No change (12 files up to date)', '40 ms', 'idle plain', None),
    ('12/19/2026, 08:07 PM', 'manual', 'Manual', '20261219-ROTW', False,
     '<span class="ok">3 file(s) copied · 14.2 KB</span> <span class="unch">· 9 up to date</span>', '101 ms', '', None),
    ('12/19/2026, 06:30 PM', 'startup', 'Startup', '20261219-ROTW', True,
     '<span class="ok">12 file(s) copied · 58.1 KB</span> <span class="unch">· 0 up to date</span>', '205 ms', '', None),
    ('12/18/2026, 10:00 PM', 'daily', 'Daily', '20261218-ROTW', False, 'No change (12 files up to date)', '38 ms', 'idle plain', None),
    ('12/18/2026, 07:48 PM', 'startup', 'Startup', '20261218-ROTW', True,
     '<span class="ok">12 file(s) copied · 57.9 KB</span> <span class="unch">· 0 up to date</span>', '198 ms', '', None),
    ('12/16/2026, 10:00 PM', 'daily', 'Daily', '20261216-ROTW', False, 'No change (11 files up to date)', '37 ms', 'idle plain', None),
    ('12/16/2026, 09:03 PM', 'startup', 'Startup', '20261216-ROTW', True,
     '<span class="ok">11 file(s) copied · 52.3 KB</span> <span class="unch">· 0 up to date</span>', '190 ms', '', None),
]


def runs_html():
    out = []
    for when, cls, label, folder, new, result, dur, rowcls, cause in RUNS:
        badge = '<span class="badge new">new folder</span>' if new else ''
        extra = f'\n            <span class="cause">{cause}</span>' if cause else ''
        out.append(
            f'          <li class="run {rowcls}">\n'
            f'            <span class="when-col">{when}</span>\n'
            f'            <span class="badge trig {cls}">{label}</span>\n'
            f'            <span class="target" title="C:\\Users\\Public\\D2R backups\\{folder}">{folder}{badge}</span>\n'
            f'            <span class="result">{result}</span>\n'
            f'            <span class="dur">{dur}</span>{extra}\n'
            f'          </li>')
    return '\n'.join(out)


BACKUP_CHARACTERS = [
    ('Active characters', [('Eikar', 'Warlock', 95, 'hover'), ('Ilda', 'Sorceress', 91, ''), ('Lydia', 'Paladin', 94, ''),
                           ('Valhara', 'Amazon', 90, ''), ('Mule-OneHand', 'Sorceress', 1, ''), ('Mule-Runes', 'Barbarian', 1, '')]),
    ('Retired', [('Baltazar', 'Necromancer', 92, ''), ('Zanya', 'Amazon', 88, ''), ('Mule-Helmets', 'Druid', 1, '')]),
]


def restore_list():
    """The characters of the dated backup that is open: the way back, the day, then one group per folder."""
    out = ['<div class="copy-head"><button class="small">← All backups</button>'
           '<span class="copy-day">Backup of Saturday, December 19, 2026</span></div>\n'
           '            <p class="hint">Click a character to see its sheet as it was that day, and restore it.</p>']
    for folder, rows in BACKUP_CHARACTERS:
        out.append(f'            <h3 class="copy-group">{folder} <span class="count">({len(rows)})</span></h3>\n            <ul class="copies chars">')
        for name, cls, level, hover in rows:
            out.append(f'              <li{" class=\"hover\"" if hover else ""}><span class="date">{name}</span>'
                       f'<span class="n">{cls} · lvl {level}</span><span class="go">›</span></li>')
        out.append('            </ul>')
    return '\n'.join(out)


def build():
    css = '\n'.join(open(os.path.join(HERE, f), encoding='utf-8').read() for f in LAYERS)
    css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
           .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
    # the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
    assert css.count('url(fonts/') == 3
    css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
    body = open(os.path.join(HERE, 'body-backups.html'), encoding='utf-8').read().replace('{{RUNS}}', runs_html())
    html = ('<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-109 mockup, Backups tab</title>\n'
            f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e t109">\n<!-- BODY -->\n{body}<!-- /BODY -->\n</body></html>\n')
    out = os.path.join(HERE, '..', 'backups.html')
    open(out, 'w', encoding='utf-8', newline='\n').write(html)
    print('built', os.path.normpath(out))
    # second page: a dated backup is open in the Restore window, which lists its characters
    start, end = html.index('<p class="hint">Click a backup'), html.index('</ul>', html.index('<ul class="copies">')) + 5
    out = os.path.join(HERE, '..', 'backups-restore.html')
    open(out, 'w', encoding='utf-8', newline='\n').write(html[:start] + restore_list() + html[end:])
    print('built', os.path.normpath(out))
    # third page: a character of the backup is open, its read-only sheet in a large window over the tab.
    # The sheet is the page restore-sheet.html of the character sheet mockup.
    page = html[:start] + restore_list() + html[end:]
    window = ('<div class="dlg-backdrop"><div class="sheet-win" role="dialog" aria-modal="true">'
              '<iframe src="../character-sheet-mockup/restore-sheet.html" title="Eikar, backup of Saturday, December 19, 2026"></iframe></div></div>\n')
    assert page.count('<!-- /BODY -->') == 1
    out = os.path.join(HERE, '..', 'backups-restore-sheet.html')
    open(out, 'w', encoding='utf-8', newline='\n').write(page.replace('<!-- /BODY -->', window + '<!-- /BODY -->'))
    print('built', os.path.normpath(out))


if __name__ == '__main__':
    build()
