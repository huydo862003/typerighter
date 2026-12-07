<script setup lang="ts">
import {
  Crosshair, Minus, PanelRightOpen, Plus, Scan,
} from '@lucide/vue';
import {
  getCurrentInstance, useTemplateRef,
} from 'vue';
import {
  useGraphFilter,
} from './useGraphFilter';
import {
  useGraphRenderer,
} from './useGraphRenderer';
import TdTooltip from '@/client/theme-default/components/TdTooltip.vue';
import {
  useSidePanel,
} from '@/client/theme-default/composables/useSidePanel';

const {
  hideExpand = false,
} = defineProps<{
  /** Hide the "Open in overlay" button when already inside a panel */
  hideExpand?: boolean;
}>();

const canvasRef = useTemplateRef<HTMLDivElement>('canvas');
const panel = useSidePanel();

const {
  searchQuery, filteredData,
} = useGraphFilter();

const {
  zoomPercent, focusCurrentPage, zoomFit, zoomIn, zoomOut,
} =
  useGraphRenderer(canvasRef, filteredData, searchQuery);

const instance = getCurrentInstance();

function openInPanel () {
  if (!instance?.type) {
    return;
  }

  panel.open(instance.type, {
    title: 'Knowledge graph',
    props: {
      hideExpand: true,
    },
  });
}
</script>

<template>
  <div class="td-knowledge-graph">
    <div
      ref="canvas"
      class="td-knowledge-graph-canvas"
    />

    <div class="td-kg-zoom">
      <TdTooltip
        text="Zoom to fit"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-diagram-button"
          aria-label="Zoom to fit"
          @click="zoomFit"
        >
          <Scan :size="16" />
        </button>
      </TdTooltip>
      <TdTooltip
        text="Focus current page"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-diagram-button"
          aria-label="Focus current page"
          @click="focusCurrentPage"
        >
          <Crosshair :size="16" />
        </button>
      </TdTooltip>
      <TdTooltip
        text="Zoom out"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-diagram-button"
          aria-label="Zoom out"
          @click="zoomOut"
        >
          <Minus :size="16" />
        </button>
      </TdTooltip>
      <TdTooltip
        text="Zoom to fit"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-diagram-button td-kg-zoom-level"
          aria-label="Zoom to fit"
          @click="zoomFit"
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
          class="td-diagram-button"
          aria-label="Zoom in"
          @click="zoomIn"
        >
          <Plus :size="16" />
        </button>
      </TdTooltip>
      <TdTooltip
        v-if="!hideExpand"
        text="Open in side panel"
        placement="top"
        always
      >
        <button
          type="button"
          class="td-diagram-button"
          aria-label="Open in side panel"
          @click="openInPanel"
        >
          <PanelRightOpen :size="16" />
        </button>
      </TdTooltip>
    </div>
  </div>
</template>

<style scoped>
@import "./graph-controls.css";

.td-knowledge-graph {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 500px;
  border: 1px solid var(--color-td-line);
  border-radius: var(--radius-td-lg);
  overflow: hidden;
  background: var(--color-td-surface);
}

.td-knowledge-graph-canvas {
  position: absolute;
  inset: 0;
}

.td-kg-zoom {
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
  opacity: 0;
  transition: opacity var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-knowledge-graph:hover .td-kg-zoom,
.td-knowledge-graph:focus-within .td-kg-zoom {
  opacity: 1;
}
</style>
