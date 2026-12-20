<script setup lang="ts">
import {
  computed,
} from 'vue';
import {
  ArrowUpRight,
  LucideFileText,
} from '@lucide/vue';
import {
  extractRef,
} from './ref';
import {
  getPageIcon,
} from '@/client/theme-default/utils/pageIcon';
import {
  useSiteConfig,
} from '@/client/app';
import {
  isUrlExternal,
} from '@/shared';

const {
  value,
  hideIcon = false,
} = defineProps<{
  /** Raw value ({ $ref: { url, name, format? } }) */
  value: unknown;
  /** Suppress icon rendering (when parent already shows one) */
  hideIcon?: boolean;
}>();

const {
  withBase,
} = useSiteConfig();
const resolved = computed(() => extractRef(value));
const refIcon = computed(() => resolved.value?.icon ? getPageIcon(resolved.value.icon.name) : undefined);
const isExternal = computed(() => resolved.value !== undefined && isUrlExternal(resolved.value.url));
</script>

<template>
  <span
    v-if="resolved"
    class="td-widget-relation-wrapper"
  >
    <!-- Image preview: fixed size, clickable, opens in a new tab -->
    <a
      v-if="resolved.isImage"
      :href="withBase(resolved.url)"
      target="_blank"
      rel="noopener noreferrer"
      class="td-widget-image-preview"
      :title="resolved.name"
    >
      <img
        :src="withBase(resolved.url)"
        :alt="resolved.name"
        class="td-widget-image-img"
        loading="lazy"
      >
    </a>

    <!-- Non-image file: file icon with file name, opens in a new tab -->
    <a
      v-else-if="resolved.format || resolved.url.includes('.')"
      :href="withBase(resolved.url)"
      target="_blank"
      rel="noopener noreferrer"
      class="td-widget-file-link"
    >
      <LucideFileText class="td-widget-file-icon" />
      <span class="td-widget-file-name">{{ resolved.name }}</span>
    </a>

    <!-- External link -->
    <a
      v-else-if="isExternal"
      :href="resolved.url"
      target="_blank"
      rel="noopener noreferrer"
      class="td-widget-ref td-widget-ref-external"
    ><ArrowUpRight
      :size="12"
      class="td-widget-external-icon"
    /></a>

    <!-- Normal relation link with icon -->
    <a
      v-else
      :href="withBase(resolved.url)"
      class="td-widget-ref"
    ><component
      :is="refIcon"
      v-if="refIcon && !hideIcon"
      :size="14"
      class="td-widget-ref-icon"
    />{{ resolved.name }}</a>
  </span>
  <span v-else>{{ value }}</span>
</template>

<style scoped>
.td-widget-relation-wrapper {
  display: inline-flex;
  align-items: flex-start;
}

.td-widget-ref {
  display: inline-flex;
  align-items: flex-start;
  gap: 4px;
  color: var(--color-td-link);
  text-decoration: none;
}

.td-widget-ref:hover {
  color: var(--color-td-link-hover);
  text-decoration: underline;
}

.td-widget-ref-icon {
  flex-shrink: 0;
  margin-top: 0.2em;
}

.td-widget-external-icon {
  flex-shrink: 0;
  margin-top: 0.2em;
  margin-left: 3px;
}

.td-widget-image-preview {
  display: inline-block;
  width: 180px;
  height: 260px;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid var(--color-td-line-soft);
  box-shadow: 0 2px 6px color-mix(in srgb, var(--color-td-ink) 8%, transparent);
  transition: transform var(--duration-td-fast) var(--ease-td-out-quart), box-shadow var(--duration-td-fast) var(--ease-td-out-quart);
  vertical-align: middle;
  background-color: var(--color-td-surface);
}

.td-widget-image-preview:hover {
  transform: scale(1.02);
  box-shadow: 0 4px 12px color-mix(in srgb, var(--color-td-ink) 12%, transparent);
}

.td-widget-image-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  margin: 0 !important;
}

.td-widget-file-link {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--color-td-ink-3);
  text-decoration: none;
  font-size: var(--font-size-td-base);
  line-height: 1.4;
  padding: 4px 8px;
  border-radius: 4px;
  background-color: var(--color-td-surface);
  border: 1px solid var(--color-td-line-soft);
  transition: background-color var(--duration-td-fast) var(--ease-td-out-quart), border-color var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-widget-file-link:hover {
  background-color: var(--color-td-hover);
  text-decoration: none;
}

.td-widget-file-icon {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  color: var(--color-td-ink-4);
}

.td-widget-file-name {
  word-break: break-all;
}
</style>
