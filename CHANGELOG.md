# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow semver; a
change that moves words for the same list and seed counts as breaking.

## 3.5.0 - 2026-12-03

### Added

- `--shine-pick N`: each build lights N placed words, chosen by the seed (a daily seed, daily
  new shining words); replaces the list's `shine`. `--shine-pool top|all`: from the 3N heaviest
  words (default) or all. Action inputs `shine-pick` and `shine-pool`. **Library:**
  `Cloud::pick`.

### Changed

- Dependencies: filmstrip v0.5.1, anyhow, clap, toml, cookie 0.18.3 (private cookie nonces could
  repeat after a fork; wordcloud sends no cookies, but the HTTP client carries the crate). The
  MP4, SVG and PNG are byte-identical; a GIF differs in a few pixels of its moving frames
  (rounding), its last frame is identical.

## 3.4.1 - 2026-12-03

### Changed

- Releases ship a Linux binary only (x86_64). On other runners the action builds from source.
  3.4.0 was tagged but never released (no macOS runner was free).

## 3.4.0 - 2026-12-03

### Added

- Shiny words: `--hdr [SCALE]` writes `<stem>.jpg` and `<stem>-dark.jpg` as Ultra HDR JPEGs
  whose gain map lights the words with `shine` (0 to 1, per tier or per word) on HDR displays.
  `--hdr-boost X` sets the peak (default 4), `--shine-colour NAME` lights every word in a
  colour. Action inputs `hdr`, `hdr-boost` and `shine-colour`.
- **Library:** `Cloud::hdr` and `Source::shine` (feature `hdr`, on by default), via
  [shine](https://github.com/mborejdo/shine) v0.1.0. `Tier`, `Entry` and `TierWord::Rich` gain
  a `shine` field; a value written out field by field needs it. `Word` is unchanged.

### Changed

- Without `--hdr` the SVG and PNG output is byte-identical to 3.3.0.

## 3.3.0 - 2026-11-22

### Added

- `--once`: the GIF plays once and rests on the finished cloud (no NETSCAPE2.0 loop block). An
  MP4 loops only if its player does.
- `--delay S`: the empty canvas stays `S` seconds before the first word [default: 0].
- Action inputs `once` and `delay`. **Library:** `Motion::once` and `Motion::delay`; a `Motion`
  written out field by field needs them, or `..Motion::default()`.

### Changed

- filmstrip v0.4.0. Without the new flags the GIF and MP4 are byte-identical to 3.2.0.

### Fixed

- `--help` shows the default of `--seconds` and `--hold` once (it was written twice).

## 3.2.0 - 2026-11-22

### Added

- `--gif` and `--mp4`: the cloud builds up word by word and holds, as `<stem>.gif` and
  `<stem>.mp4` next to the SVG, dark variants on `#0d1117`. `--fps`, `--seconds`, `--hold`.
  Action inputs `gif` and `mp4`. **Library:** `Cloud::gif`, `Cloud::mp4`, `Motion`, behind the
  default `animate` feature.
- Action input `font`. **Library:** `read_font`.

### Changed

- A font that does not load says so: `font: read <path>: ...`, `font: <path>: not a
  TrueType/OpenType font`.
- `rust-version` is 1.92 (filmstrip's floor).

Layouts do not move: the same list and seed give byte-identical SVG and PNG.

### Fixed

- An empty `WORDCLOUD_EMBED_API_KEY` no longer hides `CLOUD_EMBED_API_KEY`.
- **Library:** `Source::lint` findings follow the message style: `duplicate word "x"; also "y"`,
  `colour: expected a [colours] name or #rrggbb, got "x"; first used by "y"`, `[semantic]: ...`.

## 3.1.0 - 2026-11-22

### Changed

- `--scorer` is now `--backend`, the same name as `[semantic] backend`; `--scorer` still works.
- Word list keys are kebab-case and British: `[colours]`, `[colours-dark]`, `colour`,
  `term-boost`, `term-cap`, `mention-boost`, `mention-cap`, `new-weight`, `new-colour`,
  `github-boost`, `github-cap`. The old names are still read; a 3.0 binary ignores the new
  ones.
- The embed API key comes from `WORDCLOUD_EMBED_API_KEY`, else from `CLOUD_EMBED_API_KEY`.
- A failure prints one line, `wordcloud: <reason>`, and exits 2 (was a debug report and exit 1).
- Written files print as `<path>  <N> KB` (was `ok  <path>`); the summary lines lose their indent.
- Messages for a bad value name it: `shape: expected rect, ellipse, circle or an image file, got
  "x"`.
- `--help` has examples, exit codes and value names (`--width PX`, `--seed N`), and no colour.
- **Library:** `Rgb`, `Shape` and `Backend` parse with the new `ParseError` instead of
  `anyhow::Error`; `?` into `anyhow::Result` works as before.

Layouts do not move: the same list and seed give byte-identical SVG and PNG.

## 3.0.1 - 2026-11-17

### Fixed

- Vertical words no longer frame the cloud at the left and right edge: they go right after the
  heaviest word, and only words up to 40% of the canvas height turn vertical. Layouts with
  `vertical` move.

## 3.0.0 - 2026-11-17

### Added

- `variants` on a word: `{ text = "Linux", variants = ["Debian", "Ubuntu", "Alpine"] }`. `fill`
  copies take the variants in turn, then the word, so gaps show related words. Variants fold
  terms like `related`.

### Changed

- **Breaking (library):** new public field `Word::variants`; `Word` literals add
  `variants: vec![]`. Lists without variants lay out as before.

## 2.0.2 - 2026-11-16

### Fixed

- `fill`: a copy keeps away from its word and all its other copies (not only the last one), and
  is at most 70% of the word's size (it could be a twin). Layouts with `fill` move, others don't.

## 2.0.1 - 2026-11-16

### Fixed

- macOS binary built on macOS 15, since GitHub retired the macOS 14 runner and 2.0.0 shipped no
  binaries. Crate unchanged.

## 2.0.0 - 2026-11-16

### Added

- Any image as the shape: `--shape star.png` or `[style] shape = "star.png"` (relative to the
  list), with `--invert` and `[style] invert`. `--mask` and `--mask-invert` stay as aliases.
- `MaskImage::open` (built-in name or image file) and `MaskImage::from_bytes` (image in memory).

### Changed

- `fill` copies a light word up to four times (was once), down to `min_size`, so a shape fills
  into its corners. Layouts with `fill` move, others don't.
- `Source::lint` no longer reports an unknown shape: a name that isn't built in is an image
  file, checked when opened.
- One wording for CLI help and errors (`read <file>`, `unknown shape ...`).
- Layout code cleaned up; CI lints and tests without default features.

### Fixed

- `--no-default-features --features cli` compiles again: the binary needs `http` too and is
  skipped without it. The library builds as before.
- `Cloud::svg` escapes background and fill colours, so a colour with a quote no longer breaks
  the SVG. `#rrggbb` is written as before.

## 1.1.1 - 2026-11-04

### Changed

- Repo toolchain Rust 1.99.1 (was 1.98.1); the crate still builds on `rust-version` 1.88+.
- `toml_writer` 1.2.0. No layout changes.

## 1.1.0 - 2026-11-03

### Added

- `Shape` (`rect`, `ellipse`, `circle`) and `MaskImage::from_shape`, which can't fail.
- `Backend` (`offline`, `embed`) for the semantic step.
- `Rgb`, a parsed `#rrggbb` colour.
- `Source` implements `FromStr`: a word list from a string.
- `Options` implements `Default`.
- `--fill`, `[style] fill = true`, `Options::fill`: fill the canvas edge to edge. A vertical word
  with no room goes horizontal, then copies of the lighter half (one each, never larger than the
  word) fill the gaps, centre first, away from the original. Made for wide `rect` banners like
  1600x600. Off by default, so layouts are unchanged without it.
- `Placed::copy` marks a fill copy; `Cloud::placed` lists copies after the words.
- `Source::lint` also reports colours that are neither a `[colors]` entry nor `#rrggbb`, an
  unknown `[style] shape` and an unknown `[semantic] backend`.
- `--help` text for `--width`, `--height`, `--seed`, `--mask-invert`.
- Docs on every public item, examples run as tests.

### Changed

- `Cargo.toml` version is `1.0.0`, matching the released tag (it said `0.1.0`, so
  `wordcloud --version` was wrong). The release workflow refuses a mismatched tag.
- `Options` and `Style` have a new `fill` field; struct literals without `..` need it.
- `--shape` and `--scorer` parse into `Shape` and `Backend`. Same values, same error otherwise.
- Strict lints (clippy `pedantic`, `nursery`, `cargo`; no `unwrap`/`expect`/`println!` outside
  tests and the CLI), `cargo deny`, rustdoc with warnings denied, all in CI.

Layouts are byte-identical to 1.0.0: same list and seed, same SVG and PNG.

## 1.0.0 - 2026-11-03

First release: the `wordcloud` crate, CLI and GitHub Action.
