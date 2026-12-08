<script setup lang="ts">
import {
  ExternalLink,
  Link,
} from '@lucide/vue';
import {
  usePdfContextMenu,
} from '../composables/usePdfContextMenu';

const {
  src,
  pageTextDivs,
} = defineProps<{
  /** Raw PDF source URL */
  src: string;
  /** Rendered PDF.js `textLayer.textDivs` indexed by 1-based page number */
  pageTextDivs: Map<number, HTMLElement[]>;
}>();

const {
  contextMenu,
  copiedMessage,
  openContextMenu,
  closeContextMenu,
  copySelectionLink,
  copyPageLink,
} = usePdfContextMenu(() => src, pageTextDivs);

defineExpose({
  open: openContextMenu,
});
</script>

<template>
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
        v-if="contextMenu.selection"
        type="button"
        class="td-pdf-context-item"
        @click="copySelectionLink"
      >
        <Link :size="14" />
        <span>Copy link to selection</span>
      </button>
      <button
        type="button"
        class="td-pdf-context-item"
        @click="copyPageLink"
      >
        <Link :size="14" />
        <span>{{
          contextMenu.pageNumber
            ? `Copy link to page ${contextMenu.pageNumber}`
            : "Copy link"
        }}</span>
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
      v-if="copiedMessage"
      class="td-pdf-toast"
    >
      {{ copiedMessage }}
    </div>
  </Transition>
</template>

<style scoped>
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
