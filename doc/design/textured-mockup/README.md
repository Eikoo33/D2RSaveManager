# Textured mockup of the Characters tab

This folder holds the study of Backlog task TASK-150. It shows one screen of the application dressed with textures: stone, worn metal and an ornament band.

The mockup is kept as a reference. Variant B is built in the application. The section [Textures](../../technical/ui-design.md#textures) of the interface design describes what is built.

The screen is the Characters tab with a character sheet open. It is the page `e.html` of the [mockup of the Characters tab](../characters-tab-mockup/README.md). The mockup adds one style layer to it.

The textures come from the internet, under free licences. No file comes from the game.

## Pages

| File | What it shows |
|---|---|
| `current.html` | the look without texture, called "current look" below |
| `textured-a.html`, `textured-a-1440.png` | variant A, restrained, at 1440 × 900 |
| `textured-a-3840.png` | variant A at 3840 × 2160. The page is enlarged by 1.45 |
| `textured-b.html`, `textured-b-1440.png` | variant B, stronger, at 1440 × 900 |
| `compare.html`, `compare-1440.png` | the three looks side by side, each in a pane of 1440 × 900 |
| `img/` | the texture tiles |
| `src/textured.css` | the style layer |
| `src/build.py` | the script of the pages |
| `src/prepare.py` | the script of the tiles |
| `src/shot.sh`, `src/shots.sh` | the scripts of the screenshots |
| `src/contrast.py`, `src/measure.sh`, `src/tiles.py` | the scripts of the contrast |

Open a page in a browser to see it. It loads nothing from the network.

The pages load the fonts and the pictures of the items from the folder of the mockup of the Characters tab. If that folder moves, the pages lose the fonts and the pictures.

## Difference with the application

Some pages and screenshots show "In no list" in the card of an item that is in no favourite list. The application does not. It hides the block of the favourite lists of such an item. The pages and the screenshots stay as they are.

## The two variants

| Element | Variant A | Variant B |
|---|---|---|
| Page background | dark stone | dark stone |
| Window background | dark stone with pale veins | the sheet in stone, the two windows of the left in worn metal |
| Title band of a window and of a card block | ornament band | ornament band, closed by a gold strip |
| Buttons | plate of lighter stone, with a pressed state | the same |
| Grid cells | one stone slot per cell | the same |
| Header | unchanged | worn metal, closed by a gold strip |
| Tabs of the header and of the sheet | unchanged | unchanged: no plate, the gold line and the gem of the open tab |
| Dividers | unchanged | a strip of worn gold between two dark lines |
| Floating card | unchanged | very dark stone |
| Gold frames and corner ornaments | kept | kept |

The button "Select all" is drawn pressed in the two variants. A screenshot cannot show a click.

## Texture and element

| Texture | Element | Drawn size of one tile |
|---|---|---|
| `stone-page.webp` | page background; floating card (variant B) | 512 × 512 px |
| `stone-window.webp` | window background | 768 × 768 px |
| `band-ornament.webp` | title band of a window, title band of a card block | the height of the band |
| `stone-button.webp` | buttons, plate of the main button | 256 × 256 px |
| `cell-slot.png` | grid cells | one cell, 28 × 28 px |
| `metal-worn.webp` | header, windows of the left (variant B) | 512 × 512 px |
| `gold-trim.webp` | dividers (variant B) | 128 × 2 px or 128 × 3 px |

## Textures used

Every texture is under CC0 1.0. No attribution is required. The attribution text is the credit that the source asks for as a courtesy.

| File | Source | Author | Licence | Attribution text | Change made |
|---|---|---|---|---|---|
| `stone-page.webp` | [Rock035, ambientCG](https://ambientcg.com/a/Rock035) | ambientCG | CC0 1.0 | "Rock035 from ambientCG.com, CC0" | colour map at 2048 px reduced to 1024 px, grey levels darkened to 0-36, warm tint |
| `stone-window.webp` | [Rock030, ambientCG](https://ambientcg.com/a/Rock030) | ambientCG | CC0 1.0 | "Rock030 from ambientCG.com, CC0" | colour map at 2048 px reduced to 1536 px, grey levels darkened to 4-43, warm tint |
| `stone-button.webp` | [Marble012, ambientCG](https://ambientcg.com/a/Marble012) | ambientCG | CC0 1.0 | "Marble012 from ambientCG.com, CC0" | colour map at 2048 px reduced to 512 px, grey levels darkened to 26-91 |
| `metal-worn.webp` | [Metal013, ambientCG](https://ambientcg.com/a/Metal013) | ambientCG | CC0 1.0 | "Metal013 from ambientCG.com, CC0" | colour map at 2048 px reduced to 1024 px, grey levels darkened to 9-45, cold tint |
| `gold-trim.webp` | [Metal048C, ambientCG](https://ambientcg.com/a/Metal048C) | ambientCG | CC0 1.0 | "Metal048C from ambientCG.com, CC0" | colour map at 2048 px reduced to 512 px, a strip of 16 rows kept, gold tint |
| `band-ornament.webp` | [Floral Jacquard, Poly Haven](https://polyhaven.com/a/floral_jacquard) | colormass (photography), Rico Cilliers (processing) | CC0 1.0 | "Floral Jacquard by colormass and Rico Cilliers, polyhaven.com, CC0" | colour map at 2048 × 3106 px reduced to 256 px of width, one row of motifs of 96 rows kept, grey levels darkened to 5-62, warm tint |
| `cell-slot.png` | [RPG Inventory, OpenGameArt](https://opengameart.org/content/rpg-inventory), file `BlankSlot.png` | itsmars | CC0 1.0 | "RPG Inventory by itsmars, opengameart.org, CC0" | none: 64 × 64 px, as downloaded |

The sources offer finer files. ambientCG gives each texture up to 8192 px. Poly Haven gives the fabric at 7694 × 11668 px.

Each tile keeps its whole width, so it joins itself from left to right. The square tiles keep their whole height too. The script wraps the edges of a tile before it reduces it. To check the seams, each tile of `img/` was laid four times and looked at, at full scale and brightened. The screenshots were looked at too. No seam shows. The slot of a cell has its own edges: it is one cell, not a seamless tile.

## Other free sources found, not used

| Source | Author | Licence | Definition | What it holds | Why it is left |
|---|---|---|---|---|---|
| [Dark ARPG UI, OpenGameArt](https://opengameart.org/content/dark-arpg-ui) | vault13dweller | CC-BY 4.0, attribution required | panel 496 × 128 px, golden frame 14 × 14 px, buttons 64 × 64 px | a panel, a golden frame, three buttons with their pressed state, a divider, orbs | too small for a page enlarged by 1.45. Its file `sources.txt` also lists a base model under a Reallusion licence and a blog whose textures are "free to use" |
| [RPG GUI construction kit v1.0, OpenGameArt](https://opengameart.org/content/rpg-gui-construction-kit-v10) | Lamoot | CC-BY 3.0, attribution required | one sheet of 1024 × 666 px | bronze corners, plates, dividers, small bosses | small pieces, brown and bronze, far from the grey stone of the menus |
| [RPG BankStash, OpenGameArt](https://opengameart.org/content/rpg-bankstash) | itsmars | CC0 | panel 554 × 1080 px, slot 64 × 64 px | a stash panel in carved dark stone with a skull | a whole panel, not a tile. Its slot is the same file as the one used |
| [Fantasy UI Borders, OpenGameArt](https://opengameart.org/content/fantasy-ui-borders) | Kenney | CC0 | more than 130 small sprites, with a vector source | frames and dividers for windows, as flat white shapes | flat shapes without matter. They could replace the corner ornaments, not the textures |
| [Flare windows, OpenGameArt](https://opengameart.org/content/flare-windows) | Blarumyrran | CC0 | texture 750 × 750 px, frame 384 × 800 px | a blue-grey stone texture and a window frame | the texture has large blots and its seam is not stated |
| [Golden UI, OpenGameArt](https://opengameart.org/content/golden-ui) | Buch | CC0 | not read | interface pieces in gold, by its title | its preview was not looked at |
| [Fantasy UI Box, OpenGameArt](https://opengameart.org/content/fantasy-ui-box) | StumpyStrust | CC0 | not read | one box for a fantasy interface, by its page | its preview was not looked at |
| [Poly Haven](https://polyhaven.com/textures): Rock 01, Dark Rock, Metal Plate 02, Slate Floor | Rob Tuytel, Amal Kumar, Dimitrios Savva | CC0 | up to 8192 px, seamless | plain stone, cracked dark rock, corroded plates, slate slabs | kept in reserve. The stones of ambientCG are closer to the menus of the game |
| [ambientCG](https://ambientcg.com/list?type=material): Metal017, Metal042A | ambientCG | CC0 | up to 8192 px, seamless | eroded bronze, hammered gold | kept in reserve for a bronze or gold trim |
| [StonebaseUI, itch.io](https://itchabop.itch.io/stonebase-ui-pack) | itchabop | paid pack, 8 USD | not read | stone interface pieces | not free |

No free pack holds a stone button with a pressed state at a high definition. The mockup draws the pressed state itself: the same stone tile, darker, with an inner shadow.

No free ornament band was found either. The band of the mockup is one row of an embossed fabric. Two of the sources to try gave nothing:

- Wikimedia Commons: its search answered "too busy" at each try. It was not searched.
- itch.io: its lists refuse automated reading. Only one pack was seen, and it is paid.

A search engine also listed public-domain ornament drawings on freesvg.org. They were not checked.

## Pictures of the interface of the game found on the internet

These pictures belong to Blizzard Entertainment. No page found states a licence that allows their reuse. No file was downloaded.

| Source | What it holds | What its page says | Decision |
|---|---|---|---|
| [dschu012/d2s-ui, GitHub](https://github.com/dschu012/d2s-ui), folder `src/assets/` | ten small PNG files of the inventory panel of the original game: `inv_grid.png`, `inv_armor.png`, `inv_weapons.png` and others, 600 to 3400 bytes each | the repository states no licence | left |
| [HighTechLowIQ/ModdingDiablo2Resurrected, GitHub](https://github.com/HighTechLowIQ/ModdingDiablo2Resurrected), folder `mods/` | PNG files next to the `.sprite` files of example mods: `custom_panel_bg.png` (3.7 MB), `stash_tabs.png`, one potion | the repository states no licence | left |
| [txtatech/d2r-ptmod, GitHub](https://github.com/txtatech/d2r-ptmod) | interface panels reworked by a modder. No picture file: layouts and `.sprite` files | its README says that the game is copyrighted by Blizzard Entertainment, all rights reserved | left |
| [pairofdocs/dc6_png_enhance, GitHub](https://github.com/pairofdocs/dc6_png_enhance) | a tool that turns a `.dc6` picture of the original game into a PNG, with one item picture as an example | GPL-2.0 for the tool. This licence does not cover the picture of the game | left |
| [sajonoso/d2mods, GitHub](https://github.com/sajonoso/d2mods), folder `docs/images/` | screenshots of the stash, the inventory and the cube of the original game, as JPEG | the repository states no licence | left |
| [The Spriters Resource, Diablo 2](https://www.spriters-resource.com/pc_computer/diablo2diablo2lordofdestruction/) | sheets of the classes, the monsters and the objects. A search listed no interface sheet | the site refuses automated reading, its terms were not read | left |
| Fan wikis: diablo-archive.fandom.com, purediablo.com | pages on the interface, with screenshots | the sites refuse automated reading. The licence of a wiki covers its texts, not the pictures of the game | left |
| [Nexus Mods, Diablo II: Resurrected](https://www.nexusmods.com/diablo2resurrected/mods/categories/4/) | interface mods as `.sprite` files, and a sprite editor that exports PNG (mod 330) | each mod has its own permissions. The pieces come from the game or are reworked from it | left |
| Game archive, through CascView and a sprite editor | every original panel, frame, button and cell | needs the files of the game: set aside by the user | left |

No public site was found that publishes the original interface textures as PNG files under a stated licence.

## Contrast

The main texts must reach 4.5:1 against what is behind them.

The measure is taken on the pages, not on the tiles alone. It follows these steps:

1. A probe page records every text with its colour and its place. Then it hides the texts.
2. A screenshot of the probe page at 1440 × 900 shows only the backgrounds.
3. The script `src/contrast.py` smooths the background over 3 × 3 px.
4. For each text, the script reads the background in the rectangle of the text. It leaves out 15% of the height at the top and at the bottom, where no letter is drawn. It also leaves out 1 px on each side.
5. The script computes the ratio against the lightest point and against the darkest point.

The table gives, for each surface, the text with the lowest ratio. The first figure is against the lightest point, the second against the darkest point.

| Surface | Text with the lowest ratio | Current look | Variant A | Variant B |
|---|---|---|---|---|
| List window | name of a Warlock, red `#ff4d4d` | 5.71 / 5.71 | 5.30 / 5.85 | 5.34 / 5.92 |
| Floating card | unmet requirement, red `#ff4d4d` | 6.08 / 6.11 | 6.08 / 6.11 | 6.02 / 6.31 |
| Sheet window | name of the character, blue `#6fa8ff`, in the current look; grid title, gold `#c9a45c`, in the variants | 7.76 / 7.76 | 7.39 / 8.22 | 7.46 / 8.23 |
| Locations window | hint, ash `#bcb09a` | 8.25 / 8.25 | 8.02 / 9.30 | 7.60 / 9.15 |
| Header | icon button, ash `#bcb09a` | 8.10 / 8.28 | 7.05 / 8.28 | 7.67 / 9.10 |
| Tab of the header | closed tab `#c9b48c` | 8.57 / 8.75 | 8.57 / 8.75 | 8.88 / 9.74 |
| Tab of the sheet | closed tab `#bcb09a` | 8.73 / 8.73 | 8.35 / 9.07 | 8.35 / 9.07 |
| Title band | window title, pale gold `#e3c98a` | 8.58 / 8.62 | 7.80 / 10.73 | 7.80 / 10.63 |
| Stone button | button text `#f3e8cf` | 14.18 / 14.18 | 8.01 / 13.71 | 8.01 / 13.71 |
| Main button | button text `#f6ecd4` | 9.78 / 11.98 | 8.39 / 14.34 | 8.39 / 14.34 |

Every text of the screen reaches 4.5:1 in the two variants. The lowest ratio is 5.30, for the red name of a Warlock in the list of variant A.

### On the tiles

The first measure only knows the places where this screen has a text. A second measure reads each whole tile. It also holds for a text placed anywhere. The script is `src/tiles.py`. It prepares each tile in three steps:

1. It lays the tile several times, so that the seams are measured too.
2. It smooths the result over 3 × 3 px.
3. It darkens the result by the lightest veil that the style layer lays over the tile.

The first figure is against the lightest point of the tile, the second against the darkest point.

| Tile, where it is drawn | Grey levels | Text colours: lightest / darkest |
|---|---|---|
| `stone-window.webp`, window | 10-36 | text `#e9dcc0` 11.39 / 14.55, ash `#bcb09a` 7.23 / 9.24, gold `#c9a45c` 6.59 / 8.42, red `#ff4d4d` 4.73 / 6.04, blue `#6fa8ff` 6.42 / 8.21, `#d9b04e` 7.56 / 9.67, `#9bd17a` 8.69 / 11.10, `#f3e7c4` 12.55 / 16.04 |
| `metal-worn.webp`, window of the left (variant B) | 11-35 | text 11.51 / 14.47, ash 7.31 / 9.19, gold 6.66 / 8.38, red 4.78 / 6.01, blue 6.49 / 8.16, `#d9b04e` 7.65 / 9.61, `#9bd17a` 8.78 / 11.04, `#f3e7c4` 12.68 / 15.95 |
| `metal-worn.webp`, header (variant B) | 11-36 | pale gold `#e3c98a` 9.57 / 12.14, ash 7.23 / 9.17, tab `#c9b48c` 7.66 / 9.71 |
| `band-ornament.webp`, title band | 13-56 | pale gold `#e3c98a` 7.26 / 12.00, unique `#c8b07a` 5.56 / 9.19, gold `#c9a45c` 5.00 / 8.26, ash 5.49 / 9.07 |
| `stone-button.webp`, button | 31-85 | `#f3e8cf` 6.15 / 13.52, `#f6ecd4` 6.37 / 14.00 |
| `stone-page.webp`, floating card (variant B) | 2-22 | text 13.28 / 15.26, ash 8.43 / 9.69, red 5.51 / 6.34, property `#9a9aff` 7.25 / 8.33, unique 8.54 / 9.82 |

Every colour reaches 4.5:1 on every point of its tile. The lowest ratio is 4.73, for the red on the lightest vein of the window stone.

No text stands on `cell-slot.png` nor on `gold-trim.webp`.

The red `#ff4d4d` sets the limit. It falls under 4.5:1 on a background lighter than grey 40 out of 255. The stone and the metal of the windows are darkened under this level for this reason.

In variant A the header is unchanged. Its lowest ratio moves all the same: the gold rim of the stone button "Switch" touches the rectangle of the icon next to it.

The text of a disabled button and the placeholder of a field are not measured.

## How to rebuild

1. Run `python3 src/build.py`. It writes `current.html`, `textured-a.html`, `textured-b.html` and `compare.html`. It needs the standard library only.
2. Run `src/shots.sh` from WSL. It retakes the four screenshots with headless Edge. It deletes each old file first and stops when a file is missing.

To rebuild the tiles of `img/`:

1. Download the colour map of each texture from its source: the `2K-JPG` archive of ambientCG, the 2k JPEG of Poly Haven, the file `BlankSlot.png` of OpenGameArt. Put them in one folder outside the repository.
2. Run `python3 -I src/prepare.py <that folder> [<folder of Pillow and numpy>]`. It needs Pillow and numpy.

To measure the contrast again:

1. Run `python3 src/build.py --probe`. It also writes the probe pages `zz-probe-<page>.html`.
2. Run `src/measure.sh <page> <work folder> [<folder of Pillow and numpy>]` for `current`, `textured-a` and `textured-b`. It prints one line per surface and colour.
3. Delete the probe pages.
4. Run `python3 -I src/tiles.py [<folder of Pillow and numpy>]` for the measure on the tiles.

## Notes on the build

- The style layer `src/textured.css` sits between `components.css` and `screen.css` of the [shared base](../common/README.md). It uses no size that follows the window. Every tile has a size in px. The built pages still hold `100vh` and `100vw`. These sizes come from the shared layers and from the body of the page `e.html`.
- The file of a tile is twice as fine as its drawn size. It stays sharp when the page grows by 1.45.
- A large window would show the tile as a regular pattern. Two wide dark veils with other periods shade the stone of the windows. A veil only darkens. It never lowers the contrast of a light text.
- The file `screen.css` of the shared base still holds the steps 1.7 and 2. The build drops them, so the zoom stops at 1.45. It stops there too in the built pages of the other mockups. A rebuild of another mockup from that file would bring the two steps back.

## Choices made

| Topic | Choice |
|---|---|
| Variant | variant B |
| Tabs of the header and of the sheet | no plate |
| Sources | ambientCG, Poly Haven and OpenGameArt. All the textures kept are under CC0 |
| Credit | none in the About window. The sources and the licences are in the documentation |
| Ornament band | the row of embossed fabric of the mockup |
| Stone | as dark as in the mockup, so that the red and blue texts keep their contrast |
| Use in the application | seven tiles, 400 KB together, in `frontend/src/assets/textures/` |

## Open point

The pictures of the interface of the game found on the internet carry no licence. No texture of the application comes from them. Are these pictures set aside for good?
