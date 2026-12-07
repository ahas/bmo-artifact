import { afterAll, beforeAll, describe, expect, test } from "bun:test";

import { CLOSING_MS, browserReady, standScreen } from "./screen";

import type { BrowserContext, Route } from "playwright-core";
import type { ArtifactDocument, ArtifactKind } from "../../shared/types";
import type { Screen } from "./screen";

// What a reader with a document open sees when it is changed while it is read (docs/artifact.md, 「Where a person reads
// it」): the screen follows the document's stream, and once the stream tells of a change the text changes where it
// stands with no reload: the paragraph that did not change keeps its element, the one replaced lights up as changed,
// and the one put in comes in at its place as arrived. Driven in Chromium at a phone's width against a stand-in of
// the service, which holds the stream open until the test changes the document. Skipped where the browser
// playwright-core pins is not on the machine.

const ready = browserReady();

// What a test may take at most, a bound and never a wait: the dev server builds the host on its first page.
const STANDING_MS = 300_000;
const STEP_MS = 40_000;
const DRIVING_MS = 240_000;

const PHONE = { viewport: { width: 390, height: 844 }, touch: true, isMobile: true };

const KIND: ArtifactKind = { name: "record", description: "A record", hosted: false, contentsDepth: 2, icon: "description-outline" };

const DOCUMENT: ArtifactDocument = {
  id: 42,
  kind: "record",
  title: "Morning report",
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

const BEFORE = "First words.\n\nSecond words.\n\nThird words.";
const AFTER = "First words.\n\nSecond words, changed.\n\nThird words.\n\nFourth words, new.";

// The stand-in behind the relay: the document's routes, its body whichever `body()` answers, and its stream, which
// answers once `told` settles with one change and a retry far past the test, so the browser does not reconnect.
async function standBehind(context: BrowserContext, body: () => string, told: Promise<void>): Promise<void> {
  const json = (route: Route, answer: unknown) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(answer) });
  const none = { items: [], more: false };

  await context.route("**/relay/artifact/**", async (route) => {
    const path = new URL(route.request().url()).pathname.replace(/^\/relay\/artifact/, "");

    if (path === "/document-kinds") return json(route, { items: [KIND], more: false });
    if (path === "/label-values" || path === "/shares") return json(route, none);
    if (path === `/documents/${DOCUMENT.id}`) return json(route, DOCUMENT);
    if (path === `/documents/${DOCUMENT.id}/content`) return route.fulfill({ status: 200, contentType: "text/markdown", body: body() });
    if (path === `/documents/${DOCUMENT.id}/attachments` || path === `/documents/${DOCUMENT.id}/references`) return json(route, none);
    if (path === `/documents/${DOCUMENT.id}/reads`) return route.fulfill({ status: 204, body: "" });

    if (path === `/documents/${DOCUMENT.id}/events`) {
      await told;

      const change = JSON.stringify({ id: 7, kind: "document.changed", at: DOCUMENT.changedAt, data: DOCUMENT });

      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body: `retry: 600000\nid: 7\nevent: document.changed\ndata: ${change}\n\n`
      });
    }

    return route.fulfill({ status: 404, body: "" });
  });
}

let screen: Screen;

beforeAll(async () => {
  if (ready) screen = await standScreen();
}, STANDING_MS);

afterAll(async () => {
  await screen?.close();
}, CLOSING_MS);

describe.skipIf(!ready)("a document changed while it is read", () => {
  test(
    "changes where it stands with no reload: the kept paragraph stays, the replaced one is marked changed, the new one arrived",
    async () => {
      const context = await screen.browser.newContext(PHONE);
      let body = BEFORE;
      let tell = (): void => undefined;
      const told = new Promise<void>((settle) => {
        tell = settle;
      });

      context.setDefaultTimeout(STEP_MS);
      context.setDefaultNavigationTimeout(STEP_MS);

      try {
        await standBehind(context, () => body, told);

        const page = await context.newPage();
        const following = page.waitForRequest((request) => request.url().endsWith(`/documents/${DOCUMENT.id}/events`));

        await page.goto(`${screen.origin}/artifact/${DOCUMENT.id}`, { waitUntil: "load" });

        const text = page.locator(".markdown--finding");
        const paragraph = (words: string) => text.locator("p", { hasText: words });

        await paragraph("Second words.").waitFor();
        await following;

        // A mark on the page and on the first paragraph, which a reload or a drawing whole would take away.
        await page.evaluate(() => {
          (window as unknown as { stayed: boolean }).stayed = true;
          document.querySelector(".markdown--finding p")?.setAttribute("data-kept", "");
        });

        body = AFTER;
        tell();

        await paragraph("Fourth words, new.").waitFor();

        expect(await page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed === true)).toBe(true);
        expect(await text.locator("p").allInnerTexts()).toEqual(["First words.", "Second words, changed.", "Third words.", "Fourth words, new."]);
        expect(await paragraph("First words.").getAttribute("data-kept")).toBe("");
        expect(await paragraph("Second words, changed.").getAttribute("data-text-changed")).toBe("");
        expect(await paragraph("Fourth words, new.").getAttribute("data-text-arrived")).toBe("");
        expect(await paragraph("Third words.").getAttribute("data-text-changed")).toBeNull();

        // The change lights up in the console's colour while it is new, and the page stays within the phone's width.
        const lit = await paragraph("Second words, changed.").evaluate((element) => getComputedStyle(element).animationName);

        expect(lit).toContain("finding-changed");

        // The block put in unfolds where it lands on the console's shared unfold length, and nothing fades or slides.
        const arrived = await paragraph("Fourth words, new.").evaluate((element) => {
          const style = getComputedStyle(element);

          return { names: style.animationName, lengths: style.animationDuration };
        });

        expect(arrived.names).toBe("finding-arrived, finding-changed");
        expect(arrived.lengths.split(", ")[0]).toBe("0.32s");
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
      } finally {
        await context.close();
      }
    },
    DRIVING_MS
  );
});
