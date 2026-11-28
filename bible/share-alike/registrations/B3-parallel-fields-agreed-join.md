# Track B3: parallel fields with an agreed join and a coverage bar, on held-out books

**Status: run 2026-11-27, V FAILED (V0': poetry's agreed join was 72.4% of
content tokens, bar 75%), so F1 to F4 are not read.** Result:
[`../results/B3-parallel-fields-agreed-join-2026-11-27.md`](../results/B3-parallel-fields-agreed-join-2026-11-27.md).
Pre-registered 2026-11-27 (owner accepted defaults); the text below is the registration as merged, true when written, before any held-out byte was read.
No byte of the held-out books' TAHOT or SDBH data has been read. After the
merge, a change is a dated pre-run amendment, written before the first run,
and none may change a bar, a cutoff, a seed or a claim.

Tier B track 3. Its registration, code, run and result note live in this
repository only (Carestead's Tier B admission ruling, firewall rule 3).

## Why this track

[B1](B1-parallel-fields.md) failed validation on coverage: prose joined 88.3%
of its content tokens to SDBH, under the 90% bar
([result](https://github.com/Carestead-Co/research/pull/6)). It also printed
a second weakness, deciding nothing: of the tokens it joined by position, only
85% to 94% per book joined an entry listing the token's own Strong's number.
So a position alone sometimes names a different word in SDBH than in TAHOT.

B3 is B1's full design (prose included, the lens's "wrong if" as stated) with
both repaired: a token joins only when position AND Strong's number agree,
and the coverage bar is written for that join. Like [B2](B2-parallel-fields-held-out-poetry.md),
it reads only books B1 never read, because B1's report already printed every
claim's statistic on its own books.

**What was seen before this was written.** Everything in B1, including its
printed statistics and, by book, its position-join rate (85.1% to 93.5%) and
its Strong's agreement among joined tokens (85.2% to 94.2%). **The coverage
bar below was therefore set knowing how SDBH covered B1's books.** It was not
set knowing how it covers B3's: no TAHOT row of a held-out book was parsed and
no SDBH reference to one was counted.

## The data and the code

As B1, plus TAHOT's Jos-Est and Isa-Mal files for the held-out books.
`code/carestead-research`, B1's module.

## Text and units

* **Poetry:** the Song of Songs and Lamentations (B2's, prose accent system,
  split at atnach).
* **Prose:** Ruth, 1 and 2 Chronicles, Ezra, Nehemiah and Esther, every verse
  but those holding any Aramaic morpheme (TAHOT language letter `A`): SDBH is
  admitted for Hebrew only, and less the verses of the two passages that
  reproduce a psalm:
  1 Chr 16:8-36 (Psalms 105:1-15, 96 and 106:1, 47-48) and 2 Chr 6:41-42
  (Psalm 132:8-10). Track 25's list names no poem in these books, so this is
  the rule for them: a passage reproducing a psalm is poetry, and is left out
  of prose (it is not added to poetry either). Split at atnach.
* B1's grammar profiles, content tokens, score, colliding-id exclusions,
  pools and bootstrap unit, unchanged.
* **Seed:** 20261129. **Draws, in order:** as B1 (placebo donors poetry then
  prose; 9,999 replicates; then the F2, F3 and F4 bootstraps).

## The join rule, stated in full

This is B1's pre-run amendment 1, items 1 and 7, restated so this track
stands on its own text. SDBH numbers Scripture in the Hebrew versification,
and its books in canonical order (`001` Genesis). A reference is
`BBBCCCVVVSSWWW` with an even word number `WWW`; any note marker after the 14
digits is ignored. Take a Hebrew verse's main TAHOT words (its `L` and `Q`
rows, else its `R` rows) in TAHOT word order, across English verse
boundaries. Read each word's morphology codes in order, after the language
letter, split on `/`, with an empty code (the `//` of a two-word Qere)
dropped. Skip every code beginning `S` (pronoun, directional and paragogic
suffixes), and number the rest 1, 2, 3 and on through the Hebrew verse. A
maqqef-joined word is its own TAHOT row and is numbered like any other. The
morpheme numbered k names the SDBH senses whose reference is its book, Hebrew
chapter and verse, and word `2k`. A Strong's number "agrees" with an entry
when one of the entry's `StrongCodes`, cut to `H` and four digits (`H0835b`
is `H0835`), equals the token's base Strong's number; `A` codes match
nothing.

## The join (the change from B1)

A content token joins when the position rule below names a sense AND that
sense's entry agrees with the token's Strong's number, as defined below. A position that names several
senses keeps those whose entry agrees. A token with no agreeing sense has no
field. Everything else about fields is B1's.

## V: validation, read first. If any part fails, F1 to F4 are not read.

* **V0' (the agreed join holds, and holds alike):** at least 75% of poetry's
  content tokens, and at least 75% of prose's, join by the agreed rule, AND
  the two groups' rates differ by at most 10 percentage points. The second
  half is the point of the gate: a poetry-against-prose comparison is biased
  when one group's words are fielded much more often than the other's.
* **V1:** at least 20 of the 30 classic pairs share a field (B1's; known to
  hold, 22).
* **V2:** poetry's placebo p is at least 0.001.

## The claims: B1's, unchanged

F1 (fields stand opposite), F2 (poetry's field lift exceeds prose's), F3
(more than the next line) and F4 (a verse is parallel on both measures above
its own 90th centiles; poetry's parallel share exceeds prose's adjacent-line
share) are B1's, word for word, on B3's groups. Holm across the four, each
strictly below 0.001. A miss is **not shown**. The lens's "wrong if" is
recorded as **holding** only when V passes and F4's difference is at or
below 0.

## Descriptive (decides nothing)

* D1: by book, the position join, the agreed join, and the tokens the
  agreement removed.
* D2: B1's switches (coarser levels, lemma level), and F1 to F4 under B1's
  position-only join, so the effect of the agreement is visible.
* D3: per book: verses, mean real and expected field score, lift, parallel
  share.
* D4: B3 beside B1's printed figures.

## What this track cannot show

B1's list, and: **the bar is informed.** 75% was chosen after B1's numbers
were seen, so a pass of V0' says SDBH's agreed coverage of these books meets
a bar set with B1's books in view, not a bar set blind. **Different prose.**
Chronicles to Esther is late prose with long genealogies and lists, unlike
the Torah and Former Prophets; a poetry-prose gap here is not B1's gap.
**Small poetry.** About 270 poetic verses.

## Output

A result note in [`../results/`](../results/), CC BY-SA 4.0, with B1's
credit lines. Aggregates, domain names and Strong's numbers only.
