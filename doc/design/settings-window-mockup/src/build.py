"""Builds ../settings-*.html (TASK-124 mockup of the Settings window) from the layers of mockup E and t124.css."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

os.chdir(os.path.dirname(os.path.abspath(__file__)))


def read(name):
    return open(name, encoding='utf-8').read()


css = '\n'.join(read(f) for f in ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 't124.css', '../../common/screen.css'])
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
# the application behind the window: the Characters tab of mockup E, the ⚙ button lit
app = read('body-e-nocard.html').replace('<button class="ghost" title="Settings">', '<button class="ghost on" title="Settings">')
pages = {
    'general': ['dlg-general.html'],
    'log': ['dlg-log.html'],
    'data': ['dlg-data.html'],
    'data-import': ['dlg-data.html', 'dlg-import.html'],
}
for name, parts in pages.items():
    body = app + ''.join(read(p) for p in parts)
    html = ('<!doctype html>\n<html lang="en"><head><meta charset="utf-8">'
            f'<title>TASK-124 mockup, Settings window, {name}</title>\n'
            f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e">\n{body}</body></html>\n')
    open(f'../settings-{name}.html', 'w', encoding='utf-8').write(html)
    print('built', name)
