# No windows on the user's desktop

Never launch a program that opens a visible window on the user's desktop (prototype, measurement tool, non-headless browser) without asking first and waiting for the go-ahead.

**Why:** on 2026-12-23, during the overlay study (TASK-148), repeated WebView2 measurement windows took the keyboard while the user was playing in another program. The user wrote: « stop focus l'ihm je joue sur un autre programme ». A warning sentence in an earlier reply was not enough.

**How to apply:** prefer headless or windowless checks. When a visible window is unavoidable, ask through the question dialog, say how long it lasts, and build it so it cannot take the keyboard (non-focusable window; with `wry`, `with_focused(false)` on the webview too, since it focuses itself at creation by default). My interpretation: this covers any test that shows something on screen, not only the overlay.
