# Torcular vendor note

Source fork of [J-F-Liu/lopdf](https://github.com/J-F-Liu/lopdf), pinned at the
commit in Torcular's `refs.lock` (`rust/lopdf`), MIT. It is trimmed to the
object model, xref, streams and writer the syntax layer needs. Every local
change is recorded in `CHANGELOG.torcular.md`. Imported from `vendor/lopdf`.
The first refactor is to split the reader, xref and writer modules so
`torcular-write` can share the object model without pulling the reader.
