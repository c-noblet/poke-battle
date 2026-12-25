# Draws are committed, not recomputed

A battle of the day could be derived from its date (seeded random generator) at each build. We instead draw once, write `draws/YYYY-MM-DD.json`, commit it, and never rewrite it.

A seeded draw changes as soon as an input changes: a sprite added or renamed, a roster fixed, a new `rand` version. The history would silently rewrite itself, including the picture people already saw or embedded. A committed file holds everything needed to render, so only the rendering code can change how a past battle looks.

Consequences: the publish workflow needs write access to `master`, and a mistake in a past draw (a wrong roster) stays unless someone edits the file by hand. Removing or renaming a sprite that a draw uses breaks the build.
