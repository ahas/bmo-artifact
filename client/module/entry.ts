import "./bundle.css";

import ArtifactStorage from "../app/components/ArtifactStorage.vue";
import DocumentScreen from "../app/pages/artifact/[id].vue";
import OfficeScreen from "../app/pages/artifact/files/[id]/[attachment].vue";
import ListScreen from "../app/pages/artifact/index.vue";
import ShareScreen from "../app/pages/artifact/share/[token].vue";

import type { ConsoleBundleModule } from "bmo-ui/shared/console-manifest";

// The browser module a console loads the document screens from (bmo-ui's `docs/console-bundles.md`,
// "What a bundle is"; `docs/layout.md`, "The console bundle"): the routes of the screens, each under
// the screen path `/artifact`. A shared document's screen stands alone, with no frame of the console's
// around it.
const bundle: ConsoleBundleModule = {
  // The organisation screen's storage tab.
  panels: { storage: ArtifactStorage },
  routes: [
    // The list, one document and one of its office files stand under the console's title bar (bmo-ui's `docs/console-bundles.md`, the
    // title bar).
    { path: "/artifact", name: "artifact", component: ListScreen, meta: { consoleTitleBar: true } },
    { path: "/artifact/:id", name: "artifact-id", component: DocumentScreen, meta: { consoleTitleBar: true } },
    // An office file a document keeps, open in the office engine (`docs/artifact.md`, "Office files").
    { path: "/artifact/files/:id/:attachment", name: "artifact-files-id-attachment", component: OfficeScreen, meta: { consoleTitleBar: true } },
    { path: "/artifact/share/:token", name: "artifact-share-token", component: ShareScreen, meta: { layout: false } }
  ]
};

export default bundle;
