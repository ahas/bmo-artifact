<template>
  <!-- The front page fills the panel's width, as a dashboard does; the list keeps the reading column. -->
  <UDashboardPanel id="artifact-documents" :ui="front ? { body: '[&>*]:max-w-none' } : undefined">
    <template #header>
      <!-- Under a console that offers its title bar the console draws it; alone, the screen draws its own. -->
      <UDashboardNavbar v-if="!barOffered" :title="$t('artifact.title.screen')" icon="i-material-symbols-archive-outline" />

      <!-- The search takes what width the row has, and the filters and the reread keep theirs. A bar short of the
           room every bar gathers under folds the filters into one popover at its end. -->
      <UDashboardToolbar ref="bar" :ui="{ left: 'min-w-0 flex-1', right: 'shrink-0' }" data-list-bar>
        <template #left>
          <HintTip v-if="!front" class="flex" :text="$t('artifact.action.back')" press>
            <UButton to="/artifact" size="sm" color="neutral" variant="ghost" icon="i-material-symbols-arrow-back" :aria-label="$t('artifact.action.back')" data-to-front />
          </HintTip>
          <UInput
            v-model="typed"
            size="sm"
            class="min-w-0 flex-1"
            icon="i-material-symbols-search"
            :placeholder="$t('artifact.placeholder.search')"
            :aria-label="$t('artifact.aria.search')"
            :maxlength="DOCUMENTS_PHRASE_LIMIT"
            :loading="loading && searched !== ''"
            :ui="{ trailing: 'pe-1' }"
            @update:model-value="settleSearch"
          >
            <template v-if="typed !== ''" #trailing>
              <UTooltip :text="$t('artifact.action.clear_search')">
                <UButton icon="i-material-symbols-close" color="neutral" variant="ghost" size="sm" :aria-label="$t('artifact.action.clear_search')" @click="clearSearch" />
              </UTooltip>
            </template>
          </UInput>
        </template>

        <template #right>
          <span v-if="loading && loaded" role="status" class="sr-only">{{ $t("artifact.status.refreshing") }}</span>

          <template v-if="!front && !gathered">
            <ChoiceSelect
              v-for="filter in filters"
              :key="filter.key"
              :model-value="filter.chosen"
              :items="filter.choices"
              value-key="value"
              size="sm"
              color="neutral"
              variant="ghost"
              :aria-label="filter.name"
              class="w-auto"
              :content="{ align: 'end' }"
              :data-filter="filter.key"
              @update:model-value="filter.hold"
            />
          </template>

          <UTooltip :text="$t('artifact.action.refresh')">
            <UButton size="sm" color="neutral" variant="ghost" icon="i-material-symbols-refresh" :loading="front ? frontLoading : loading" :aria-label="$t('artifact.action.refresh')" @click="reread" />
          </UTooltip>

          <UPopover v-if="!front && gathered" v-model:open="filtersOpen" :content="{ align: 'end' }">
            <UTooltip :text="$t('artifact.label.filters')">
              <UButton
                size="sm"
                color="neutral"
                :variant="narrowed ? 'soft' : 'ghost'"
                square
                icon="i-material-symbols-filter-list"
                :aria-label="$t('artifact.label.filters')"
                data-filters
              />
            </UTooltip>

            <template #content>
              <div class="flex flex-col gap-3 p-3" data-filter-popover>
                <UFormField v-for="filter in filters" :key="filter.key" :label="filter.name">
                  <ChoiceSelect
                    :model-value="filter.chosen"
                    :items="filter.choices"
                    value-key="value"
                    size="sm"
                    color="neutral"
                    class="w-full"
                    :content="{ align: 'end' }"
                    :data-filter="filter.key"
                    @update:model-value="(value: string) => fromPopover(() => filter.hold(value))"
                  />
                </UFormField>
              </div>
            </template>
          </UPopover>
        </template>
      </UDashboardToolbar>
    </template>

    <template #body>
      <ArtifactFront v-if="front" ref="frontPage" />

      <div v-else class="flex flex-col gap-3" data-documents-list>
        <ArtifactTagLine v-if="tagLine.length > 0" :tags="tagLine" :pressed="pressed" @toggle="toggleTag" />
        <p v-if="tagsFailed !== ''" role="alert" class="text-sm text-error">{{ tagsFailed }}</p>

        <div v-if="failed !== ''" role="alert" class="flex flex-wrap items-center gap-2">
          <p class="text-sm text-error">{{ failed }}</p>
          <UButton class="ms-auto" size="sm" color="neutral" variant="subtle" icon="i-material-symbols-refresh" :label="$t('artifact.action.refresh')" :loading="loading" @click="reread" />
        </div>

        <ContentSkeleton v-else-if="!loaded" :rows="4" listClass="flex flex-col gap-2" :label="$t('artifact.status.document_loading')">
          <ArtifactRowSkeleton />
        </ContentSkeleton>
        <EmptyState v-else-if="items.length === 0 && !loading" :text="emptyText" />

        <ul :aria-busy="loading" class="flex flex-col gap-2">
          <!-- The whole row opens its document through the title's link stretched over it, and the number
               stands above that link, so pressing it copies the number and opens nothing. -->
          <li v-for="item in items" :key="item.id">
            <div class="relative flex items-start gap-3 rounded-lg border border-default px-4 py-3 transition-colors hover:bg-elevated/50 active:bg-accented/50">
              <ArtifactCoverPicture
                v-if="item.hasPicture && !unpictured.has(item.id)"
                :address="pictureAddress(item.id)"
                class="size-16 shrink-0 rounded-md border border-default bg-elevated sm:size-20"
                @error="unpictured.add(item.id)"
              />

              <div class="flex min-w-0 flex-1 flex-col gap-2">
                <NuxtLink :to="`/artifact/${item.id}`" class="line-clamp-2 text-sm font-medium break-words text-highlighted before:absolute before:inset-0 before:rounded-lg before:content-['']">
                  <SearchText :text="item.title" :query="searched" />
                </NuxtLink>
                <p v-if="item.description !== null" class="line-clamp-2 text-sm break-words text-muted"><SearchText :text="item.description" :query="searched" /></p>

                <!-- A row carries at most four badges, its kind, its category, what it lacks and whether it is public; its other
                     labels are search metadata and stand in the document's own view (docs/artifact.md, 「Where a person
                     reads it」). -->
                <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                  <UTooltip :text="copiedId === item.id ? $t('common.status.copied') : $t('artifact.action.copy_number')">
                    <button
                      type="button"
                      class="relative rounded-sm text-sm font-medium tabular-nums text-muted hover:text-highlighted"
                      :aria-label="`${$t('artifact.action.copy_number')} ${numberText(item.id)}`"
                      data-number
                      @click="copyNumber(item.id)"
                    >
                      <SearchText :text="numberText(item.id)" :query="searched" />
                    </button>
                  </UTooltip>
                  <UBadge color="neutral" variant="outline" size="sm" :label="kindLabel(item.kind)" />
                  <UBadge
                    v-if="categoryOf(item) !== null"
                    color="info"
                    variant="soft"
                    size="sm"
                    class="max-w-full"
                    :label="categoryLabel(categoryOf(item)!)"
                    data-category
                  />
                  <ArtifactLackMark :document="item" />
                  <UTooltip v-if="book !== null && (item.permission ?? null) === null" :text="$t('artifact.tag.title')">
                    <UButton
                      class="relative"
                      size="sm"
                      color="neutral"
                      variant="ghost"
                      square
                      icon="i-material-symbols-sell-outline"
                      :aria-label="`${$t('artifact.tag.title')} ${numberText(item.id)}`"
                      data-tag-edit
                      @click="openTags(item)"
                    />
                  </UTooltip>
                  <span v-if="item.attachmentCount > 0" class="text-sm text-muted tabular-nums">
                    {{ $t("artifact.label.files_count", { n: countText(item.attachmentCount) }) }}
                  </span>
                  <!-- Right of the day, whether the document is public: a live link to it makes it public, until the
                       day the link ends where it has one; with no link it is private. The two keep to the row's
                       trailing edge together, the badge going under the day where the row runs out of width. -->
                  <span class="ms-auto flex min-w-0 flex-wrap items-center justify-end gap-x-2 gap-y-1">
                    <span class="text-sm tabular-nums text-muted">{{ formatStamp(Math.floor(item.createdAt / 1000)) }}</span>
                    <UBadge
                      v-if="shares?.has(item.id)"
                      color="primary"
                      variant="subtle"
                      size="sm"
                      icon="i-material-symbols-public"
                      class="max-w-full"
                      :label="visibilityLabel(shareEnd(shares!.get(item.id)!))"
                      data-shared
                    />
                    <UBadge
                      v-else-if="shares !== null"
                      color="neutral"
                      variant="outline"
                      size="sm"
                      icon="i-material-symbols-lock-outline"
                      :label="$t('artifact.label.private')"
                      data-private
                    />
                  </span>
                </span>
                <span v-if="tagsOfDocument(item).length > 0" class="flex min-w-0 flex-wrap gap-1">
                  <ArtifactTagChip v-for="tag in tagsOfDocument(item)" :key="tag.id" :tag="tag" />
                </span>
              </div>
            </div>
          </li>
        </ul>

        <NextPageFoot v-if="loaded" inset="" :more="more" :busy="loading" :next="readMore" :failed-words="$t('artifact.error.list_failed')" :loading-label="$t('artifact.status.document_loading')" list-class="flex flex-col gap-2">
          <ArtifactRowSkeleton />
        </NextPageFoot>

        <ArtifactTagPicker v-model:open="tagsOpen" :book="book" :document="tagged" @saved="tagsSaved" />
      </div>
    </template>
  </UDashboardPanel>
</template>

<script setup lang="ts">
import { useBarGathers } from "bmo-ui/app/domain/actionbar";
import { failureText } from "bmo-ui/app/domain/errors";
import { useListPlace } from "bmo-ui/app/domain/list-place";
import { countText } from "bmo-ui/app/domain/numbers";
import { formatShortDay, formatStamp } from "bmo-ui/app/domain/time";
import { inject } from "vue";
import { useI18n } from "vue-i18n";

import { DOCUMENTS_PAGE_SIZE, DOCUMENTS_PHRASE_LIMIT } from "../../../shared/config";
import { pictureAddress, readDocuments, readLabelValues, readLiveShares, useKinds } from "../../domain/artifact";
import { copyText } from "../../domain/copy";
import { CATEGORY_LABEL, STANDING_CATEGORIES, categoryFilter, categoryOf, numberText } from "../../domain/document-view";
import { useDocumentWords } from "../../domain/document-words";
import { carriedTags, everyTag, listNarrowing, pressTag, readTagBook, releaseGone, tagIdsOf, tagsOf } from "../../domain/tags";

import type { Narrowing, TagBook } from "../../domain/tags";
import type { ArtifactDocument, ArtifactLabelValue, ArtifactShare } from "../../../shared/types";

// The front page while the address narrows nothing (docs/artifact.md, 「The front page」), and otherwise the documents
// the service keeps, newest first, narrowed by kind, category, project and tag, and found by a phrase; each narrowing is held in
// the address, so a reload or a shared address shows the same list. The bar stands over both, so a phrase typed on
// the front page turns it into the list with the field keeping the focus.

const { t } = useI18n();
// Whether a console offers its title bar, under the key bmo-ui's bundle contract names.
const barOffered = inject("bmo-console-title-bar", null) !== null;
const route = useRoute();
const router = useRouter();
const kinds = useKinds();
// Whether the bar is short of the room every bar gathers under, read off the bar itself and not the window.
const bar = useTemplateRef<{ $el: HTMLElement }>("bar");
const gathered = useBarGathers(() => bar.value?.$el);

const ALL = "all";
// The address's word for the list narrowed by nothing.
const LIST_VIEW = "list";
const typed = ref("");
const searched = ref("");
const kindChoice = ref(ALL);
const categoryChoice = ref(ALL);
const projectChoice = ref(ALL);
// The reader's tags and projects, null until they are read and where no project service stands.
const book = shallowRef<TagBook | null>(null);
const tagsFailed = ref("");
// The tags of the line that are on.
const pressed = ref<string[]>([]);
const tagged = ref<ArtifactDocument | null>(null);
const tagsOpen = ref(false);
// Whether the address names the list though it narrows nothing.
const listView = ref(false);
// The categories the documents carry, the most carried first; a list read with none of them offers the
// filter's one choice of every category rather than failing.
const categories = ref<ArtifactLabelValue[]>([]);
// The document whose number was just copied, said so in its tooltip for a moment.
const copiedId = ref<number | null>(null);
let copiedFor: ReturnType<typeof setTimeout> | null = null;

const items = ref<ArtifactDocument[]>([]);
const more = ref(false);
const loading = ref(false);
const loaded = ref(false);
const failed = ref("");
// The documents whose cover picture did not load, each left without one rather than drawn broken.
const unpictured = ref(new Set<number>());
// The live links by the document each opens, read beside every reading of the list. Until they are read, and where
// reading them failed, no row says whether it is public, rather than calling every document private.
const shares = ref<Map<number, ArtifactShare> | null>(null);

// When a link ends, in the seconds the share words read, or null for a link with no end.
function shareEnd(link: ArtifactShare): number | null {
  return link.expiresAt === null ? null : Math.floor(link.expiresAt / 1000);
}

// What a document with a live link is: public, and public until the day its link ends where it has one. The
// day is named, never the time left, which reads a day short or long as the hours turn.
function visibilityLabel(end: number | null): string {
  return end === null ? t("artifact.label.public") : t("artifact.label.public_until", { date: formatShortDay(t, end) });
}
let generation = 0;

onScopeDispose(() => {
  generation++;
  if (copiedFor !== null) clearTimeout(copiedFor);
});

const { kindLabel, categoryLabel } = useDocumentWords(kinds);

// The categories offered, the one held in the address among them though no document carries it now.
const categoryChoices = computed(() => {
  const words = categories.value.map((category) => category.value);

  if (categoryChoice.value !== ALL && !words.includes(categoryChoice.value)) words.push(categoryChoice.value);

  return [{ label: t("artifact.label.all_categories"), value: ALL }, ...words.map((word) => ({ label: categoryLabel(word), value: word }))];
});

async function copyNumber(id: number): Promise<void> {
  if (!(await copyText(numberText(id)))) return;

  copiedId.value = id;
  if (copiedFor !== null) clearTimeout(copiedFor);
  copiedFor = setTimeout(() => {
    copiedFor = null;
    copiedId.value = null;
  }, 1500);
}

// The list's first filter: every kind in the catalogue, then the four standing categories at once,
// however few documents carry them. A kind's choice narrows the list by kind and a standing category's
// by its label, the store every category keeps; one choice stands chosen at a time.
const typeChoices = computed(() => [
  { label: t("artifact.label.all_kinds"), value: ALL },
  ...kinds.value.map((kind) => ({ label: kindLabel(kind.name), value: kind.name })),
  ...STANDING_CATEGORIES.map((word) => ({ label: categoryLabel(word), value: categoryFilter(word) }))
]);

// What the filter stands chosen: the kind where one narrows the list, else one of the standing categories
// where the category label carries one, else all.
const typeChoice = computed(() => {
  if (kindChoice.value !== ALL) return kindChoice.value;
  return STANDING_CATEGORIES.includes(categoryChoice.value) ? categoryFilter(categoryChoice.value) : ALL;
});

// Whether a filter narrows the list, which the filter popover's button stands pressed for.
const narrowed = computed(() => kindChoice.value !== ALL || categoryChoice.value !== ALL || projectChoice.value !== ALL);
// Whether the front page stands: the address narrows nothing and names no list.
const front = computed(() => !narrowed.value && searched.value === "" && !listView.value);
const frontPage = useTemplateRef<{ read: () => Promise<void>; loading: boolean }>("frontPage");
const frontLoading = computed(() => frontPage.value?.loading ?? false);

// A reader back from a document finds the front page or the list at the place they left it: the panel's body is what
// scrolls, read by what it holds, since the panel stands as more than one element.
useListPlace("artifact-documents", () => document.querySelector<HTMLElement>('[data-slot="body"]:has(> [data-front], > [data-documents-list])'));

const projectChoices = computed(() => [
  { label: t("artifact.label.all_projects"), value: ALL },
  ...(book.value?.projects ?? []).map((one) => ({ label: one.name, value: one.project }))
]);

// The tags over the list: the reader's own, and those of the project the list is narrowed to.
const tagLine = computed(() => (book.value === null ? [] : [...book.value.own, ...tagsOf(book.value, projectChoice.value)]));
const knownTags = computed(() => everyTag(book.value));

function tagsOfDocument(document: ArtifactDocument) {
  return carriedTags(knownTags.value, tagIdsOf(document));
}

function openTags(document: ArtifactDocument): void {
  tagged.value = document;
  tagsOpen.value = true;
}

// The row takes the tags saved on it; a list narrowed by tags is read again, as the document may have left it.
function tagsSaved(saved: ArtifactDocument): void {
  items.value = items.value.map((item) => (item.id === saved.id ? { ...item, labels: saved.labels } : item));
  if (pressed.value.length > 0) void read();
}

function toggleTag(id: string): void {
  if (book.value === null) return;

  pressTag(book.value, projectChoice.value === ALL ? null : projectChoice.value, id);
  void read();
}

// The tags and projects, read once for the screen and again at a reread.
let bookRead: Promise<TagBook | null> | null = null;

function readBook(): Promise<TagBook | null> {
  bookRead ??= readTagBook().then(
    (read) => {
      book.value = read;
      tagsFailed.value = "";
      if (read !== null) releaseGone(read);

      return read;
    },
    (error: unknown) => {
      bookRead = null;
      tagsFailed.value = failureText(error, t("artifact.tag.read_failed"));
      throw error;
    }
  );

  return bookRead;
}

// The filters, each a select of its choices named by its name, standing in the bar where it has the room and
// under their names in the filter popover where it gathers.
const filters = computed(() => [
  { key: "kind", name: t("artifact.aria.kind"), choices: typeChoices.value, chosen: typeChoice.value, hold: holdToType },
  { key: "category", name: t("artifact.aria.category"), choices: categoryChoices.value, chosen: categoryChoice.value, hold: holdToCategory },
  ...(book.value === null || book.value.projects.length === 0
    ? []
    : [{ key: "project", name: t("artifact.aria.project"), choices: projectChoices.value, chosen: projectChoice.value, hold: holdToProject }])
]);

const emptyText = computed(() => {
  if (searched.value !== "") return t("artifact.status.no_match", { phrase: searched.value });

  return pressed.value.length > 0 || projectChoice.value !== ALL ? t("artifact.status.no_filtered") : t("artifact.status.no_documents");
});

// The label the list is narrowed by: the category chosen, where one is.
function listedLabel(): string | undefined {
  return categoryChoice.value === ALL ? undefined : categoryFilter(categoryChoice.value);
}

// The list's first page under the narrowing, with the shares and the categories the rows and the filter read.
async function read(): Promise<void> {
  const mine = ++generation;

  loading.value = true;
  failed.value = "";

  void readLiveShares().then(
    (links) => {
      if (mine === generation) shares.value = links;
    },
    () => undefined
  );
  void readLabelValues(CATEGORY_LABEL).then(
    (words) => {
      if (mine === generation) categories.value = words;
    },
    () => undefined
  );

  try {
    const narrow = await listNarrowing(projectChoice.value === ALL ? null : projectChoice.value, readBook);

    if (mine !== generation) return;

    if (narrow === null) {
      projectChoice.value = ALL;
      hold();
      return;
    }

    narrowedBy = narrow;
    pressed.value = narrow.tags?.split(",") ?? [];
    // A project that links no document has an empty list, which the service need not be asked for.
    const page = narrow.ids === "" ? { items: [], more: false } : await readDocuments(listAsk());

    if (mine !== generation) return;

    items.value = page.items;
    more.value = page.more;
    loaded.value = true;
  } catch (error) {
    if (mine !== generation) return;

    failed.value = failureText(error, t("artifact.error.list_failed"));
    // What is shown was not narrowed to the project chosen, so none of it stands under its name.
    if (projectChoice.value !== ALL) {
      items.value = [];
      more.value = false;
    }
  } finally {
    if (mine === generation) loading.value = false;
  }
}

// The narrowing held in the address; the list is read again once the address takes it (fromAddress).
function hold(): void {
  const narrowing = {
    ...(searched.value === "" ? {} : { q: searched.value }),
    ...(kindChoice.value === ALL ? {} : { kind: kindChoice.value }),
    ...(categoryChoice.value === ALL ? {} : { category: categoryChoice.value }),
    ...(projectChoice.value === ALL ? {} : { project: projectChoice.value })
  };

  void router.replace({ query: { ...narrowing, ...(listView.value ? { view: LIST_VIEW } : {}) } });
}

// The narrowing the address holds, taken in: as the screen opens, and whenever the address moves, by the screen's
// own hold or by a link pressed, such as a section's link to its kind. A phrase still being typed is left in the field
// while the address holds the one it settled on.
function fromAddress(): void {
  const query = route.query;
  const phrase = typeof query.q === "string" ? query.q : "";

  if (phrase.trim() !== searched.value) {
    typed.value = phrase;
    searched.value = phrase.trim();
  }

  kindChoice.value = typeof query.kind === "string" ? query.kind : ALL;
  categoryChoice.value = typeof query.category === "string" ? query.category : ALL;
  projectChoice.value = typeof query.project === "string" ? query.project : ALL;
  listView.value = query.view === LIST_VIEW;
}

// The list read afresh from its first page whenever the address narrows it.
function showAddressed(): void {
  if (!front.value) void read();
}

// A list entered from the front page stands as a skeleton until it has read, never as the list it last showed: it is
// emptied the moment the front page gives way, before anything is drawn.
watch(
  front,
  (isFront, wasFront) => {
    if (!isFront && wasFront !== false) {
      items.value = [];
      loaded.value = false;
    }
  },
  { flush: "sync" }
);

// The list is asked again once typing has paused, so a phrase is not searched a letter at a time.
let settling: ReturnType<typeof setTimeout> | null = null;

function settleSearch(): void {
  if (settling !== null) clearTimeout(settling);

  settling = setTimeout(() => {
    settling = null;
    searched.value = typed.value.trim();
    hold();
  }, 300);
}

function clearSearch(): void {
  if (settling !== null) clearTimeout(settling);
  settling = null;
  typed.value = "";
  searched.value = "";
  hold();
}

// The filter's choice: a `category:<word>` value narrows by the category label and a kind name by kind.
// The choice replaces the narrowing, as one select holds one choice.
function holdToType(value: string): void {
  if (value.startsWith(`${CATEGORY_LABEL}:`)) {
    kindChoice.value = ALL;
    categoryChoice.value = value.slice(CATEGORY_LABEL.length + 1);
  } else {
    kindChoice.value = value;
    categoryChoice.value = ALL;
  }
  hold();
}

function holdToCategory(value: string): void {
  categoryChoice.value = value;
  hold();
}

function holdToProject(value: string): void {
  projectChoice.value = value;
  hold();
}

// Whether the gathered bar's filter popover stands open.
const filtersOpen = ref(false);

// A choice made in the filter popover puts the popover away before the address takes it: the narrowing must
// land on the list's own history entry, never on the one the popover's back step stands on, which Back would
// take away with it.
function fromPopover(choose: () => void): void {
  filtersOpen.value = false;
  choose();
}

function reread(): void {
  bookRead = null;
  if (front.value) void frontPage.value?.read();
  else void read();
}

// The tags and numbers the first page was narrowed by, which every next page asks for too.
let narrowedBy: Narrowing = {};

// What the list asks of the service: the narrowing, and the document a page starts before where it is a next page.
function listAsk(before?: number): Parameters<typeof readDocuments>[0] {
  return {
    kind: kindChoice.value === ALL ? undefined : kindChoice.value,
    label: listedLabel(),
    q: searched.value === "" ? undefined : searched.value,
    ...narrowedBy,
    before,
    limit: DOCUMENTS_PAGE_SIZE
  };
}

// One page more, before the last document held, read as the list's end comes into view; a failure is thrown to the
// foot, which keeps the documents already read and offers the retry in the failed page's place.
async function readMore(): Promise<void> {
  const before = items.value[items.value.length - 1]?.id;
  const mine = generation;

  if (before === undefined) return;

  const page = await readDocuments(listAsk(before));

  if (mine !== generation) return;

  items.value = [...items.value, ...page.items];
  more.value = page.more;
}

useHead({ title: computed(() => t("artifact.title.screen")) });

watch(
  () => route.query,
  () => {
    // The address of the screen this one gives way to is none of its own.
    if (route.name !== "artifact") return;

    fromAddress();
    showAddressed();
  }
);

fromAddress();

onMounted(showAddressed);

onScopeDispose(() => {
  if (settling !== null) clearTimeout(settling);
});
</script>
