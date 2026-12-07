import { afterAll, beforeAll, describe, expect, test } from "bun:test";

import words from "../../i18n/ko.json";
import { CLOSING_MS, browserReady, standScreen } from "./screen";

import type { BrowserContext, Locator, Page, Route } from "playwright-core";
import type { ArtifactCompanyUnit, ArtifactDocument } from "../../shared/types";
import type { Screen } from "./screen";

// The unit dialog's pictures (`docs/artifact.md`, 「Unit shares」), driven in Chromium at a wide window and at a
// phone's width against a stand-in of the service: every unit of the company's tree and every unit shared with
// leads with its picture where it keeps one and with the unit mark where it keeps none, in the opened list, on the
// closed control and on the rows. Skipped where the browser playwright-core pins is not on the machine.

const ready = browserReady();

// What a test may take at most, a bound and never a wait: the dev server builds the host on its first page. One step
// of a page may take STEP_MS, well inside the bound of the test.
const STANDING_MS = 300_000;
const STEP_MS = 40_000;
const DRIVING_MS = 180_000;

const WIDTHS = [
  { name: "a wide window", viewport: { width: 1280, height: 900 }, touch: false },
  { name: "a phone", viewport: { width: 360, height: 780 }, touch: true }
] as const;

type Width = (typeof WIDTHS)[number];

const DOCUMENT: ArtifactDocument = {
  id: 7,
  kind: "record",
  title: "Shared record",
  scope: null,
  actorName: "tester",
  owner: "11",
  ownerUnit: null,
  labels: {},
  description: "About the shared record",
  attachmentCount: 0,
  hasPicture: false,
  createdAt: 1_790_000_000_000,
  changedAt: 1_790_000_000_000
};

// A small green PNG, the picture of the units that keep one.
const PICTURE = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAEUlEQVR4nGOQ64nCihiGlgQAVz9BAZb7DCoAAAAASUVORK5CYII=", "base64");

const picturePath = (unit: number) => `/documents/${DOCUMENT.id}/company-units/${unit}/picture?v=1700`;

// The company and the team keep a picture; the part and the unit beside the team keep none.
const TREE: ArtifactCompanyUnit[] = [
  { id: 1, name: "Company", parent: null, picture: picturePath(1) },
  { id: 2, name: "Team", parent: 1, picture: picturePath(2) },
  { id: 3, name: "Part", parent: 2 },
  { id: 4, name: "Beside", parent: 1 }
];

// The document stands shared with the team and the unit beside it.
const SHARED = [2, 4];

// The stand-in behind the relay: the document, its company's tree, its unit shares and each unit's picture. Any other
// route is answered 404.
async function standBehind(context: BrowserContext): Promise<void> {
  const json = (route: Route, body: unknown) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
  const none = { items: [], more: false };
  const document = `/documents/${DOCUMENT.id}`;

  await context.route("**/relay/artifact/**", async (route) => {
    const path = new URL(route.request().url()).pathname.replace(/^\/relay\/artifact/, "");
    const picture = /^\/documents\/\d+\/company-units\/(\d+)\/picture$/.exec(path);

    if (path === "/document-kinds" || path === "/label-values" || path === "/shares") return json(route, none);
    if (path === document) return json(route, DOCUMENT);
    if (path === `${document}/attachments` || path === `${document}/references`) return json(route, none);
    if (path === `${document}/content`) return route.fulfill({ status: 200, contentType: "text/markdown", body: "# Shared record\n\nBody text." });
    if (path === `${document}/company-units`) return json(route, { company: 1, units: TREE });
    if (path === `${document}/units`) {
      return json(route, { items: SHARED.map((unit, at) => ({ id: at + 1, documentId: DOCUMENT.id, unit, sharedAt: at })), more: false });
    }
    if (picture !== null && TREE.find((unit) => unit.id === Number(picture[1]))?.picture !== undefined) {
      return route.fulfill({ status: 200, contentType: "image/png", body: PICTURE });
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

async function onScreen(width: Width, drive: (page: Page) => Promise<void>): Promise<void> {
  const context = await screen.browser.newContext({ viewport: width.viewport, hasTouch: width.touch, isMobile: width.touch });

  context.setDefaultTimeout(STEP_MS);
  context.setDefaultNavigationTimeout(STEP_MS);

  try {
    await standBehind(context);
    await drive(await context.newPage());
  } finally {
    await context.close();
  }
}

// The unit dialog opened from the document's actions, standing or folded into its menu.
async function openUnitDialog(page: Page): Promise<Locator> {
  await page.goto(`${screen.origin}/artifact/${DOCUMENT.id}`);
  await page.getByText("Body text.").waitFor();

  const standing = page.getByRole("button", { name: words.artifact.action.share_units });

  if ((await standing.count()) > 0) await standing.click();
  else {
    await page.getByRole("button", { name: words.artifact.aria.document_menu }).click();
    await page.getByRole("menuitem", { name: words.artifact.action.share_units }).click();
  }

  const dialog = page.locator("[data-share-units]");

  await dialog.locator("[data-unit-list]").waitFor();
  // The dialog stands still before anything on it is measured: its opening animation moves every box. An animation
  // cancelled meanwhile, as one the screen draws again is, has ended as well.
  await page.evaluate(() => Promise.all(document.getAnimations().map((animation) => animation.finished.catch(() => undefined))));
  return dialog;
}

// Whether a picture stands drawn: loaded with bytes of its own.
function drawn(picture: Locator): Promise<boolean> {
  return picture.evaluate((image) => (image as HTMLImageElement).complete && (image as HTMLImageElement).naturalWidth > 0);
}

// The unit mark, drawn as an icon whose class names it.
const MARK = "[class*='account-tree']";

for (const width of WIDTHS) {
  describe.skipIf(!ready)(`at ${width.name}`, () => {
    test(
      "a unit keeping a picture leads with it and one keeping none with the unit mark, on the rows, in the list and on the control",
      async () => {
        await onScreen(width, async (page) => {
          const dialog = await openUnitDialog(page);
          const team = dialog.locator("[data-unit='2']");
          const beside = dialog.locator("[data-unit='4']");

          await team.locator("img[data-unit-picture]").waitFor();
          expect(await drawn(team.locator("img[data-unit-picture]"))).toBe(true);
          expect(await team.locator("[data-unit-mark]").count()).toBe(0);
          expect(await beside.locator("[data-unit-picture]").count()).toBe(0);
          expect(await beside.locator("[data-unit-mark]").isVisible()).toBe(true);

          // Each row, its lead, its name and its removal, stands inside the window, the lead pushing nothing out.
          for (const row of [team, beside]) {
            const box = await row.boundingBox();
            const removal = await row.locator("button").last().boundingBox();

            expect(box !== null && box.x >= 0 && box.x + box.width <= width.viewport.width).toBe(true);
            expect(removal !== null && removal.x + removal.width <= width.viewport.width).toBe(true);
          }

          // The rows' names line up whatever leads them.
          const nameAt = async (row: Locator) => (await row.getByText(/^(Team|Beside)$/).boundingBox())?.x;

          expect(await nameAt(team)).toBe(await nameAt(beside));

          // Nothing is chosen yet: the closed control leads with the unit mark.
          const control = dialog.locator("[data-unit-choice]");

          expect(await control.locator(MARK).count()).toBe(1);

          await control.click();

          const company = page.getByRole("option", { name: /^Company/ });
          const part = page.getByRole("option", { name: /^Part/ });

          await company.locator("img").waitFor();
          expect(await drawn(company.locator("img"))).toBe(true);
          expect(await part.locator("img").count()).toBe(0);
          expect(await part.locator(MARK).count()).toBe(1);

          // The company chosen, the closed control leads with its picture.
          await company.click();
          await control.locator("img").waitFor();
          expect(await drawn(control.locator("img"))).toBe(true);
          expect(await control.locator(MARK).count()).toBe(0);
        });
      },
      DRIVING_MS
    );
  });
}
