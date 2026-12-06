import { afterAll, beforeAll, describe, expect, test } from "bun:test";

import { CLOSING_MS, browserReady, standScreen } from "./screen";

import type { BrowserContext, Page, Route } from "playwright-core";
import type { ArtifactDocument, ArtifactKind } from "../../shared/types";
import type { Screen } from "./screen";

// What a reader meets opening a markdown document whose body opens with a heading saying its title again
// (`docs/artifact.md`, "How a document is drawn"), on both of the screens that open one: the console's
// document page and the share page. The title stands once, in the masthead; the body is drawn from the
// words under that heading, its first heading the one after it, and the contents' marks land on the
// headings drawn. Driven in Chromium against a stand-in of the service. The check is of what is drawn,
// not of how a screen lays out, so it stands at one width. Skipped where the browser playwright-core
// pins is not on the machine.

const ready = browserReady();

// What a test may take at most, a bound and never a wait: the dev server builds the host on its first page.
// One step of a page, a navigation or a wait on what it shows or asks, may take STEP_MS, well inside the
// bound of the one test that opens the two pages (DRIVING_MS), so a loaded machine fails a step and never
// the test's clock.
const STANDING_MS = 300_000;
const STEP_MS = 40_000;
const DRIVING_MS = 240_000;

const WIDTH = { viewport: { width: 1280, height: 900 }, touch: false };

const TITLE = "Morning report";
const TOKEN = "Tok3nTitle";

const KIND: ArtifactKind = { name: "record", description: "A record", hosted: false, contentsDepth: 2, icon: "description-outline" };

const DOCUMENT: ArtifactDocument = {
  id: 42,
  kind: "record",
  title: TITLE,
  scope: null,
  actorName: "tester",
  owner: null,
  ownerUnit: null,
  labels: {},
  description: "About the morning report",
  attachmentCount: 0,
  hasPicture: false,
  createdAt: 1_790_000_000_000,
  changedAt: 1_790_000_000_000
};

// A body opening with its own title as a heading, and two sections after it.
const BODY = `# ${TITLE}\n\nIntro words.\n\n## Figures\n\nFigure text.\n\n## Notes\n\nNote words.`;

// The stand-in behind the relay: the routes the two screens read of the one document, each answered at once.
// Any other route is answered 404.
async function standBehind(context: BrowserContext): Promise<void> {
  const json = (route: Route, body: unknown) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
  const none = { items: [], more: false };

  await context.route("**/relay/artifact/**", async (route) => {
    const path = new URL(route.request().url()).pathname.replace(/^\/relay\/artifact/, "");

    if (path === "/document-kinds") return json(route, { items: [KIND], more: false });
    if (path === "/label-values" || path === "/shares") return json(route, none);

    const shared = /^\/shares\/[^/]+(\/.*)?$/.exec(path);

    if (shared !== null) {
      const rest = shared[1] ?? "";

      if (rest === "") return json(route, { token: TOKEN, documentId: DOCUMENT.id, url: "", createdAt: DOCUMENT.createdAt, expiresAt: null });
      if (rest === "/document") return json(route, DOCUMENT);
      if (rest === "/kind") return json(route, KIND);
      if (rest === "/content") return route.fulfill({ status: 200, contentType: "text/markdown", body: BODY });
      if (rest === "/attachments" || rest === "/references") return json(route, none);

      return route.fulfill({ status: 404, body: "" });
    }

    const one = /^\/documents\/(\d+)(\/.*)?$/.exec(path);

    if (one !== null && Number(one[1]) === DOCUMENT.id) {
      const rest = one[2] ?? "";

      if (rest === "") return json(route, DOCUMENT);
      if (rest === "/content") return route.fulfill({ status: 200, contentType: "text/markdown", body: BODY });
      if (rest === "/attachments" || rest === "/references") return json(route, none);
    }

    return route.fulfill({ status: 404, body: "" });
  });
}

// What both screens say of the document: the title once, in the masthead; the body drawn from the words
// under the heading that said it again, its first heading the one after, carrying the first contents mark.
async function saysTheTitleOnce(page: Page): Promise<void> {
  const masthead = page.locator(".artifact-masthead h1.artifact-title");

  await masthead.waitFor();
  expect(await masthead.count()).toBe(1);
  expect((await masthead.innerText()).trim()).toBe(TITLE);

  const body = page.locator(".markdown--finding");

  await body.waitFor();

  const headings = body.locator(":is(h1, h2, h3, h4, h5, h6)");

  expect(await headings.count()).toBe(2);
  expect((await headings.first().innerText()).trim()).toBe("Figures");
  expect(await headings.first().getAttribute("data-heading")).toBe("section-1");
  expect(await headings.filter({ hasText: TITLE }).count()).toBe(0);
  expect(await body.innerText()).toContain("Intro words.");
}

let screen: Screen;

beforeAll(async () => {
  if (ready) screen = await standScreen();
}, STANDING_MS);

afterAll(async () => {
  await screen?.close();
}, CLOSING_MS);

describe.skipIf(!ready)("a document's title stands once on its screens", () => {
  test(
    "the console's page and the share page both draw a body opening with its title again without that heading",
    async () => {
      const context = await screen.browser.newContext(WIDTH);

      context.setDefaultTimeout(STEP_MS);
      context.setDefaultNavigationTimeout(STEP_MS);

      try {
        await standBehind(context);

        const page = await context.newPage();

        await page.goto(`${screen.origin}/artifact/${DOCUMENT.id}`, { waitUntil: "load" });
        await page.waitForLoadState("networkidle");
        await saysTheTitleOnce(page);

        await page.goto(`${screen.origin}/artifact/share/${TOKEN}`, { waitUntil: "load" });
        await page.waitForLoadState("networkidle");
        await saysTheTitleOnce(page);
      } finally {
        await context.close();
      }
    },
    DRIVING_MS
  );
});