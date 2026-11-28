# Track B1: parallel lines in full (do the two halves of a poetic line share grammar AND a field of meaning?)

**Status: run 2026-11-27, V FAILED (V0: prose joined 88.3% of content
tokens, bar 90%), so F1 to F4 are not read.** Result:
[`../results/B1-parallel-fields-2026-11-27.md`](../results/B1-parallel-fields-2026-11-27.md).
Pre-registered 2026-11-27. The owner accepted this design, its
three defaults included (the most specific domain as the field level, V1's bar
of 20 of 30, F4's cut at each verse's own 90th centile), on 2026-11-27. It was
merged before any byte of the SDBH data was fetched, and nothing in it was
written after looking at SDBH data: what was seen is listed below. A change
after the first fetch is a dated pre-run amendment below, written before the
first run, and none may change a bar, a cutoff, a seed or a claim.

Tier B track 1, numbered in this directory's own series (`B1`, `B2`, ...), so
it cannot collide with Carestead's in-product track numbers. Its registration,
code, run and result note all live here, under CC BY-SA 4.0. None of them is
copied into Carestead's product repository (Carestead's Tier B admission
ruling of 2026-11-16, firewall rule 3).

## The lens, and what came before

A lens from Carestead's lens catalog (2026-10-21): "Parallel lines: Which
lines of poetry restate, answer or sharpen the line before? Wrong if: proposed
parallel pairs share meaning fields and grammar no more than adjacent lines of
prose do."

Two in-product tracks tested parts of it, because no openly licensed
meaning-field classification was available:

* **Track 36 (parallel lines, passed 2026-10-21)** tested grammar and learned
  word pairs only: poetic halves share grammar (profile cosine 0.757 against
  0.664 for mismatched halves, p 0.0001). Prose pairs fired too.
* **Track 72 (meaning fields, passed 2026-10-22)** used Clear's
  `Proximity.tsv`, a near-neighbour list, not a field classification. Its F1
  to F3 passed (same-field words stand opposite in poetry 0.490 against 0.163
  per verse; poetry's lift 3.00 against prose 1.34). It could not see
  antonyms, classes or merisms (day and night, silver and gold, heaven and
  earth), which field theory puts in one field.

B1 is the lens at full strength: a real field classification (SDBH's lexical
domains), assigned per occurrence rather than per lemma, and the lens's own
"wrong if" read as a joint claim on grammar and fields together.

**What was seen before this was written.** SDBH's repository README at the
pinned commit (its licence, its credit line, its coverage claim of about 90%
of Old Testament words, and its encoding notes: `{S:BBBCCCVVVSSWWW}` Scripture
references counting words in even numbers, with words written together counted
separately). The repository's file listing and file sizes. Tracks 36 and 72's
registrations and result notes. No SDBH entry, domain code, domain name or
reference was read.

## The data

* **SDBH:** the UBS Dictionary of Biblical Hebrew, v0.9.4,
  `ubsicap/ubs-open-license` at commit
  `a15a96cfaa4ca18a6c0339016645ba1e534db3c8`, three files: `UBSHebrewDic`,
  `UBSHebrewDicLexicalDomains` and `UBSHebrewDicContextualDomains`
  (`-v0.9.4-en.JSON`). CC BY-SA 4.0. Each is pinned by the sha256 measured at
  the first fetch, recorded in [`../manifest.toml`](../manifest.toml) before
  the run, and passed through `pin::read_verified` on every read. Never
  committed.
* **TAHOT:** STEPBible's Translators Amalgamated Hebrew OT, the four files at
  STEPBible-Data commit `aca7d691414e00b0d669157d98bfd68195e64e1e` (CC BY
  4.0), read with `carestead_research::tahot`.
* **Code:** [`../../../code/carestead-research`](../../../code/carestead-research)
  (Apache-2.0): `kernel::v1` for every statistic, `rng::Rng` for every draw,
  `pin` for every input. The SDBH reader is new, written with the run code,
  and committed with it.

## The text and the units: track 36's, unchanged

* **Poetry:** Psalms (no titles), Proverbs, Job 3:2-42:6. **Prose:** Genesis
  to 2 Kings, without Ruth and without track 25's 15 embedded poems (Gen
  4:23-24, Gen 49:2-27, Exod 15:1-18, Num 21:27-30, Num 23:7-10, Num 23:18-24,
  Num 24:3-9, Num 24:15-24, Deut 32:1-43, Deut 33:2-29, Judg 5:2-31, 1 Sam
  2:1-10, 2 Sam 1:19-27, 2 Sam 22:2-51, 2 Sam 23:1-7).
* **The split:** each verse is cut once at its main divider into an A half and
  a B half. Prose: atnach (U+0591), the A half ending with the word that
  carries it. Poetry: oleh we-yored when the verse has one (ole U+05AB with
  merkha U+05A5 on the same word or the next; the A half ends with the merkha
  word), else atnach. A verse **splits cleanly** when it has exactly one main
  divider and both halves have a word. Only cleanly split verses are read.
* **Content tokens:** morphemes whose code is `N`, `A` or `V`. Grammar
  profiles are track 36's feature counts over all morphemes of a half; the
  grammatical similarity of two halves is their profile cosine.
* **Chapters** are the bootstrap unit. **Seed:** 20261127 for every draw.

Track 36's code for these is copied into B1's module, not re-derived, and a
test holds it to track 36's published verse counts (cleanly split verses per
group).

## Fields: from SDBH, per occurrence

* **The join.** Every SDBH sense lists the Scripture references of its
  occurrences, encoded to the word. A TAHOT content token takes the sense
  whose reference names its verse and word position; the reader maps SDBH's
  even word numbers and separately counted joined words to TAHOT's
  `#word.morpheme` ids by one fixed rule, written with the code and printed in
  the report.
* **Verses the join cannot key.** Where one English verse is built from two
  Hebrew verses, TAHOT restarts its word numbers in the second, so two tokens
  share an id (`Rows::check_unique` refuses them) and a word position cannot
  name one word. Every such verse is left out of every statistic, grammar
  included, and listed with its count in D5. In the prose books these include
  Num 26:1, 1 Sam 20:42, 1 Kgs 18:33, 20:2, 22:22 and 22:43; the run finds and
  prints the full list from the ids themselves.
* **A token's fields** are the lexical domains of its sense. **The registered
  level is the most specific domain the sense lists.** If domain codes are
  hierarchical, each coarser level is a switch: printed, deciding nothing.
  Contextual domains are printed only (D3).
* **A token with no SDBH sense** (SDBH covers about 90% of words, and some
  references may not join) has no field. It is left out of the field score
  and counted (V0).
* **The score.** For verse v's A half and verse w's B half, `f(v, w)` is the
  number of pairs (a in A of v, b in B of w) of content tokens that share at
  least one field, where a and b are not the same lemma.

## Nulls: track 36's

* **Mismatched halves.** v's A half with the B half of a donor: a cleanly
  split verse of the same book and group, from another chapter, whose B half
  has the same number of TAHOT words, the window widening by one word until
  the pool holds at least 5. One donor per verse per replicate, 9,999
  replicates. A verse's expected score is its mean donor score.
* **Random draws, in order,** from one `Rng` seeded 20261127: the V2 placebo
  donors (poetry, then prose, in text order); the 9,999 replicates (poetry's
  verses, then prose's, each replicate); then each bootstrap below, in the
  order listed, 9,999 replicates each.

For a statistic `T` and its null, `p = (1 + #{null >= T}) / 10,000`; for a
bootstrap, `p = (1 + #{replicates on the wrong side}) / 10,000`. Every p in
F1 to F4 is Holm-adjusted across the four (`kernel::v1::holm`) before it is
compared with 0.001.

## V: validation, read first. If any part fails, F1 to F4 are not read.

* **V0 (the join holds).** At least 90% of poetry's content tokens, and at
  least 90% of prose's, join to an SDBH sense. Below that the fields are not
  the text's.
* **V1 (the resource sees poets' fields).** Of track 36's 30 classic word
  pairs (Dahood, *Ras Shamra Parallels*; Avishur, *Stylistic Studies of
  Word-Pairs*; as gathered by Watson, *Classical Hebrew Poetry*, 1984, ch. 6,
  and Berlin, *The Dynamics of Biblical Parallelism*, 1985), at least 20
  share a field, where a pair shares one when any sense of one word and any
  sense of the other share a lexical domain at the registered level. All 30
  count here, opposites, classes and names included, because a field
  classification should hold them where track 72's near-neighbour list could
  not. The pairs are track 36's, by its numbers and Strong's numbers, copied
  into the code before the run.
* **V2 (the placebo).** Placebo donors stand in for poetry's real B halves and
  are scored against the same replicates; the placebo's unadjusted p must be
  at least 0.001.

## The claims, each read on its own

* **F1 (fields stand opposite).** Poetry's mean real `f(v, v)` exceeds the
  mismatched-halves null.
* **F2 (more than prose).** A group's field lift is its summed real score over
  its summed expected score. Poetry's lift exceeds prose's: chapter bootstrap,
  each replicate resampling each group's chapters with replacement to its own
  count.
* **F3 (more than the next line).** Within poetry, over verses whose next
  verse in the chapter also splits cleanly, the summed `f(v, v)` exceeds the
  summed `f(v, v+1)`: chapter bootstrap of the summed difference (wrong side:
  at or below 0).
* **F4 (the lens's "wrong if", grammar and fields together).** A verse is
  **parallel** when its real grammatical similarity exceeds the 90th centile
  of its own donor similarities AND its real field score exceeds the 90th
  centile of its own donor field scores. A group's parallel share is the
  share of its verses that are parallel. Poetry's parallel share exceeds the
  share among prose's adjacent lines (A of v with B of v+1, v+1 in the same
  chapter, both splitting cleanly, with donors drawn the same way): chapter
  bootstrap of the difference. This is the lens as stated.

**Reading a failure.** A claim that misses its bar is **not shown**, and
nothing more: a Holm-adjusted p above 0.001 is not evidence for the opposite.
The lens's "wrong if" is recorded as **holding** only when V passes and
poetry's parallel share is at or below the prose adjacent-line share (F4's
difference at or below 0). When F4's difference is above 0 but misses the bar,
the result is "not shown, wrong-if not shown either".

## Descriptive (decides nothing)

* D1: each of the 30 classic pairs, the domains each word's senses list, and
  whether the pair shares one.
* D2: the switches: F1, F2 and F4's statistics at each coarser domain level,
  and with a lemma-level field assignment (every sense of the lemma) instead
  of per-occurrence.
* D3: F1 and F2 on contextual domains instead of lexical ones.
* D4: per poetic book: verses, mean real field score, expected, lift, parallel
  share.
* D5: V0's join, by group and by book; the tokens left without a field; and
  the verses left out because their ids collide.
* D6: the 20 field pairs firing most often across poetry's real halves, by
  domain, with each pair's lemma Strong's numbers. No SDBH definition or
  gloss text is reproduced, only domain names and counts.
* D7: F1 to F3 beside track 72's published figures, to show whether a field
  classification and a near-neighbour list agree.

## What this track cannot show

* **The kind of answer.** Restating, answering and sharpening are not told
  apart; synonymous and antithetic lines count alike.
* **Who classified.** SDBH's domains are one team's analysis. A pass says
  the poets' paired words fall in the same SDBH domains; it does not say a
  first hearer sorted them so.
* **The colon.** As in track 36, a half is a verse cut at its main divider,
  not a colon.
* **Fixed pairs against fields.** A shared field may be a learned fixed pair;
  the two are not told apart.

## Output

A result note in this directory, CC BY-SA 4.0, crediting the inputs as the
manifest names them: "UBS Dictionary of Biblical Hebrew © United Bible
Societies, 2023. Adapted from Semantic Dictionary of Biblical Hebrew ©
2000-2023 United Bible Societies", licensed CC BY-SA 4.0, and STEPBible's
TAHOT, CC BY 4.0. It quotes aggregates, domain names and Strong's numbers,
never SDBH's definitions, glosses or footnotes, and never the modern
translations SDBH cites.

## Pre-run amendment 1 (2026-11-27, after the first fetch, before the first run)

Written after reading SDBH's structure and before any statistic of this track
was computed. It changes no bar, cutoff, seed or claim. What was read, and
only this: the JSON field names; the shape of every reference (all 291,411
are 14 digits `BBBCCCVVVSSWWW`, with a note marker (`{N:...}`, once `!{N:...}`) after 2,814 of
them, the segment `SS` is `00` in every one, and `WWW` is even in every one);
the length of every domain code; which list each code is in; and the entries
and domains of the references in four verses (Gen 1:1, Ps 1:1, Ps 3:1, Ps
3:2), read beside their TAHOT words to find the numbering. No join rate, field
score or pair was computed.

1. **The join rule.** SDBH numbers Scripture in the Hebrew versification (Ps
   3:1 is the title) and its books in TAHOT's canonical order (`001` Genesis,
   `019` Psalms). Within a Hebrew verse, SDBH counts every prefix (conjunction,
   preposition, article) and every stem as one word, and does not count a
   suffix (pronoun, directional or paragogic): in Gen 1:1 `בְּ` is 2,
   `רֵאשִׁית` 4, `הַ` 12 and `שָּׁמַיִם` 14; in Ps 3:2 `צָרָי` is 8 and the
   next word 10. So the rule, fixed here: take a Hebrew verse's main TAHOT
   words (TAHOT's `L`/`Q` rows, else its `R` rows, as track 36 read them) in
   word order, read each word's morphology codes in order, skip every code
   beginning `S`, and number the rest 1, 2, 3 ... through the verse; the
   morpheme numbered k joins the SDBH sense whose reference is this book,
   Hebrew chapter and verse, and word `2k` (the note marker is ignored). A
   position two senses both name gives the token the union of their fields.
   The join is by position only, as registered; whether the joined entry's
   Strong's numbers include the token's is printed in D5, deciding nothing.
2. **A field is a sense's `LEXDomains` `DomainCode`, at its full length.**
   Codes are hierarchical in three-digit steps (lengths 3 to 15), so the
   registered level is each listed code as written, and the coarser switches
   in D2 cut every code to at most 3, 6, 9 and 12 digits. A listed domain's
   `DomainSourceCode` (5,428 of them, the domain a sense was derived from) is
   not a field; adding it is one more D2 switch.
3. **D3 cannot be computed.** No sense in v0.9.4 carries a contextual domain
   (`CONMeanings` and `LEXCoreDomains` are empty in every entry, and the
   contextual list's entries are empty), so D3 is reported as not available.
4. **The 90th centile** of a verse's donor values is `kernel::v1::quantile`
   at 0.9 over its 9,999 donor draws, with repeats (type 7), and "exceeds" is
   strictly greater. A prose adjacent line (A of v, B of v+1) is judged
   against verse v's donor draws, which are the same mismatched-halves draws
   for A of v.
5. **The same donor serves both measures.** Each replicate draws one donor per
   verse, and that donor's B half gives both the grammar and the field score,
   so F1 and F4 read one null. The D2 switches replay the same draws (the same
   seed and pools) under the switched fields.
6. **Bootstrap units.** A group's chapters are those holding at least one of
   its cleanly split verses that is not left out. A chapter with no pair a
   claim reads contributes zero to both sums. A replicate whose statistic is
   not defined (an empty denominator) counts as on the wrong side.
7. **Lemmas and V1.** A token's lemma is track 36's, its base Strong's
   number. An SDBH entry matches a Strong's number when one of its
   `StrongCodes`, cut to `H` and four digits, equals it (`H0835b` is
   `H0835`); `A` codes are Aramaic and match nothing. V1 reads every sense of
   every matching entry.
