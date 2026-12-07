# artifact/artifact_edit

Change part of a filed document in place, without sending its whole body again. Its title, labels, attachments and
share links stay, and a reader who has it open sees the changed part change where it stands.

## Arguments

- `documentId` (required): the document's `id`.
- `edits` (required): the changes, made in order, each on the words the one before it left. They are made all
  together or not at all. Each is one of:
  - `{"op": "replace", "find": "<words>", "with": "<new words>"}`: the words `find` names, which must stand exactly
    once in the document, become `with`. An empty `with` takes them away.
  - `{"op": "insertAfter", "anchor": "<words>", "text": "<new words>"}`: `text` goes in just after `anchor`, which
    must stand exactly once.
  - `{"op": "insertBefore", "anchor": "<words>", "text": "<new words>"}`: `text` goes in just before `anchor`.
  - `{"op": "append", "text": "<new words>"}`: `text` goes in at the end.

The words are matched exactly, as the document holds them: its markdown for a markdown document, its HTML for a
`page`. Read the document first with `artifact/artifact_content` if you are not sure of them. `text` goes in exactly
as given, so a new paragraph, picture or heading starts with a blank line: anchor on the end of the paragraph before
it and put `"\n\n"` in front of the new block.

```
bmo use artifact/artifact_edit --json '{"documentId": <id>, "edits": [{"op": "replace", "find": "<old sentence>", "with": "<new sentence>"}, {"op": "insertAfter", "anchor": "<last words of a paragraph>", "text": "\n\n![<what it shows>](<name>.png)"}]}'
```

A picture the new words draw is attached after with `artifact/artifact_attach`, under the name they use.

## Answer

The document as changed: `id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`,
`createdAt`, `changedAt`, `attachmentCount`, `hasPicture`, `permission`.

## Refusals

An answer with `isError: true` is a refusal; its text says why, and names the change by its place in the list as
`edit <n>`. Nothing is changed by a refused call.

| Refusal | What to do |
|---|---|
| `conflict`: `edit <n>: find stands nowhere in the document` (or `anchor`) | The words changed or were never there. Read the document with `artifact/artifact_content` and give words it holds now. |
| `conflict`: `edit <n>: find stands more than once in the document` (or `anchor`) | Give more of the words around them, so they stand once. |
| `bad-request`: `edit <n>: find is empty` (or `anchor`) | Give the words to find. |
| `bad-request`: `edits is empty` | Give at least one change. |
| `bad-request`: `the body is empty` | The changes would leave nothing. Keep some words, or rewrite it with `artifact/artifact_rewrite`. |
| `conflict`: `document <id> keeps no file to change in place` | Rewrite it whole with `artifact/artifact_rewrite`. |
| `not-found`: `there is no document <id>` | Check the number with `artifact/artifact_search`. |
| `forbidden`: `this reader reads document <id> alone` | It is shared with you to read; only its owner changes it. File your own document instead. |
| `too-large` | The call is over 96 MiB. Send fewer words. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
