# artifact/artifact_file

File a document without making a link. All its fields go inside one `body` object.

## Arguments

- `body` (required): the document, an object of:
  - `kind` (required): `record` or `learning` for markdown, `page` for HTML.
  - `title` (required): its title; a `page` whose HTML has a `<title>` may pass `""`.
  - `actorName` (required): who files it; the name you call yourself.
  - `body`: the markdown, for every kind but `page`.
  - `html`: the HTML, for `page` only.
  - `labels`: an object of strings; default: `{}`. Set `category` to one word naming the work that made the
    document (`security-audit`, `completion`, ...); the archive shows it as a badge and filters by it. Set
    `pending` to comma-separated words naming parts still to come, and drop it once they are given. `tags` holds
    the ids of its tags, joined by commas.
  - `description`: a line or two shown before the document is opened; default: read out of the body.
  - `scope`: your own grouping string, such as a project; default: none.

Every web link the markdown makes becomes one of the document's references.

```
bmo use artifact/artifact_file --json '{"body": {"kind": "record", "title": "<title>", "actorName": "<your name>", "labels": {"category": "<word>"}, "body": "# <title>\n\n<markdown>"}}'
```

## Answer

The document: `id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`, `createdAt`,
`changedAt`, `attachmentCount`, `hasPicture`, `permission`. To hand it to a reader, pass `id` to
`artifact/artifact_share` and hand over the answered `url`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `bad-request`: `no kind is named ...` | Use one of the kinds the text lists. |
| `bad-request`: `a page is filed as its HTML, with no body` | For `page`, pass `html` and no `body`. |
| `bad-request`: `a <kind> is filed as a markdown body, with no HTML` | For a markdown kind, pass `body` and no `html`. |
| `bad-request`: `a document needs a title` / `the body is empty` / `a document needs an actorName` | Fill the field named and call again. |
| `bad-request`: `the page has no title element` | Pass a `title`, or give the HTML a `<title>`. |
| `too-large` | The call is over 96 MiB. Shorten the body. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
