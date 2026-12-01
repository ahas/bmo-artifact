# artifact/artifact_unshare

End a share link. Its address then answers that the link has ended instead of the document. The document stays.

## Arguments

- `token` (required): the link's `token`, from `artifact/artifact_shares` or the answer that made it.

```
bmo use artifact/artifact_unshare --json '{"token": "<token>"}'
```

## Answer

An empty object.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found`: `no share link has this token` | List the live links with `artifact/artifact_shares` and use a token from there. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
