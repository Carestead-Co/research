# Track B3: parallel fields with an agreed join and a coverage bar, on held-out books

**Status: pre-registered 2026-11-27.** The owner accepted this design and its defaults on 2026-11-27; merging it is the registration.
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
  admitted for Hebrew only. Split at atnach. Their embedded poems, if any, are
  not removed: track 25's list names none in these books, and none is added
  after the fact.
* B1's grammar profiles, content tokens, score, colliding-id exclusions,
  pools and bootstrap unit, unchanged.
* **Seed:** 20261129. **Draws, in order:** as B1 (placebo donors poetry then
  prose; 9,999 replicates; then the F2, F3 and F4 bootstraps).

## The join (the change from B1)

A content token joins when B1's position rule (B1 amendment 1, item 1) names
a sense AND that sense's entry lists the token's base Strong's number (cut to
`H` and four digits, B1 amendment 1, item 7). A position that names several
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
