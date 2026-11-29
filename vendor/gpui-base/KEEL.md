# gpui-base 0.11.0, as Keel uses it

A copy of the published crate (`cargo` registry, version 0.11.0) with a few
additions Keel needs. Most changes are marked `KEEL:` in the code:

- `input/editor/search.rs`: `SearchOptions` (case, whole word, regex),
  `InputBaseState::set_search_query_with`, `SearchMatcher::update_query_with`,
  `pattern_error`, `replacement_for` (`$1` in replacements); the replace
  functions use it.
- `input/base/state.rs`:
  - `selected_ranges`, `set_selected_ranges`, `visible_buffer_lines`,
    `gutter_width`;
  - the caret that glides (`set_smooth_caret`, `glide_caret`), drawn in
    `input/base/element.rs`. Since 0.11 the carets come already moved by
    the scroll, so the glide works on them as they are;
  - the Emacs keys of every Mac text field: Ctrl+K, D, H, B, F;
  - Copy and Cut with nothing selected take the whole line
    (`whole_line_at_cursor`, `WHOLE_LINE`), and Paste puts it above the
    cursor's line. In 0.10 this runs before the new hand-over of an empty
    Copy to the window's text selection.
- `input/mod.rs`: re-exports `SearchOptions`.

Since 0.11 the published crate has its own folds from code
(`fold_candidates`, `set_folded`, `fold_all`, `unfold_all`,
`fold_at_level`), so Keel's `set_folded_at_line`, `unfold_all` and
`DisplayMap::fold_candidates` went.

To move to a new version: take the differences between this copy and the
published version it came from (`diff -ruN` against the registry's copy,
leaving out `Cargo.lock`), apply them to the new version with `patch -p2`,
redo by hand what does not apply, and run Keel's tests.
