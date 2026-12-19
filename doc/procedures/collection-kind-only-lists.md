# Keeping the lists of what only exists in one kind of game

[← Index](../../llm.md)

Manual procedure. It keeps the catalogues of the collection of the Expansion and of Reign of the Warlock right after a game patch.

**Why it is manual**: the game tables do not tell which uniques, set items or runewords only exist in one kind of game (their column `version` is 100 for both kinds of game). The application reads this from two lists kept by hand. The rule is in [business-rules.md](../functional/business-rules.md#one-catalogue-per-kind-of-game), its code in [rules-implementation.md](../technical/rules-implementation.md#one-catalogue-per-kind-of-game).

**When to follow it**: after every patch that changes `uniqueitems.txt`, `setitems.txt`, `runes.txt` or `item-names.json` / `item-runes.json`, as part of [Updating the game data after a D2R patch](game-data-update.md).

## The files

Both files are in `backend/crates/d2r-core/donnees/collection/`, embedded in the binary: a change only takes effect in the next build.

| File | What it names | Catalogue that leaves it out |
|---|---|---|
| `reign-of-the-warlock-only.txt` | what only exists in Reign of the Warlock: the uniques of the Warlock, the uniques on a Colossal Jewel, the latent and renewed sunder charms, the sets Bane's Garments and Horazon's Splendor, five runewords | the Expansion |
| `expansion-only.txt` | what only exists in the Expansion: the six original sunder charms | Reign of the Warlock |

Both catalogues start from everything the game tables count. The original sunder charms (`unique:401` to `unique:406`) and the renewed ones (`unique:427`, `unique:433` to `unique:437`) all have `disableChronicle` set (the game leaves them out of its Chronicle) and a charm base, so the tables keep both; only the lists tell which kind of game each one belongs to.

Both files have the same format:

| Line | Meaning |
|---|---|
| empty | ignored |
| starting with `#` | a comment, ignored |
| `<key> <English name>` | an entry the collections of the other kind of game do not count |

The key is the key of the entry in the catalogue of the collection:

| Entry | Key | Example |
|---|---|---|
| a unique | `unique:<*ID>`: the column `*ID` of `uniqueitems.txt` | `unique:412 Dreadfang` |
| a set item | `set:<*ID>`: the column `*ID` of `setitems.txt` | `set:132 Bane's Oathmaker` |
| a rune | `rune:<code>` | `rune:r33 Zod Rune` |
| a runeword | `runeword:<English name in lower case, without accents>` | `runeword:coven Coven` |

The name is the English name the game shows (the `enUS` text of the strings), not the `index` of the table: unique 419 is `Hellwarden's Will`, not `Unique Warlock Helm`, and unique 426 is `Latent Cold Rupture`, not `PreCrafted Cold Rupture`. It guards against an identifier that moved to another row.

## Steps

1. **List the new rows** of the patch: the rows of `uniqueitems.txt`, `setitems.txt` and `runes.txt` that the comparison of the tables shows as added ([Comparing a new table with the embedded one](game-data-update.md#comparing-a-new-table-with-the-embedded-one)). Keep only those the collection counts (see [What the collection counts](../functional/business-rules.md#what-the-collection-counts)).
2. **Gather the clues** for each new row. None is a proof on its own:

   | Clue | Where to look |
   |---|---|
   | a separator row of the table that names Reign of the Warlock content (`Warlock Class Pack`) | `uniqueitems.txt` |
   | a base item of the Warlock (grimoire, burnt text: item type `grim`) | `code` or `item` of the row, `type` of the base in `armor.txt` |
   | a base item that only exists in Reign of the Warlock (Colossal Jewel, `cjw`) | `code` of the row; the bases already listed tell which ones |
   | a Warlock skill granted (`war` in the class column of `skills.txt`) | the properties of the row |
   | a name string added after the Warlock's | the `id` of the name in `item-names.json` or `item-runes.json` |
   | a new version of an item that already exists, which replaces it in Reign of the Warlock (as the latent and renewed sunder charms replace the original ones) | the `index` and the properties of the row, the patch notes |
   | the patch notes of the game | the game's publisher |

3. **Ask the user** which new rows only exist in Reign of the Warlock, and which existing rows they replace, which then only exist in the Expansion: give the rows with their clues, and keep apart the rows whose clues are weak. Never add a line the user has not approved.
4. **Edit the files**: one line per approved entry, in the file of its kind of game, in the section of its category, with a comment line when it starts a new group.
5. **Check the rows already listed**: when a patch renumbers rows, the test of step 6 names the lines that no longer match. Fix each key by the name of its entry, never the name by the key.
6. **Run the tests** of the catalogue ([Running the tests](game-data-update.md#running-the-tests)):

   ```bash
   cd backend && cargo.exe test -p d2r-core collection_catalogue
   ```

   | Test | File (`backend/crates/d2r-core/src/`) | Fails when |
   |---|---|---|
   | `the_embedded_lists_are_valid` | `collection_catalogue/kind_only_list.rs` | a line of either list has no name, a key the catalogue of the tables does not hold, a name that is not the English name of its entry, or a key listed twice (the message gives the line number); or a key is in both lists |
   | `the_catalogue_of_each_kind_of_game_leaves_out_the_list_of_the_other_kind` | `collection_catalogue/tests.rs` | an entry it checks moved from one list to the other, or left them |
   | `the_catalogue_of_the_expansion_counts_…` | `collection_catalogue/tests.rs` | the number of entries of the Expansion changed: rename the test with the new counts and update them |
   | `the_catalogue_of_reign_of_the_warlock_counts_…` | `collection_catalogue/tests.rs` | the number of entries of Reign of the Warlock changed: the same |

7. **Update the documents**: the tables "What the list of Reign of the Warlock holds" and "What the list of the Expansion holds" and the counts of [business-rules.md](../functional/business-rules.md#one-catalogue-per-kind-of-game), and the counts of [functional-specification.md](../functional/functional-specification.md#420-collection).

## Pitfalls

- **Never ship with `the_embedded_lists_are_valid` red**: the application reads a list the first time it needs the catalogue of the other kind of game, and stops on a wrong list.
- **A row removed from the tables** makes its line fail as an unknown key: remove the line.
- **The runes**: all 33 exist in both kinds of game. A new rune would need the same question.
- **The quest items**: a unique or a set item whose base is a quest item (column `quest` not 0) is in no catalogue; listing it makes its line fail as an unknown key.
- **A find already recorded** under a key a list now leaves out stays in the collection files and is no longer counted: nothing to migrate.

## Checklist

- [ ] New rows of the patch listed, with their clues
- [ ] The user approved each new line, and the kind of game it goes to
- [ ] Files edited; the lines already listed still match
- [ ] Tests of `collection_catalogue` green, counts renamed
- [ ] `business-rules.md` and `functional-specification.md` updated
