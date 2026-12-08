<script setup lang="ts">
import {
  ExternalLink, Link, Minus, Plus,
} from '@lucide/vue';
import {
  onMounted, onUnmounted, ref, useTemplateRef, watch,
} from 'vue';
import TdTooltip from '@/client/theme-default/components/TdTooltip.vue';

const {
  src = '',
} = defineProps<{
  /** PDF source URL */
  src?: string;
}>();
const PDFJS_VERSION = '6.5.438';
const PDFJS_CDN = `https://cdn.jsdelivr.net/npm/pdfjs-dist@${PDFJS_VERSION}`;
const PDFJS_CSS = `${PDFJS_CDN}/web/pdf_viewer.css`;
const PDFJS_ESM = `${PDFJS_CDN}/+esm`;
const PDFJS_WORKER = `${PDFJS_CDN}/build/pdf.worker.mjs`;

const pagesRef = useTemplateRef<HTMLDivElement>('pages');
const errorMessage = ref('');
const zoom = ref(1);
const contextMenu = ref<{
  visible: boolean;
  x: number;
  y: number;
}>({
  visible: false,
  x: 0,
  y: 0,
});
const copied = ref(false);

function closeContextMenu () {
  if (contextMenu.value.visible) {
    contextMenu.value.visible = false;
  }
}

async function copyLink () {
  closeContextMenu();
  try {
    const absoluteUrl = new URL(src, window.location.href).href;

    await navigator.clipboard.writeText(absoluteUrl);
    copied.value = true;
    setTimeout(() => {
      copied.value = false;
    }, 1500);
  } catch {
    // Clipboard API may fail in insecure contexts
  }
}

function onKeydown (event: KeyboardEvent) {
  if (!event.ctrlKey && !event.metaKey) return;

  if (event.key === '=' || event.key === '+') {
    event.preventDefault();
    zoomIn();
  } else if (event.key === '-') {
    event.preventDefault();
    zoomOut();
  } else if (event.key === '0') {
    event.preventDefault();
    zoomReset();
  }
}

function onWheel (event: WheelEvent) {
  if (!event.ctrlKey && !event.metaKey) return;
  event.preventDefault();
  if (event.deltaY < 0) {
    zoomIn();
  } else {
    zoomOut();
  }
}

function openContextMenu (event: MouseEvent) {
  contextMenu.value = {
    visible: true,
    x: event.clientX,
    y: event.clientY,
  };
}

async function renderPdf (url: string) {
  const container = pagesRef.value;

  if (!container || !url) return;

  errorMessage.value = '';

  try {
    // Load CSS and wait for it before rendering text layers
    if (!document.querySelector(`link[href="${PDFJS_CSS}"]`)) {
      await new Promise<void>((resolve) => {
        const link = document.createElement('link');

        link.rel = 'stylesheet';
        link.href = PDFJS_CSS;
        link.onload = () => resolve();
        link.onerror = () => resolve();
        document.head.appendChild(link);
      });
    }

    const pdfjs = await import(/* @vite-ignore */ PDFJS_ESM) as any;

    pdfjs.GlobalWorkerOptions.workerSrc = PDFJS_WORKER;

    const pdf = await pdfjs.getDocument({
      url,
    }).promise;
    const outputScale = (window.devicePixelRatio || 1) * 2;
    const targetWidth = Math.max(container.clientWidth - 32, 300);

    container.innerHTML = '';

    for (let pageNumber = 1; pageNumber <= pdf.numPages; pageNumber++) {
      const page = await pdf.getPage(pageNumber);
      const baseViewport = page.getViewport({
        scale: 1,
      });
      const scale = targetWidth / baseViewport.width;
      const viewport = page.getViewport({
        scale,
      });

      const pageWrapper = document.createElement('div');

      pageWrapper.className = 'td-pdf-page';
      pageWrapper.style.width = `${Math.floor(viewport.width)}px`;
      pageWrapper.style.height = `${Math.floor(viewport.height)}px`;
      pageWrapper.style.setProperty('--scale-factor', String(scale));
      pageWrapper.style.setProperty('--total-scale-factor', String(scale));
      pageWrapper.style.setProperty('--user-unit', '1');
      pageWrapper.style.setProperty('--scale-round-x', '1px');
      pageWrapper.style.setProperty('--scale-round-y', '1px');

      const canvas = document.createElement('canvas');

      canvas.width = Math.floor(viewport.width * outputScale);
      canvas.height = Math.floor(viewport.height * outputScale);
      canvas.style.width = `${Math.floor(viewport.width)}px`;
      canvas.style.height = `${Math.floor(viewport.height)}px`;

      const textLayerDiv = document.createElement('div');

      textLayerDiv.className = 'textLayer';

      pageWrapper.appendChild(canvas);
      pageWrapper.appendChild(textLayerDiv);
      // Append to live DOM before rendering text layer so getComputedStyle works
      container.appendChild(pageWrapper);

      const context = canvas.getContext('2d');

      if (context) {
        await page.render({
          canvas,
          canvasContext: context,
          transform: outputScale === 1
            ? undefined
            : [
              outputScale,
              0,
              0,
              outputScale,
              0,
              0,
            ],
          viewport,
        }).promise;
      }

      const textContent = await page.getTextContent();
      const textLayer = new pdfjs.TextLayer({
        textContentSource: textContent,
        container: textLayerDiv,
        viewport,
      });

      await textLayer.render();
    }
  } catch (error) {
    errorMessage.value = error instanceof Error ? error.message : 'Failed to load PDF';
  }
}

function zoomIn () {
  zoom.value = Math.min(2.5, Number((zoom.value + 0.1).toFixed(2)));
}

function zoomOut () {
  zoom.value = Math.max(0.5, Number((zoom.value - 0.1).toFixed(2)));
}

function zoomReset () {
  zoom.value = 1;
}

onMounted(() => {
  void renderPdf(src);
  window.addEventListener('click', closeContextMenu);
});

onUnmounted(() => {
  window.removeEventListener('click', closeContextMenu);
});

watch(() => src, (nextSrc) => {
  void renderPdf(nextSrc);
});
</script>

<template>
  <div
    class="td-pdf-shell"
    tabindex="0"
    @keydown="onKeydown"
  >
    <div
      class="td-pdf-viewer"
      @contextmenu.prevent="openContextMenu"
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
          {{ Math.round(zoom * 100) }}%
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

    <Teleport to="body">
      <div
        v-if="contextMenu.visible"
        class="td-pdf-context-menu"
        :style="{
          left: `${contextMenu.x}px`,
          top: `${contextMenu.y}px`,
        }"
        @click.stop
      >
        <button
          type="button"
          class="td-pdf-context-item"
          @click="copyLink"
        >
          <Link :size="14" />
          <span>Copy link</span>
        </button>
        <a
          :href="src"
          target="_blank"
          rel="noopener noreferrer"
          class="td-pdf-context-item"
          @click="closeContextMenu"
        >
          <ExternalLink :size="14" />
          <span>Open in new tab</span>
        </a>
      </div>
    </Teleport>

    <Transition name="td-pdf-toast">
      <div
        v-if="copied"
        class="td-pdf-toast"
      >
        Link copied
      </div>
    </Transition>
  </div>
</template>

<style scoped>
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

.td-pdf-pages :deep(.td-pdf-page) {
  position: relative;
  background: #fff;
  box-shadow: 0 2px 8px rgba(15, 15, 15, 0.08);
  zoom: var(--td-pdf-zoom, 1);
}

.td-pdf-pages :deep(.td-pdf-page canvas) {
  display: block;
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

.td-pdf-context-menu {
  position: fixed;
  z-index: var(--layer-td-popover, 100);
  min-width: 160px;
  padding: 4px;
  border: 1px solid var(--color-td-line);
  border-radius: 8px;
  background: var(--color-td-bg);
  box-shadow: 0 4px 16px rgba(15, 15, 15, 0.12);
  display: flex;
  flex-direction: column;
}

.td-pdf-context-item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 6px 10px;
  border: none;
  border-radius: 5px;
  background: none;
  color: var(--color-td-ink);
  font-size: var(--font-size-td-sm);
  text-decoration: none;
  cursor: pointer;
  text-align: left;
}

.td-pdf-context-item:hover {
  background: var(--color-td-hover);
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

.td-pdf-toast {
  position: fixed;
  bottom: 20px;
  right: 20px;
  z-index: var(--layer-td-popover, 100);
  padding: 6px 12px;
  border-radius: 6px;
  background: var(--color-td-ink);
  color: var(--color-td-bg);
  font-size: var(--font-size-td-xs);
}

.td-pdf-toast-enter-active,
.td-pdf-toast-leave-active {
  transition: opacity var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-pdf-toast-enter-from,
.td-pdf-toast-leave-to {
  opacity: 0;
}
</style>
