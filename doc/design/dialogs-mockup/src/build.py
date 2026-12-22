"""Builds the pages of the small elements that open over a page: the windows of a question, the open list of a
selector and the tip of an icon button. Each page is the built page of the Characters tab with one element added."""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = os.path.join(HERE, '..', '..', 'characters-tab-mockup', 'e-nocard.html')
base = open(BASE, encoding='utf-8').read()
# the pictures and the fonts stay in the folder of the Characters mockup
assert base.count('url(fonts/') == 3
base = base.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/').replace('src="img/', 'src="../characters-tab-mockup/img/')
# the header as the application writes it (en.ts): rescan
assert base.count('title="Rescan"') == 1
base = base.replace('title="Rescan"', 'title="Reload saves"')
for style in ['.dlg-backdrop', '.droplist', '.tip {']:
    assert style in base, f'rebuild the Characters mockup first: {style} is missing'


def question(title, text, buttons, field='', role='dialog'):
    """The window of DialogHost.vue: the title, the message, the field of a prompt, then the buttons."""
    return (f'<div class="dlg-backdrop">\n  <form class="dlg win" role="{role}" aria-modal="true">\n    <div class="win-body">\n'
            f'      <h3 class="dlg-q">{title}</h3>\n      <p class="dlg-text">{text}</p>\n{field}    </div>\n'
            f'    <div class="dlg-foot">{buttons}</div>\n  </form>\n</div>\n')


CANCEL = '<button type="button">Cancel</button>'
DAY = 'Saturday, December 19, 2026'

OVERLAYS = {
    # restore.deleteTitle / deleteText / delete: a confirm whose button is dangerous
    'confirm-danger': question(
        f'Delete the backup of {DAY}?',
        f'The backup of {DAY} is sent to the Windows Recycle Bin, from where you can put it back by hand. '
        'Its characters can no longer be restored from this list.',
        CANCEL + '<button type="submit" class="danger">Delete</button>'),
    # restore.confirmTitle / confirmText / restore: a confirm whose button is the main action
    'confirm': question(
        'Restore Eikar?',
        f'The version of Eikar from the backup of {DAY} replaces the current character of that name in the saves. '
        'The current character is not deleted: its files are moved into the set-aside folder of the application data '
        'folder, from where you can put it back by hand.',
        CANCEL + '<button type="submit" class="primary">Restore</button>'),
    # folder.newTitle / newText / placeholder / create: a prompt
    'prompt': question(
        'New archive folder',
        'Characters stored in a subfolder are no longer visible in the game.',
        CANCEL + '<button type="submit" class="primary">Create</button>',
        field='      <input type="text" placeholder="e.g. Rune mules">\n'),
    # move.gameTitle / itemMove.gameText: an alert, one button
    'alert': question(
        'Diablo II: Resurrected is running',
        'Quit the game before moving items: the move cannot be forced while the game is running.',
        '<button type="submit" class="primary">OK</button>', role='alertdialog'),
}

SORT = '<label class="field"><span>Sort</span><select><option>Name</option></select></label>'
SORT_OPEN = ('<label class="field drop-open"><span>Sort</span><select><option>Name</option></select>'
             '<ul class="droplist" role="listbox"><li class="on">Name</li><li class="hover">Level</li><li>Last played</li></ul></label>')
RELOAD = '<button class="ghost" title="Reload saves">⟳</button>'
RELOAD_TIP = '<button class="ghost tip-open" title="Reload saves">⟳<span class="tip" role="tooltip">Reload saves</span></button>'


def page(name):
    html = base
    if name in OVERLAYS:
        assert html.count('<script>') == 1
        html = html.replace('<script>', OVERLAYS[name] + '<script>')
    elif name == 'list-open':
        assert html.count(SORT) == 1
        html = html.replace(SORT, SORT_OPEN)
    elif name == 'tip':
        assert html.count(RELOAD) == 1
        html = html.replace(RELOAD, RELOAD_TIP)
    open(os.path.join(HERE, '..', f'{name}.html'), 'w', encoding='utf-8', newline='\n').write(html)


for n in [*OVERLAYS, 'list-open', 'tip']:
    page(n)
print('built', len(OVERLAYS) + 2, 'pages')
