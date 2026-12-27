<script setup lang="ts">
import {
  computed, markRaw, onMounted, onUnmounted, provide, reactive, ref, watch,
} from 'vue';
import {
  ChevronLeft,
} from '@lucide/vue';
import {
  routerSymbol, useRouter, type Route,
} from '@/client/app/router';
import {
  usePageLoader,
} from '@/client/app';
import TdKbdShortcut from '@/client/theme-default/components/TdKbdShortcut.vue';
import {
  TdKeyName,
} from '@/client/theme-default/utils/keys';
import type {
  PageModule,
  DirectoryEntry,
} from '@/shared';
import {
  isCardDue,
  useGlossaryReviewStore,
  type CardState,
} from '@/client/theme-default/composables/glossary/useGlossaryReviewStore';

const {
  items,
} = defineProps<{
  /** All glossary entries available for review */
  items: DirectoryEntry[];
}>();

const emit = defineEmits<{
  close: [];
}>();

const realRouter = useRouter();
const loadPageModule = usePageLoader();
const {
  getCardStates, reviewEntry,
} = useGlossaryReviewStore();

// Provide a mock router so page components don't clobber the real route.data
const mockRoute = reactive<Route>({
  path: '/',
  hash: '',
  query: '',
  contentSfc: undefined,
  data: {
    frontmatter: {},
    headings: [],
    title: '',
    titleHtml: '',
    filepath: '',
  },
});

provide(routerSymbol, {
  route: mockRoute,
  go: (href, options) => realRouter.go(href, options),
});

// History entries track whether the item was re-queued (graded "again")
// so goBack can remove the duplicate from the queue
interface HistoryEntry extends QueueEntry {
  requeued: boolean;
}

interface QueueEntry {
  url: string;
  source: 'new' | 'due';
}

const queue = ref<QueueEntry[]>([]);
const history = ref<HistoryEntry[]>([]);
const revealed = ref(false);
const done = ref(false);
const studied = ref(0);
const cardStates = ref<Map<string, CardState>>(new Map());
const pageModule = ref<PageModule | undefined>();
const loading = ref(false);

const currentEntry = computed(() => queue.value[0]);
const currentItem = computed(() =>
  items.find((item) => item.url === currentEntry.value?.url));

// position and total are stable: "again" shifts front + pushes back (net 0 on queue.length)
const position = computed(() => studied.value + 1);
const totalCount = computed(() => studied.value + queue.value.length);

const currentCardState = computed(() =>
  currentEntry.value ? cardStates.value.get(currentEntry.value.url) : undefined);

function close () {
  emit('close');
}

function goBack () {
  if (history.value.length === 0) return;

  const entry = history.value.pop()!;

  if (entry.requeued) {
    // Remove the re-queued copy from the end of the queue
    const duplicateIndex = queue.value.findLastIndex((queued) => queued.url === entry.url);

    if (duplicateIndex !== -1) queue.value.splice(duplicateIndex, 1);
  } else {
    studied.value = Math.max(0, studied.value - 1);
  }

  queue.value.unshift({
    url: entry.url,
    source: entry.source,
  });
  revealed.value = false;
  done.value = false;
  pageModule.value = undefined;
  loadCurrentPage();
}

// SM-2 quality: 0=again, 2=good
async function grade (quality: number) {
  if (!revealed.value || queue.value.length === 0) return;

  const entry = queue.value.shift()!;

  if (quality === 0) {
    // Push to history with requeued flag so goBack can undo
    history.value.push({
      ...entry,
      requeued: true,
    });
    queue.value.push({
      url: entry.url,
      source: 'due',
    });
  } else {
    history.value.push({
      ...entry,
      requeued: false,
    });
    studied.value++;
  }

  const next = await reviewEntry(entry.url, quality);

  cardStates.value.set(entry.url, next);
  revealed.value = false;
  pageModule.value = undefined;

  if (queue.value.length === 0) {
    done.value = true;
  } else {
    loadCurrentPage();
  }
}

function gradeAgain () {
  grade(0);
}

function gradeGood () {
  grade(2);
}

function handleKeydown (event: KeyboardEvent) {
  // Block all other keyboard shortcuts while the overlay is open
  event.stopPropagation();

  if (event.metaKey || event.ctrlKey || event.altKey) return;

  if (event.key === 'Escape') {
    event.preventDefault();
    close();

    return;
  }

  if (event.key === ' ' && event.shiftKey) {
    event.preventDefault();
    goBack();

    return;
  }

  if (done.value || queue.value.length === 0) return;

  if (event.key === ' ') {
    event.preventDefault();

    if (revealed.value) {
      grade(2);
    } else {
      reveal();
    }
  }
}

async function loadCurrentPage () {
  if (!loadPageModule || !currentItem.value) return;

  loading.value = true;
  pageModule.value = undefined;

  try {
    const loaded = await loadPageModule(currentItem.value.url);

    pageModule.value = loaded
      ? {
        ...loaded,
        default: markRaw(loaded.default),
      }
      : undefined;
  } finally {
    loading.value = false;
  }
}

function reveal () {
  if (!revealed.value && 0 < queue.value.length) {
    revealed.value = true;
  }
}

// Close when user navigates away via a link in the content
watch(() => realRouter.route.path, () => emit('close'));

onMounted(async () => {
  document.addEventListener('keydown', handleKeydown, true);
  document.body.style.overflow = 'hidden';

  const states = await getCardStates(items.map((item) => item.url));

  cardStates.value = states;

  // Due items first, then new items - fall back to all if nothing scheduled
  let entries: QueueEntry[] = [];

  for (const item of items) {
    const state = states.get(item.url);

    if (!state) {
      entries.push({
        url: item.url,
        source: 'new',
      });
    } else if (isCardDue(state)) {
      entries.push({
        url: item.url,
        source: 'due',
      });
    }
  }

  if (entries.length === 0) {
    entries = items.map((item) => ({
      url: item.url,
      source: 'due' as const,
    }));
  }

  queue.value = entries;
  loadCurrentPage();
});

onUnmounted(() => {
  document.removeEventListener('keydown', handleKeydown, true);
  document.body.style.overflow = '';
});
</script>

<template>
  <Teleport to="body">
    <div class="td-glossary-study">
      <!-- Top bar -->
      <header class="td-glossary-study-top">
        <button
          type="button"
          class="td-glossary-study-back"
          @click="close"
        >
          <ChevronLeft
            :size="16"
            aria-hidden="true"
          />
          Back to note
          <TdKbdShortcut :keys="[TdKeyName.Escape]" />
        </button>
        <span class="td-glossary-study-where">Glossary · Review</span>
        <span
          class="td-glossary-study-spacer"
          aria-hidden="true"
        />
      </header>

      <!-- Main card -->
      <main class="td-glossary-study-main">
        <div
          v-if="!done && currentItem"
          class="td-glossary-study-card"
        >
          <!-- Foreground: schema label + title + metadata -->
          <div class="td-glossary-study-front">
            <div class="td-glossary-study-schema">
              {{ currentItem.schema ?? 'Entry' }}
            </div>
            <h1 class="td-glossary-study-title">
              {{ currentItem.name }}
            </h1>
            <div class="td-glossary-study-meta">
              <span
                v-if="currentCardState"
                class="td-glossary-study-reviewed"
              >Reviewed {{ currentCardState.repetitions }}*</span>
              <div
                v-if="currentItem.tags && currentItem.tags.length > 0"
                class="td-glossary-study-tags"
              >
                <span
                  v-for="tag in currentItem.tags"
                  :key="tag"
                  class="td-glossary-study-tag"
                >{{ tag }}</span>
              </div>
            </div>
          </div>

          <!-- Background: rendered page content -->
          <div
            v-if="revealed"
            class="td-glossary-study-back"
          >
            <hr class="td-glossary-study-divider">
            <div
              v-if="loading"
              class="td-glossary-study-loading"
            >
              Loading...
            </div>
            <div
              v-else-if="pageModule"
              class="td-glossary-study-content"
            >
              <component :is="pageModule.default" />
            </div>
            <div
              v-else
              class="td-glossary-study-loading"
            >
              Content unavailable
            </div>
          </div>
        </div>

        <!-- Done -->
        <div
          v-if="done"
          class="td-glossary-study-done"
        >
          <h1 class="td-glossary-study-done-title">
            All caught up
          </h1>
          <p class="td-glossary-study-done-text">
            You've reviewed {{ studied }} {{ studied === 1 ? 'entry' : 'entries' }}.
          </p>
          <button
            type="button"
            class="td-glossary-study-done-btn"
            @click="close"
          >
            Back to note
          </button>
        </div>
      </main>

      <!-- Footer -->
      <footer
        v-if="!done"
        class="td-glossary-study-footer"
      >
        <p class="td-glossary-study-counts">
          {{ position }} / {{ totalCount }}
        </p>

        <button
          v-if="!revealed"
          type="button"
          class="td-glossary-study-show-btn"
          @click="reveal"
        >
          Show content
          <TdKbdShortcut :keys="[TdKeyName.Space]" />
        </button>

        <div
          v-else
          class="td-glossary-study-grades"
        >
          <button
            type="button"
            class="td-glossary-study-grade-btn td-glossary-study-grade-again"
            @click="gradeAgain"
          >
            Again
          </button>
          <button
            type="button"
            class="td-glossary-study-grade-btn td-glossary-study-grade-good"
            @click="gradeGood"
          >
            Got it
            <TdKbdShortcut :keys="[TdKeyName.Space]" />
          </button>
        </div>

        <button
          v-if="history.length > 0"
          type="button"
          class="td-glossary-study-back-btn"
          @click="goBack"
        >
          <TdKbdShortcut
            :keys="[
              TdKeyName.Shift,
              TdKeyName.Space,
            ]"
          />
          Previous
        </button>
      </footer>
    </div>
  </Teleport>
</template>

<style scoped>
.td-glossary-study {
  position: fixed;
  inset: 0;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  background: var(--color-td-bg);
  container-type: inline-size;
  container-name: td-glossary-study;
}

/* Top bar */
.td-glossary-study-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 20px 32px;
  flex-shrink: 0;
}

.td-glossary-study-back {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0;
  border: none;
  background: none;
  font: inherit;
  font-size: 14px;
  color: var(--color-td-ink-4);
  cursor: pointer;
}

.td-glossary-study-back:hover {
  color: var(--color-td-ink);
}

.td-glossary-study-where {
  font-size: 13px;
  color: var(--color-td-ink-4);
}

.td-glossary-study-spacer {
  width: 130px;
}

/* Main */
.td-glossary-study-main {
  flex: 1;
  display: flex;
  justify-content: center;
  overflow-y: auto;
  padding: 48px 24px 32px;
}

.td-glossary-study-card {
  width: 100%;
  max-width: 720px;
}

/* Front face */
.td-glossary-study-front {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.td-glossary-study-schema {
  font-family: var(--font-mono);
  font-size: var(--font-size-td-2xs);
  font-weight: 500;
  letter-spacing: var(--tracking-td-wide);
  text-transform: uppercase;
  color: var(--color-td-accent);
}

.td-glossary-study-title {
  margin: 0;
  font-family: var(--font-serif, Georgia, serif);
  font-weight: 400;
  font-size: 36px;
  line-height: 1.25;
  letter-spacing: -0.01em;
  color: var(--color-td-ink);
}

.td-glossary-study-meta {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 4px;
}

.td-glossary-study-reviewed {
  font-family: var(--font-mono);
  font-size: var(--font-size-td-2xs);
  color: var(--color-td-tip);
}

.td-glossary-study-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.td-glossary-study-tag {
  border: 1px solid var(--color-td-line-soft);
  background: var(--color-td-bg);
  padding: 1px 8px;
  border-radius: 999px;
  font-size: var(--font-size-td-2xs);
  color: var(--color-td-ink-4);
}

/* Divider */
.td-glossary-study-divider {
  border: 0;
  border-top: 1px solid var(--color-td-line-soft);
  margin: 32px 0;
}

/* Back face */
.td-glossary-study-back {
  animation: td-glossary-study-fade 160ms ease-out;
}

@keyframes td-glossary-study-fade {
  from { opacity: 0; }
  to { opacity: 1; }
}

@media (prefers-reduced-motion: reduce) {
  .td-glossary-study-back {
    animation: none;
  }
}

.td-glossary-study-loading {
  font-size: var(--font-size-td-sm);
  color: var(--color-td-ink-4);
  font-style: italic;
}

.td-glossary-study-content {
  font-size: var(--font-size-td-base);
  line-height: var(--leading-td-normal);
}

/* Footer */
.td-glossary-study-footer {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 20px 32px 32px;
  flex-shrink: 0;
}

.td-glossary-study-counts {
  margin: 0;
  font-size: 14px;
  font-variant-numeric: tabular-nums;
  color: var(--color-td-ink-4);
}

/* Show content button */
.td-glossary-study-show-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
  min-width: 240px;
  min-height: 52px;
  padding: 0 24px;
  border-radius: var(--radius-td-lg);
  border: 1px solid var(--color-td-line);
  background: var(--color-td-surface);
  color: var(--color-td-ink);
  font: 500 15px var(--font-sans);
  cursor: pointer;
}

.td-glossary-study-show-btn:hover {
  background: var(--color-td-hover);
}

/* Grade buttons */
.td-glossary-study-grades {
  display: flex;
  gap: 12px;
}

.td-glossary-study-grade-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
  min-width: 160px;
  min-height: 52px;
  padding: 0 24px;
  border-radius: var(--radius-td-lg);
  border: 1px solid var(--color-td-line);
  background: var(--color-td-surface);
  color: var(--color-td-ink);
  font: 500 15px var(--font-sans);
  cursor: pointer;
}

.td-glossary-study-grade-btn:hover {
  background: var(--color-td-hover);
}

.td-glossary-study-grade-again {
  color: var(--color-td-danger);
}

.td-glossary-study-grade-good {
  background: var(--color-td-accent);
  border-color: var(--color-td-accent);
  color: #fff;
}

.td-glossary-study-grade-good:hover {
  opacity: 0.9;
  background: var(--color-td-accent);
}

/* Previous button */
.td-glossary-study-back-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 0;
  border: none;
  background: none;
  font: inherit;
  font-size: var(--font-size-td-sm);
  color: var(--color-td-ink-4);
  cursor: pointer;
}

.td-glossary-study-back-btn:hover {
  color: var(--color-td-ink);
}

/* Done */
.td-glossary-study-done {
  max-width: 520px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  text-align: center;
  padding-top: 48px;
}

.td-glossary-study-done-title {
  margin: 0;
  font-family: var(--font-serif, Georgia, serif);
  font-weight: 400;
  font-size: 32px;
}

.td-glossary-study-done-text {
  margin: 0;
  font-size: 16px;
  line-height: 1.6;
  color: var(--color-td-ink-4);
}

.td-glossary-study-done-btn {
  margin-top: 16px;
  display: inline-flex;
  align-items: center;
  min-height: 48px;
  padding: 0 24px;
  border-radius: 999px;
  border: 1px solid var(--color-td-line);
  background: none;
  color: var(--color-td-ink);
  font: inherit;
  font-size: 15px;
  cursor: pointer;
}

.td-glossary-study-done-btn:hover {
  background: var(--color-td-hover);
}

/* Touch: hide kbd hints */
@media (hover: none) and (pointer: coarse) {
  .td-glossary-study-back :deep(.td-kbd-shortcut),
  .td-glossary-study-show-btn :deep(.td-kbd-shortcut),
  .td-glossary-study-grade-good :deep(.td-kbd-shortcut),
  .td-glossary-study-back-btn :deep(.td-kbd-shortcut) {
    display: none;
  }
}

/* Mobile */
@container td-glossary-study (width < 40rem) {
  .td-glossary-study-top {
    padding: 16px 20px;
  }

  .td-glossary-study-main {
    padding: 32px 20px 24px;
  }

  .td-glossary-study-title {
    font-size: 28px;
  }

  .td-glossary-study-spacer,
  .td-glossary-study-where {
    display: none;
  }

  .td-glossary-study-show-btn,
  .td-glossary-study-grade-btn {
    min-width: 120px;
    width: calc(50% - 6px);
  }
}
</style>
