<template>
  <!-- One office file a document keeps, opened in the office engine (docs/artifact.md, "Office files"): the engine's
       page fills the screen in a frame of its own, changed and saved in place where the reader may, shown alone
       where not. Above it stands the screen's own row: the way back to the document at its left end with the file's
       name, its download at the right end. -->
  <UDashboardPanel id="artifact-office" :ui="{ body: 'p-0 sm:p-0 gap-0 overflow-hidden [&>*]:max-w-none' }">
    <template #header>
      <UDashboardNavbar v-if="!barOffered" :title="$t('artifact.title.screen')" icon="i-material-symbols-archive-outline" />

      <UDashboardToolbar :ui="{ left: 'min-w-0 flex-1', right: 'shrink-0' }" data-office-row>
        <template #left>
          <HintTip class="flex" :text="$t('artifact.action.back')" press>
            <UButton size="sm" color="neutral" variant="ghost" icon="i-material-symbols-arrow-back" :aria-label="$t('artifact.action.back')" data-back @click="goBack" />
          </HintTip>
          <span class="min-w-0 truncate text-sm font-medium text-highlighted" :title="name" data-office-name>{{ name }}</span>
        </template>

        <template #right>
          <HintTip class="flex" :text="$t('artifact.action.download')" press>
            <UButton
              :to="attachmentAddress(documentId, attachmentId, true)"
              external
              download
              size="sm"
              color="neutral"
              variant="ghost"
              icon="i-material-symbols-download"
              :aria-label="$t('artifact.action.download')"
            />
          </HintTip>
        </template>
      </UDashboardToolbar>
    </template>

    <template #body>
      <div v-if="failed !== ''" role="alert" class="flex flex-wrap items-center gap-2 p-4">
        <p class="text-sm text-error">{{ failed }}</p>
        <UButton class="ms-auto" size="sm" color="neutral" variant="subtle" icon="i-material-symbols-refresh" :label="$t('artifact.action.refresh')" @click="open()" />
      </div>

      <!-- The engine's page is opened by a form posting the reader's token into the frame, never by an address that
           would carry the token in the browser's history. The frame is laid out from the start, so the engine
           measures the room it is drawn in, and a skeleton covers it until the engine's page stands. -->
      <div v-else class="relative flex min-h-0 flex-1 flex-col">
        <form ref="form" method="post" :target="frameName" class="hidden">
          <input type="hidden" name="access_token" />
          <input type="hidden" name="access_token_ttl" />
        </form>
        <iframe ref="frame" :name="frameName" :title="name" allow="clipboard-read; clipboard-write; fullscreen" class="block min-h-0 w-full flex-1 border-0" data-office-frame />

        <ContentSkeleton v-if="!loaded" class="absolute inset-0 bg-default p-4" :label="$t('artifact.status.file_opening')">
          <SkeletonText :lines="8" size="base" lastWidth="w-2/5" />
        </ContentSkeleton>
      </div>
    </template>
  </UDashboardPanel>
</template>

<script setup lang="ts">
import { failureText } from "bmo-ui/app/domain/errors";
import { inject } from "vue";
import { useI18n } from "vue-i18n";

import { attachmentAddress, readAttachments } from "../../../../domain/artifact";
import { engineMessage, hostReady, openOffice } from "../../../../domain/office";

const { t, locale } = useI18n();
// Whether a console offers its title bar, under the key bmo-ui's bundle contract names.
const barOffered = inject("bmo-console-title-bar", null) !== null;

const route = useRoute();
const router = useRouter();
const documentId = computed(() => Number(route.params.id));
const attachmentId = computed(() => Number(route.params.attachment));
const frameName = `artifact-office-${useId()}`;

const form = useTemplateRef("form");
const frame = useTemplateRef("frame");
const name = ref("");
const failed = ref("");
const loaded = ref(false);

let generation = 0;

async function open(): Promise<void> {
  const mine = ++generation;

  failed.value = "";
  loaded.value = false;

  if (!Number.isSafeInteger(documentId.value) || !Number.isSafeInteger(attachmentId.value)) {
    failed.value = t("artifact.error.bad_id");
    return;
  }

  try {
    const [files, session] = await Promise.all([
      readAttachments(documentId.value),
      openOffice(documentId.value, attachmentId.value, String(locale.value).split("-")[0] ?? "en")
    ]);

    if (mine !== generation) return;

    name.value = files.find((file) => file.id === attachmentId.value)?.name ?? "";
    await nextTick();

    const posted = form.value;

    if (posted === null) return;

    posted.action = session.action;
    (posted.elements.namedItem("access_token") as HTMLInputElement).value = session.accessToken;
    (posted.elements.namedItem("access_token_ttl") as HTMLInputElement).value = String(session.accessTokenTtl);
    posted.submit();
  } catch (error) {
    if (mine === generation) failed.value = failureText(error, t("artifact.error.file_open_failed"));
  }
}

// Only the engine's page in this frame is heard: once its frame stands it is told the screen listens, and the
// skeleton gives way to the engine's own page.
function onMessage(event: MessageEvent): void {
  const window_ = frame.value?.contentWindow ?? null;

  if (window_ === null || event.source !== window_ || event.origin !== window.location.origin) return;

  const message = engineMessage(event.data);

  if (message === "frame-ready") {
    window_.postMessage(hostReady(), window.location.origin);
    loaded.value = true;
  }
}

// The way back goes to the document the file is kept in, as the reader came from it where they did.
function goBack(): void {
  const before = window.history.state?.back;

  if (before === `/artifact/${documentId.value}`) router.back();
  else void router.push(`/artifact/${documentId.value}`);
}

watch([documentId, attachmentId], () => void open());

onMounted(() => {
  window.addEventListener("message", onMessage);
  void open();
});

onBeforeUnmount(() => window.removeEventListener("message", onMessage));
</script>
