# artifact/artifact_office_edit

Change a kept office file (xlsx, docx, pptx and their kin) in the office engine, the way a second person editing
it would. A person with the file open sees each change land as it is made, at a cursor that carries your name, and
the file is saved under its own number when the changes are done. Use it for any change to an office file. While
the file is open in someone's window, `artifact/artifact_replace_attachment` is refused for it, so their next save
cannot undo the change and your bytes cannot undo theirs.

## Arguments

- `documentId` (required): the document's `id`.
- `attachmentId` (required): the office file's `id`, from `artifact/artifact_attachments`.
- `actorName` (required): the name shown beside your cursor, such as the name of the work you do.
- `steps` (required): the changes, 1 to 200, made in order. Each is one of:
  - `{"kind": "cells", "sheet": "<sheet name>", "at": "B2", "rows": [["<B2>", "<C2>"], ["<B3>", null]]}`: a
    spreadsheet's cells filled from `at` rightward and downward. A value goes in as if typed, so `=SUM(B2:B9)` is a
    formula. `""` clears the cell and `null` leaves it alone. Leave `sheet` out to use the sheet the cursor is on.
    `at` is a plain cell such as `B2`, never `Sheet1.B2` or `$B$2`. At most 10,000 cells in one call.
  - `{"kind": "replace", "find": "<text>", "with": "<new text>", "all": false}`: the text is searched from the
    start of the file, matching case, and typed over where it is found: the first occurrence, or every one with
    `"all": true`. A `"\n"` in `with` is a new paragraph. An empty `with` deletes the text. With `all`, `with`
    must not contain `find`.
  - `{"kind": "part", "number": 2}`: the cursor moves to the second sheet or slide.
  - `{"kind": "uno", "command": ".uno:Bold", "args": {...}}`: one of the office engine's own commands, applied
    where the cursor is. `args` take the engine's form, `{"<Name>": {"type": "string", "value": "<value>"}}`.

```
bmo use artifact/artifact_office_edit --json '{"documentId": <id>, "attachmentId": <id>, "actorName": "<name>", "steps": [{"kind": "cells", "sheet": "Totals", "at": "B2", "rows": [["120", "=B2*2"]]}, {"kind": "replace", "find": "Draft", "with": "Final", "all": true}]}'
```

## Answer

- `steps`: one `{"changed": <n>}` per step, in order. `n` counts the cells written, the occurrences replaced or
  the commands sent. A `replace` that found nothing answers `0`, and so does a `part`.
- `attachment`: the file as kept after the save: `id`, `documentId`, `name`, `mediaType`, `kind`, `role`,
  `byteCount`, `createdAt`.

## Refusals

An answer with `isError: true` is a refusal; its text says why, and names a change by its place in the list as
`step <n>`. A refusal before any change is made changes nothing. A step that fails partway is reported as
`step <n> failed, the <m> before it saved`, and the steps before it are kept.

| Refusal | What to do |
|---|---|
| `bad-request`: `step <n>: ... is no cell` | Name the cell as `B2`, and put the sheet in `sheet`. |
| `bad-request`: `step <n>: the spreadsheet has no sheet ...` | Use a sheet name from the list the text gives. |
| `bad-request`: `step <n>: a text document has no cells` (or `no sheets or slides`) | Use `replace` or `uno` steps for this file. |
| `bad-request`: `... is no file the office engine changes` | The file is not an office file the engine edits. Use `artifact/artifact_replace_attachment`. |
| `bad-request` (other) | Fix the step the text names and call again. |
| `not-ready` | No office engine is set up here. Use `artifact/artifact_replace_attachment`. |
| `not-found` | The document keeps no such attachment. Check both numbers. |
| `forbidden` | This session reads the document alone; only its owner changes it. Report it; do not retry. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | The office engine failed. Read the file, then call once more with the steps that are still needed; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
