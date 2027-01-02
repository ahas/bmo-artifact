import { afterEach, describe, expect, test } from "bun:test";

import { labelsBesideInstruction } from "../../app/domain/document-view";
import { carriedTags, listNarrowing, pressTag, pressedTags, readLinkingProjects, readProjectDocuments, readTagBook, releaseGone, tagChanges, tagIdsOf } from "../../app/domain/tags";

import type { Tag, TagBook } from "../../app/domain/tags";

const tag = (id: string): Tag => ({ id, name: id, description: "", color: "sky" });
const book: TagBook = { own: [tag("own")], projects: [{ project: "p1", name: "One", tags: [tag("theirs")] }] };
const NUXT = ["useAppConfig", "useRuntimeConfig", "$fetch"] as const;

// The relay the console gives a bundle, answering each call by its path.
function relayed(answer: (path: string, query?: Record<string, unknown>) => unknown): void {
  Object.assign(globalThis, {
    useAppConfig: () => ({ bmoUi: { relayBase: "/relay" } }),
    useRuntimeConfig: () => ({ app: { baseURL: "/" } }),
    $fetch: async (address: string, options: { query?: Record<string, unknown> } = {}) => answer(address.replace(/^\/relay\/[^/]+/, ""), options.query)
  });
}

afterEach(() => {
  for (const name of NUXT) Reflect.deleteProperty(globalThis, name);
  localStorage.clear();
});

describe("the tags a document carries", () => {
  test("an id the reader does not know is passed over and never taken off", () => {
    const held = tagIdsOf({ labels: { tags: "own, strange" } });

    expect(carriedTags(book.own, held).map((one) => one.id)).toEqual(["own"]);
    expect(tagChanges(held, [tag("own"), tag("theirs")], ["theirs"])).toEqual({ add: ["theirs"], remove: ["own"] });
    expect(labelsBesideInstruction({ tags: "own", topic: "plans" })).toEqual({ topic: "plans" });
  });

  test("a tag kept on that is gone is let go, and a project's tags filter only under that project", () => {
    pressTag(book, "p1", "own");
    pressTag(book, "p1", "theirs");

    expect(pressedTags(book, "p1")).toEqual(["own", "theirs"]);
    expect(pressedTags(book, null)).toEqual(["own"]);

    releaseGone({ own: [], projects: book.projects });

    expect(pressedTags(book, "p1")).toEqual(["theirs"]);
  });
});

describe("the reading of tags and projects", () => {
  const refused = (statusCode: number) => () => {
    throw Object.assign(new Error("refused"), { statusCode });
  };

  test("the projects linking a document include the archived ones", async () => {
    relayed((_path, query) => ({ items: [{ id: query?.archived === "true" ? "shelved" : "live" }] }));

    expect(await readLinkingProjects(7)).toEqual(["live", "shelved"]);
  });

  test("no project service means no tags, and any other failure is a failure", async () => {
    for (const status of [403, 404]) {
      relayed(refused(status));
      expect(await readTagBook()).toBeNull();
    }

    relayed(refused(502));
    await expect(readTagBook()).rejects.toThrow("refused");
  });

  test("a project's documents are read page by page, a link naming no document left out", async () => {
    relayed((_path, query) =>
      query?.after === undefined ? { items: [{ id: "a", ref: "7" }, { id: "b", ref: "x" }], more: true } : { items: [{ id: "c", ref: "9" }], more: false }
    );

    expect(await readProjectDocuments("p1")).toEqual([7, 9]);
  });
});

describe("the narrowing of a list", () => {
  const silent = () => new Promise<TagBook | null>(() => {});

  test("with no project and no tag on, a project service that never answers holds nothing back", async () => {
    expect(await listNarrowing(null, silent)).toEqual({});
  });

  test("a tag on narrows by it, and a project the reader does not read is none", async () => {
    pressTag(book, null, "own");

    expect(await listNarrowing(null, async () => book)).toEqual({ tags: "own", ids: undefined });
    expect(await listNarrowing("gone", async () => book)).toBeNull();
  });
});
