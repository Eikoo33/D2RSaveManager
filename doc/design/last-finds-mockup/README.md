# Mockup of the last finds

> **To be reworked.** The user is not satisfied with this mockup yet. It is a draft, kept to start again from it. It is not a reference: do not build the screen from it (Backlog task TASK-232).

The screen lists the last items that a scan saw for the first time. For each one, it says whether the item is worth keeping. Nothing of it is built.

The texts of the mockup are in French.

## Open the mockup

Open a page in a browser. The pages are clickable and load nothing from the network. They are drawn for a window 1440 px wide.

| Page | What it shows |
|---|---|
| `start.html` | the places that lead to the finds, and what each screen shows |
| `finds.html` | the list of the finds and the comparison |
| `messages.html` | six particular cases |

The address can end with a state: `finds.html?start=better`.

| Page | State | Screenshot | What it shows |
|---|---|---|---|
| `start.html` | none | [start](shots/start.webp) | the sub-tab, the message after a scan, the block of the statistics |
| `finds.html` | `new-version` | [finds-new-version](shots/finds-new-version.webp) | a new version of an owned item |
| `finds.html` | `better` | [finds-better](shots/finds-better.webp) | a copy better than two others |
| `finds.html` | `less-good` | [finds-less-good](shots/finds-less-good.webp) | the filter of the copies that are less good or the same |
| `finds.html` | `gone` | [finds-gone](shots/finds-gone.webp) | an item that is no longer in the saves |
| `finds.html` | `workshop` | [finds-workshop](shots/finds-workshop.webp) | a base useful to the runeword workshop |
| `finds.html` | `search` | [finds-search](shots/finds-search.webp) | a search in the finds |
| `finds.html` | `thirty` | [finds-thirty](shots/finds-thirty.webp) | the list limited to 30 finds |
| `messages.html` | none | [messages](shots/messages.webp) | the six cases |

## What the user asked for

- The list holds 50 finds. This number can be changed.

## What the mockup proposes

Nothing below is decided.

### Place

- The finds are a sub-tab of the Collection tab, between the wall and the runeword workshop.
- The sub-tab carries the number of finds not looked at yet.
- A short message follows a scan that saw new finds.
- The block "Last finds" of the statistics of the Collection tab is renamed "Last additions". It only shows the new entries of the wall.

### List

- The finds are grouped by day. An arrow on the left folds a day. The older days are folded at the start.
- Four filters: all, new, to keep, less good or the same.
- A field searches in the name, the properties and the place.
- A field under the list sets the number of finds shown, from 1 to 200.

### Verdict

| Verdict | Meaning | Main button |
|---|---|---|
| New version | the item has properties that the owned copy does not have (Backlog task TASK-271) | none |
| Better | the item beats the other copies | the other copies go to the buffer |
| Never owned | no copy was known | the entry of the wall opens |
| Less good, or the same | a better or equal copy is owned | the item goes to the buffer |
| Gone | the item is no longer in the saves | the entry of the wall opens |
| Nothing to compare | a magic item, a rare item or a base | none |
| Useful to the workshop | a runeword can be made with this base | the runeword workshop opens |

- A message at the top of the right side gives the verdict first, then the reason.
- The item and the other copy stand side by side. A choice appears when there are several other copies.

## What the mockup leaves open

| Point | Question |
|---|---|
| The whole screen | What does the user want to change? To ask before any new drawing |
| Place | A sub-tab of the Collection tab, or of the Transfer tab? |
| Record | How are the finds kept on the disk? |
| Largest number of finds | Is 200 the right limit? |

The task lists the other open points.

## What is invented

The 50 finds, their dates, their owners and their values are examples. No page reads a save. The tabs of the header, the buttons of `start.html` and the action buttons of `finds.html` do nothing.

An item holds no date in a save. The date shown is the one of the first scan that sees the item.

## Files

| File | What it holds |
|---|---|
| `start.html`, `finds.html`, `messages.html` | the style, the markup and the behaviour of a page |
| `src/runtime.js` | the small script that fills the markup with the data and runs the clicks |
| `src/shots.sh` | the script of the screenshots. Run it from WSL |
| `shots/` | the screenshots |
| `img/` | the pictures, copied from `frontend/src/assets/` and `frontend/public/` |

The fonts and the textures come from the [shared base](../common/README.md). The mockup loses them if this folder moves.
