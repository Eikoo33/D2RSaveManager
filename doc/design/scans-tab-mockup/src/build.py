"""Builds ../scans.html (TASK-110 mockup of the Scans tab) from the layers of mockup E and scans.css."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

os.chdir(os.path.dirname(os.path.abspath(__file__)))
files = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 'scans.css', '../../common/screen.css']
css = '\n'.join(open(f, encoding='utf-8').read() for f in files)
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
body = open('body-scans.html', encoding='utf-8').read()
html = ('<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-110 mockup, Scans tab</title>\n'
        f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e scans-page">\n{body}</body></html>\n')
open('../scans.html', 'w', encoding='utf-8').write(html)
print('built scans.html')
