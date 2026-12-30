# Mockup of the Settings window

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/settings-window-mockup ':!doc/design/settings-window-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Settings window in the graphic base of mockup E. The review of the window produced it (Backlog task TASK-124). It is the model of the new layout of the Settings window (Backlog task TASK-130).

## What it shows

- **General tab**: the settings in groups on two columns, two fields marked "changed", and the foot that names the changes not saved.
- **Log tab**: the filters, the counts of errors and warnings, and the events with one error and one open detail.
- **Data tab**: the export, the import and the place of the files.
- **Import window** over the Data tab: the warning, and the question on the dated collections at the top.

## What is invented

The content is illustrative. The values of the settings, the events of the log, the zip file and its collections are examples. They do not come from a data folder.

The application behind the window is the Characters tab of mockup E.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-124. Backlog task TASK-130 applies them.

The mockup does not draw two things that the user asked for:

- The mockup shows no confirmation at closing.
- The mockup shows no "show more" control in the log.

The counts of the log are not buttons.

## Differences of the application

| Point | Mockup | Application |
|---|---|---|
| closing with changes not saved | not drawn | a question names the changes that will be lost |
| saves folder set when the application starts | not drawn | the field is greyed. A hint says that it cannot be changed here |
| events of the log | 200 | 200, then 200 more with each "Show more events", up to 1000. The button is under the oldest event |
| settings read again while the window is open | not drawn | a line above the buttons says that only the fields not changed were replaced. It names no field |
| thousandths of a second in the log | dimmed | in the colour of the time |
| import window | as high as the page | as high as its content, up to the page |
| frame and buttons | those of the mockup | the textures of the application |

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
