<script setup lang="ts">
import {
  Minus,
  Plus,
} from '@lucide/vue';
import {
  useTemplateRef,
} from 'vue';
import TdPdfContextMenu from './components/TdPdfContextMenu.vue';
import {
  usePdfRenderer,
} from './composables/usePdfRenderer';
import {
  usePdfZoom,
} from './composables/usePdfZoom';
import TdTooltip from '@/client/theme-default/components/TdTooltip.vue';

const {
  src = '',
} = defineProps<{
  /** PDF source URL */
  src?: string;
}>();

/* Zoom controls */
const {
  zoom,
  zoomPercent,
  zoomIn,
  zoomOut,
  zoomReset,
  onKeydown,
  onWheel,
} = usePdfZoom();

/* PDF rendering */
const pagesRef = useTemplateRef<HTMLDivElement>('pages');
const {
  errorMessage,
  pageTextDivs,
} = usePdfRenderer(pagesRef, () => src);

/* Context menu */
const contextMenuRef = useTemplateRef<InstanceType<typeof TdPdfContextMenu>>('contextMenu');

function onContextMenu (event: MouseEvent) {
  contextMenuRef.value?.open(event);
}
</script>

<template>
  <div
    class="td-pdf-shell"
    tabindex="0"
    @keydown="onKeydown"
  >
    <div
      class="td-pdf-viewer"
      @contextmenu.prevent="onContextMenu"
      @wheel="onWheel"
    >
      <div
        v-if="errorMessage"
        class="td-pdf-status is-error"
      >
        {{ errorMessage }}
      </div>

      <div
        ref="pages"
        class="td-pdf-pages"
        :style="{
          '--td-pdf-zoom': zoom,
        }"
      />
    </div>

    <div class="td-pdf-zoom">
      <TdTooltip
        text="Zoom out"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-pdf-zoom-btn"
          aria-label="Zoom out"
          @click="zoomOut"
        >
          <Minus :size="14" />
        </button>
      </TdTooltip>
      <TdTooltip
        text="Reset zoom"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-pdf-zoom-btn td-pdf-zoom-level"
          aria-label="Reset zoom"
          @click="zoomReset"
        >
          {{ zoomPercent }}
        </button>
      </TdTooltip>
      <TdTooltip
        text="Zoom in"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-pdf-zoom-btn"
          aria-label="Zoom in"
          @click="zoomIn"
        >
          <Plus :size="14" />
        </button>
      </TdTooltip>
    </div>

    <TdPdfContextMenu
      ref="contextMenu"
      :src="src"
      :page-text-divs="pageTextDivs"
    />
  </div>
</template>

<style scoped>
.td-pdf-shell {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: var(--color-td-surface);
}

.td-pdf-viewer {
  width: 100%;
  height: 100%;
  overflow: auto;
  overscroll-behavior: contain;
}

.td-pdf-pages {
  width: fit-content;
  min-width: 100%;
  min-height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 16px;
}

.td-pdf-pages :deep(.td-pdf-page) {
  --total-scale-factor: var(--scale-factor);
  --user-unit: 1;
  --scale-round-x: 1px;
  --scale-round-y: 1px;
  position: relative;
  background: #fff;
  box-shadow: 0 2px 8px rgba(15, 15, 15, 0.08);
  zoom: var(--td-pdf-zoom, 1);
}

.td-pdf-pages :deep(.td-pdf-page canvas) {
  display: block;
  width: 100%;
  height: 100%;
}

.td-pdf-pages :deep(.td-pdf-selection-highlight) {
  position: absolute;
  pointer-events: none;
  background: color-mix(in srgb, var(--color-td-accent) 28%, transparent);
  border-radius: 2px;
  z-index: 2;
}

.td-pdf-status {
  padding: 24px;
  text-align: center;
  font-size: var(--font-size-td-sm);
  color: var(--color-td-ink-3);
}

.td-pdf-status.is-error {
  color: var(--color-td-danger);
}

.td-pdf-zoom {
  position: absolute;
  right: 12px;
  bottom: 12px;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border-radius: 9px;
  background: var(--color-td-bg);
  border: 1px solid var(--color-td-line);
  box-shadow: 0 2px 8px rgba(15, 15, 15, 0.06);
  z-index: 2;
}

.td-pdf-zoom-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 28px;
  min-width: 28px;
  padding: 0 6px;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--color-td-ink-3);
  font-size: var(--font-size-td-xs);
  cursor: pointer;
}

.td-pdf-zoom-btn:hover {
  background: var(--color-td-hover);
  color: var(--color-td-ink);
}

.td-pdf-zoom-level {
  min-width: 44px;
  font-variant-numeric: tabular-nums;
}
</style>
