# Mockup of the About window and of the new version notice

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/about-window-mockup ':!doc/design/about-window-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the About window and of the new version notice in the graphic base of mockup E. The review of these screens produced it (Backlog task TASK-125). It is the model of their new layout (Backlog task TASK-128).

## What it shows

- the About window in three cases: a new version exists, the version is the latest, the latest version could not be checked;
- the notice of a new version under the header, with no window open;
- the header once the notice is ignored: only the dot on the About button stays;
- the buttons of the header.

## What is invented

The versions 1.6 and 1.7 are illustrative. The links of the window lead nowhere.

The application behind the window is the Characters tab of mockup E.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-125. Backlog task TASK-128 applies them.

The mockup drew two proposals for the header buttons. The application keeps the four buttons, each with a word under it. The single "Help" button with a menu is not kept.

## Differences in the application

The application follows this mockup, except on these points:

- The buttons have the stone plate of the application. The mockup is older than the textures.
- The header buttons are 52 px wide, not 58 px. So the French header stays on one line at 1440 px. In a window of 1270 px or less, they are 44 px wide.
- The header hides the name of the application at 1900 px or less. The mockup shows this name at 1440 px, but its header buttons have no words.
- The French label of the guide already says that it is in English. So its French hint only says « télécharge le guide ».

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
