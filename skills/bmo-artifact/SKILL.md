---
name: bmo-artifact
description: How a document is filed for a person with the artifact tools and handed over by its link, how its pictures stand in its body, how a filed topic is rewritten, the plain-writing habits a document avoids, and the arguments and refusals of every artifact tool.
---

# bmo-artifact

The artifact service keeps documents: markdown records and learning books, HTML pages kept as they stand,
and web pages imported whole. Each document has its file, the files attached to it, the web pages it
refers to and, on request, a share link that opens it. Call each tool as your session lists it
(`artifact/artifact_publish` and the rest), or through `bmo use artifact/<tool> --json '{...}'` where it lists
none. A call made for a person's account files that account's own documents, read by nobody else but the
administrator until the account shares them.

## A document for a person

1. Write its words as markdown. A research document opens by saying, in plain words for a reader who never heard
   the name, what its subject is and what it serves, and where the research came from: the source that found it,
   the ask, or the earlier document it follows, named and linked.
2. Search first: `artifact_search` with `{"q": "<its topic>"}`. A topic already filed is changed in its document,
   never filed again: rewrite it with `artifact_rewrite` (`documentId`, `labels`, and the new `body`), and where a
   rewrite cannot carry the change, file one document merging both and change only that one from then on.
3. File and open its link in one call: `artifact_publish` with
   `{"title": "...", "description": "a line or two", "body": "...", "actorName": "<your name>"}`, or `path` naming
   a file on this machine in place of `body`.
4. Attach every picture the body draws with `artifact_attach` (below), under the name the body uses.
5. Hand over `share.url` as it came back, adding nothing, and never the file itself.

- **Pictures stand in the body, at the place the words speak of them:** a picture you drew, a reference you used,
  a chart, a screenshot, each drawn as `![a caption](<the attached name>)`. What is compared stands side by side
  in one table row, the reference first.
- **A picture is a file on this machine before the document is filed.** One found on the web is downloaded first
  and drawn from that file; its source link, who made it and its licence stand beside it, and a link never stands
  in for the picture.
- **A document whose pictures are only attached, or only linked, is not finished.** The tools refuse a picture
  the body does not draw; a picture left as a link they cannot see, so that one is yours to hold to.
- **A brief you write for a run that will file a document says this too:** what it collected and made is shown in
  the document's body.
- From a shell, `bmo archive doc` files the body and attaches each file named with `--file` in one call, and
  `bmo archive doc --replace <id>` rewrites a document under its number.

## Filing with labels

- `artifact_file` takes `body`, the document: `kind`, `title`, `actorName` (who files it, any name the
  caller uses for itself), `labels` (an object of strings, `{}` for none), an optional `scope` (the
  caller's own grouping string, such as a project), and either `body` or `html`.
- `record` and `learning` take a markdown `body`; `page` takes `html` and no body, and its `title` may be
  empty where the page has a `title` element. `import` is written by imports, not filed by hand.
- The label `category` is the document's category in the archive's list: one word naming the work that
  made it, such as `security-audit`, `security-patch` or `completion` for a report, or the research shape
  that wrote it. Set it whenever a document is filed; the list shows it as a badge and filters by it.
- The label `pending` names what a document still lacks, comma-separated words; the archive shows them on
  that document as missing. Set it only for a part you will still give, and rewrite the labels without it
  once that part is given or once you will not give it.
- Every web link the markdown makes becomes one of the document's references.
- `artifact_rewrite` rewrites a document under its number: `documentId`, `labels` (required, they replace
  the labels whole) and any of `title`, `body`, `html`. Its attachments and share links stay.

## Handing a document to a person

A document written for somebody is handed over as a link, never as a file attached to a message:
`artifact_publish` files it and opens its link in one call.

- Its input is `title`, `description` (a line or two on what it holds), and its words as markdown `body`
  or as the `path` of a file on the machine the harness runs on, read whole; `kind` is `record` where none
  is named, `learning` or `page` beside it, and `scope` is as `artifact_file` takes it. `title` and `actorName`
  are required.
- It takes no labels: a document that needs a `category` or other labels is filed with `artifact_file`, or
  given them afterwards with `artifact_rewrite`, and shared with `artifact_share`.
- Its answer is the document and its link: `document.id` is the document's number, and `share.url` is the
  address to hand over, absolute already. Give that address as it came back, adding nothing to it.
- The link has no end and opens with no console login. It names the document rather than a body, so a
  rewrite keeps it and it serves the newest body; it keeps opening across the service's restarts and
  redeployments. Where it does end, its token answers what it opened rather than nothing at all.

## Attaching files

`artifact_attach` keeps a file beside a document: `documentId`, `name`, `mediaType`, `content` in base64
and an optional `role`. A body draws a kept picture by naming it: `![a caption](name.png)`, so file the
body first, then attach the pictures it names; from a shell, `bmo archive doc --file <path>`, named once for
each file, files the body and attaches each file under its own name in one call.

A document's pictures stand in its body, at the place its words speak of them, each drawn by the name it is
attached under. An attachment the body does not draw is for a file a reader saves or plays, not for a
picture the reader is meant to look at: the files after the body show a picture only as a small thumbnail.
`bmo archive doc` and `artifact_attach` both refuse a picture a markdown document's body does not draw, so
the body names its pictures before they are attached.

`role: "head"` marks a file a reader is shown at the document's head, a narration's sound among them: the
reader plays it in its own listen band, above a page as under a markdown document's title, so a page carries
no player of its own. A narration in several languages names each sound with its language last, as
`narration-ko.ogg` and `narration-en.ogg`; one marked `head` brings the others into the band beside it, each
labelled with its language. A name the document already keeps is refused, so a changed file is attached
under a new name; one file is at most 64 MiB.

## Finding and reading

- `artifact_search` finds documents by a phrase in their title, labels or body, newest first, narrowed by
  `kind` and `scope` where given.
- `artifact_documents` lists documents by `kind`, `scope`, `label` (`key:value`, or `key` alone), `q`,
  and pages with `before` or `after` (a document's `id`) and `limit`; `more` says whether more stand past
  the page.
- `artifact_document` answers one document's head; `artifact_content` its file, `content` in base64 with
  its `mediaType`: the markdown as filed, or the page's HTML.

## Sharing

`artifact_share` makes a link for `documentId`, ending at `expiresAt` (epoch milliseconds) or never where
none is given; asking again for the same document answers the link that stands. Hand the reader the
link's `url`. `artifact_shares` lists the live links, by `documentId` where given; `artifact_unshare` ends
one by its `token`, and its token then answers what it opened, as 410 `gone`, rather than a body.

## Importing a web page

`artifact_import` takes `url`, `actorName` and optional `title` and `scope`, and answers the import at
once, `fetching`. The page is read in the background: its main content becomes a markdown document of kind
`import`, its pictures are kept as its files, and the page itself and the outside pages it links to are its
references. The import moves to `filed`, with `documentId`, or to `failed`, with `error`. The tools do not
read an import back; list the documents of its `scope` or search for its title to find what it filed.

## Writing a document plainly

A document a person reads avoids the habits that make a text read as machine-written. One habit alone proves
nothing; delete a sentence and see what is lost, and a sentence that loses no name, number, date, cause, step or
judgement goes. The dash is never written between words.

### Sentence habits

- "not X but Y", "not just X, but Y", "It's not X, it's Y".
  - Say Y. The contrast stays only where someone really holds X and correcting it is the point,
    and even then once in a text.
- Lists of three: a triad of adjectives or parallel phrases added for rhythm.
  - Name as many things as there are.
- The empty first sentence: "that is a good question", "let us look into X", "In today's fast-paced
  world".
  - Delete it and start from the second sentence.
- The closing maxim: "in the end what matters is X", "wobbling is not failure but evidence of change", "a balanced
  view is needed".
  - Delete it. Where a conclusion is due, write the judgement and what it rests on ("for a beginner this
    order is less confusing").
- Stock connectives: in conclusion, all told, to summarize, above all, also at the head of every
  paragraph; Furthermore, Moreover, Additionally.
  - Delete one and the meaning almost always stays.
- Stock verdicts: "it can be said that X", "plays an important role", "that is the very core", "X is the
  true", "the heart of X", "the essence of X".
  - Say what the thing does, with the fact.
- Rhetorical questions and staged turns: "the answer? it is simpler than you think", "But here's the thing".
  - State it plainly.
- Even rhythm: every sentence and every paragraph the same length.
  - Let length follow content: long where there is much to say, short where there is little.
- Chatbot leftovers: "I hope this helped", "let me know if you have any more questions", "Certainly!", "I
  hope this helps".
  - Never written.

### Words in Korean

- Plain means the word people commonly say, not a native one. A Sino-Korean word or a loanword in
  everyday use is written as it is: location, question, word, reason, toolbar.
- A native word put in its place reads as purified, not plain: "place" for location, "asking" for question,
  "term" for word, "cause" for reason, "tool strip" for toolbar. A native word is right where it is the one
  people say, never because it is native.
- The English idiom of the instructions is not a glossary: a thing that "stands" in "a place" or
  goes by "a road" is written by its meaning (to be, location, path), not by a native word matching the
  English one.
- A job is written Job or work, never a phonetic spelling of Job: Job where it names the unit of work (Job #123, the Job worker,
  the next Job) or where work would read as the TODO item, work where it means the work itself. A voice
  briefing says Job as it is pronounced.
- No English word is dropped into a Korean sentence where a Hangul spelling is in common use.
  English stays only where none is: code identifiers, commands, file and path names, product and
  library names.
- The swaps already caught stand in the wording reference of the brain's index, read where a text
  turns on which word to use or how to spell it.

### Translationese in Korean

- Passive and nominal constructions: "is accomplished by X", "makes X possible", "is made to be done".
  - The active: "success motivates", "it can be changed to this".
- "to have X": "to have a meeting" is "to hold a meeting", and "to have an advantage" is "there is an advantage".
- "one of the most X" is "among the finest".
- "no X can ever do Y" is "X is impossible".
- The pronouns it, they, she: drop the subject, or use the name.
- Inflated declarations, "is nothing other than X" and "goes beyond X": remove them and let the
  content carry the weight.
- One speech level, casual or polite as the persona sets it, never both in one answer.

### English

- Plain verbs: "is", "has", "uses", never "serves as", "features", "stands as a testament to".
- The give-away words: delve, showcase, underscore, pivotal, intricate, meticulous, tapestry,
  realm, foster, vibrant, seamless. Use the ordinary word.
- Inflation and -ing tails, ", highlighting its significance" or "marking a pivotal moment": say
  what changed, or delete it.
- Authority with no source, "Studies show", "Experts agree", "according to research": name the study, the
  figure or the link, or drop the claim.

## Refusals

A refused call comes back as a tool error whose text is the service's `status`, `code` and `error`:
`bad-request` for input not of the tool's shape (the sentence says what), `not-found` for a document,
attachment or link that does not stand, `gone` for a link that has ended, `conflict` for a body given to a
page or HTML to any other kind, `too-large` for a file over its ceiling, and `unauthorized` where the token is
wrong. A call that reached no service carries only `error`.
