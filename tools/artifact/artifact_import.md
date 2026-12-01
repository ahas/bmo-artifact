# artifact/artifact_import

Import a web page as a document. The call answers at once; the page is read in the background. Its main content
becomes a markdown document of kind `import`, its pictures its files, and the page and the pages it links to its
references.

## Arguments

- `url` (required): the page's `http` or `https` address.
- `actorName` (required): who files it; the name you call yourself.
- `title`: the document's title; default: the page's own.
- `scope`: your own grouping string; default: none.

```
bmo use artifact/artifact_import --json '{"url": "<page address>", "actorName": "<your name>", "scope": "<scope>"}'
```

## Answer

The import: `id`, `url`, `state` (`fetching` at first, then `filed` or `failed`), `documentId` (once filed),
`error` (once failed), `createdAt`. No tool reads an import back: find what it filed with
`artifact/artifact_documents` (`kind: "import"`, its `scope`) or `artifact/artifact_search` on its title.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `bad-request`: `"<url>" is not an http or https address` | Pass the page's full `https://` address. |
| `bad-request`: `an import needs an actorName` | Pass `actorName`. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
