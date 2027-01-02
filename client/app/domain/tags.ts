import { relayAddress } from "bmo-ui/app/domain/relay";

import { artifactAddress } from "./artifact";
import { TAG_LABEL } from "./document-view";

import type { ArtifactDocument } from "../../shared/types";

// The tags a document carries in its `tags` label and the projects the list is narrowed by, read from bmo-project
// through the console's relay (`docs/artifact.md`, 「Where a person reads it」). A tag is the one the TODO list keeps:
// the reader's own, or a project's.

const PROJECT = "project";
const PAGE = 200;
// The answers that say no project service stands for this reader: the relay refusing the call, or finding no one.
const NO_PROJECT = [403, 404];

export type TagColor = "red" | "orange" | "amber" | "emerald" | "teal" | "sky" | "violet" | "pink";

export interface Tag {
  id: string;
  name: string;
  description: string;
  color: TagColor;
}

export interface ProjectTags {
  project: string;
  name: string;
  tags: Tag[];
}

/** The reader's own tags and those of every project they read. */
export interface TagBook {
  own: Tag[];
  projects: ProjectTags[];
}

// The dots' colours, each class written out, since the stylesheet is built from the words in this file.
export const TAG_SWATCHES: Readonly<Record<TagColor, string>> = {
  red: "bg-red-700 dark:bg-red-400",
  orange: "bg-orange-700 dark:bg-orange-400",
  amber: "bg-amber-700 dark:bg-amber-400",
  emerald: "bg-emerald-700 dark:bg-emerald-400",
  teal: "bg-teal-700 dark:bg-teal-400",
  sky: "bg-sky-700 dark:bg-sky-400",
  violet: "bg-violet-700 dark:bg-violet-400",
  pink: "bg-pink-700 dark:bg-pink-400"
};

const projectAddress = (path: string): string => relayAddress(PROJECT, path);

function read<T>(path: string, query?: Record<string, string | number | undefined>): Promise<T> {
  return $fetch<T>(projectAddress(path), query === undefined ? {} : { query });
}

/** The ids a document's `tags` label holds. */
export function tagIdsOf(document: Pick<ArtifactDocument, "labels">): string[] {
  return (document.labels[TAG_LABEL] ?? "")
    .split(",")
    .map((id) => id.trim())
    .filter((id) => id !== "");
}

/** Every tag the book holds, the reader's own first. */
export function everyTag(book: TagBook | null): Tag[] {
  return book === null ? [] : [...book.own, ...book.projects.flatMap((one) => one.tags)];
}

/** The tags of `known` among `ids`, in the order of `known`; an id it does not hold is passed over. */
export function carriedTags(known: readonly Tag[], ids: readonly string[]): Tag[] {
  return known.filter((tag) => ids.includes(tag.id));
}

/** What saving `chosen` changes on a document holding `held`, among the tags `offered` alone. */
export function tagChanges(held: readonly string[], offered: readonly Tag[], chosen: readonly string[]): { add: string[]; remove: string[] } {
  const ids = offered.map((tag) => tag.id);

  return {
    add: chosen.filter((id) => ids.includes(id) && !held.includes(id)),
    remove: held.filter((id) => ids.includes(id) && !chosen.includes(id))
  };
}

/** The book, null where no project service stands for the reader; any other failure is thrown. */
export async function readTagBook(): Promise<TagBook | null> {
  try {
    const [own, projects] = await Promise.all([read<{ items: Tag[] }>("/tags"), read<{ items: ProjectTags[] }>("/projects/tags")]);

    return { own: own.items, projects: projects.items };
  } catch (error) {
    if (NO_PROJECT.includes((error as { statusCode?: number }).statusCode ?? 0)) return null;

    throw error;
  }
}

/** The numbers of the documents a project links. */
export async function readProjectDocuments(project: string): Promise<number[]> {
  const numbers: number[] = [];
  let after: string | undefined;

  for (;;) {
    const page = await read<{ items: { id: string; ref: string }[]; more: boolean }>(`/projects/${encodeURIComponent(project)}/items`, {
      source: "artifact",
      kind: "artifact",
      after,
      limit: PAGE
    });

    numbers.push(...page.items.map((item) => Number(item.ref)).filter((number) => Number.isSafeInteger(number) && number > 0));

    if (!page.more || page.items.length === 0) return numbers;

    after = page.items[page.items.length - 1]!.id;
  }
}

/** The ids of the projects the reader reads that link a document, archived ones too. */
export async function readLinkingProjects(documentId: number): Promise<string[]> {
  // The project list answers either the live projects or the archived ones.
  const pages = await Promise.all(
    ["false", "true"].map((archived) =>
      read<{ items: { id: string }[] }>("/projects", { source: "artifact", kind: "artifact", ref: String(documentId), archived, limit: PAGE })
    )
  );

  return pages.flatMap((page) => page.items.map((project) => project.id));
}

/** Puts tags on a document and takes tags off it; every other tag it holds stays. */
export function putTags(documentId: number, changes: { add: string[]; remove: string[] }): Promise<ArtifactDocument> {
  return $fetch<ArtifactDocument>(artifactAddress(`/documents/${documentId}/tags`), { method: "PATCH", body: changes });
}

// The tags a reader has on, kept in the browser: their own in one place and each project's in its own.
const pressedKey = (project: string | null): string => (project === null ? "bmo-artifact:tags" : `bmo-artifact:tags:${project}`);

function kept(project: string | null): string[] {
  const value = localStorage.getItem(pressedKey(project));

  return value === null || value === "" ? [] : value.split(",");
}

function keep(project: string | null, ids: readonly string[]): void {
  localStorage.setItem(pressedKey(project), ids.join(","));
}

/** The tags of the line that are on: the reader's own, and those of the project the list is narrowed to. */
export function pressedTags(book: TagBook, project: string | null): string[] {
  const own = carriedTags(book.own, kept(null));
  const theirs = project === null ? [] : carriedTags(tagsOf(book, project), kept(project));

  return [...own, ...theirs].map((tag) => tag.id);
}

/** A tag of the line turned on or off. */
export function pressTag(book: TagBook, project: string | null, id: string): void {
  const place = book.own.some((tag) => tag.id === id) ? null : project;
  const held = kept(place);

  keep(place, held.includes(id) ? held.filter((one) => one !== id) : [...held, id]);
}

/** Lets go of the tags kept on that the book no longer holds. */
export function releaseGone(book: TagBook): void {
  for (const [place, tags] of [[null, book.own], ...book.projects.map((one) => [one.project, one.tags] as const)] as const) {
    const held = kept(place);
    const still = held.filter((id) => tags.some((tag) => tag.id === id));

    if (still.length !== held.length) keep(place, still);
  }
}

/** What the project and the tags on narrow a list by, each joined by commas. */
export interface Narrowing {
  tags?: string;
  ids?: string;
}

/**
 * The narrowing of a list under the project chosen, null where that project is none the reader reads. With no project
 * and no tag on, nothing waits on the book: it is asked for and laid on when it comes. A project chosen is never listed
 * unnarrowed, so a failure to read it is thrown.
 */
export async function listNarrowing(project: string | null, readBook: () => Promise<TagBook | null>): Promise<Narrowing | null> {
  if (project === null && kept(null).length === 0) {
    void readBook().catch(() => undefined);

    return {};
  }

  const book = project === null ? await readBook().catch(() => null) : await readBook();

  if (project !== null && !book?.projects.some((one) => one.project === project)) return null;

  const on = book === null ? [] : pressedTags(book, project);

  return {
    tags: on.length === 0 ? undefined : on.join(","),
    ids: project === null ? undefined : (await readProjectDocuments(project)).join(",")
  };
}

/** The tags of one project of the book, none where it holds no such project. */
export function tagsOf(book: TagBook | null, project: string): Tag[] {
  return book?.projects.find((one) => one.project === project)?.tags ?? [];
}
